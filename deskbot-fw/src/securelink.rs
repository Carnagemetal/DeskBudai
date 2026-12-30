//! The encrypted, mutually-authenticated channel between the PC bridge and the bot.
//!
//! This one file is compiled by BOTH the bridge (std) and the bot firmware (no_std + alloc),
//! so the two sides always agree byte-for-byte. It contains no randomness source and no I/O:
//! the caller supplies the ephemeral seed and moves the handshake/message bytes over the
//! existing WebSocket link (as binary frames). That keeps it testable off-hardware — the
//! bridge runs both roles against each other in the tests below.
//!
//! Construction (classical, forward-secret, PSK-authenticated — "0.9.16, option A"):
//!   - each side makes an ephemeral X25519 key from 32 caller-supplied random bytes;
//!   - they swap public keys (PROTO + role + pubkey);
//!   - shared = X25519(mine, theirs); keys = HKDF-SHA256(salt = token-derived PSK,
//!     ikm = shared, info = TAG ++ client_pub ++ server_pub) -> k_c2s ++ k_s2c;
//!   - each side sends a key-confirmation (AEAD of empty, nonce 0) the other must open —
//!     without the right token the keys differ and confirmation fails, which is the mutual auth;
//!   - every later message is ChaCha20-Poly1305 with a per-direction counter nonce (no reuse:
//!     keys are per-connection ephemeral, so each session starts its counters fresh).
//!
//! Quantum-readiness (X25519 + ML-KEM-768) is the planned follow-up; the transcript and key
//! schedule are arranged so an ML-KEM shared secret can be mixed into the HKDF `ikm` later
//! without changing the message layer.

extern crate alloc;
use alloc::vec::Vec;

use chacha20poly1305::aead::{Aead, AeadInPlace, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, KeyInit, Nonce, Tag};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

/// Handshake wire version. Bump only on a breaking change to the handshake itself.
pub const PROTO: u8 = 1;
/// How many random bytes the caller must supply to begin a handshake.
pub const SEED_LEN: usize = 32;
/// Length of a handshake hello on the wire: PROTO + role + 32-byte public key.
pub const HELLO_LEN: usize = 2 + 32;
/// What sealing adds to a message: the kind byte in front and the 16-byte tag behind.
pub const KIND_LEN: usize = 1;
pub const TAG_LEN: usize = 16;

const KEY_LEN: usize = 32;
const TAG: &[u8] = b"deskbot-link v1";
const AAD_DATA: &[u8] = b"deskbot-link v1/data";
const AAD_CONFIRM: &[u8] = b"deskbot-link v1/confirm";

/// Which end of the link this is. The bot connects (Client); the bridge accepts (Server).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Client = 1,
    Server = 2,
}

impl Role {
    fn byte(self) -> u8 {
        self as u8
    }
    fn peer(self) -> Role {
        match self {
            Role::Client => Role::Server,
            Role::Server => Role::Client,
        }
    }
}

/// What can go wrong. Every variant means "refuse the link" — never a reason to carry on in clear.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fail {
    /// The hello was the wrong length, version, or role.
    BadHello,
    /// Key confirmation or a message failed to authenticate: wrong token, or tampering.
    Auth,
    /// Used after 2^64 messages in one session; never happens in practice.
    Exhausted,
}

/// Whether `frame` looks like a handshake hello from the given role (used to tell an encrypted
/// connection from a legacy plaintext one by its first frame).
pub fn is_hello(frame: &[u8], from: Role) -> bool {
    frame.len() == HELLO_LEN && frame[0] == PROTO && frame[1] == from.byte()
}

/// Turn the link token (any length) into a fixed 32-byte pre-shared key.
fn psk_from_token(token: &[u8]) -> [u8; KEY_LEN] {
    let mut h = Sha256::new();
    h.update(b"deskbot-link psk v1");
    h.update(token);
    h.finalize().into()
}

fn nonce_for(counter: u64) -> Nonce {
    let mut n = [0u8; 12];
    n[..8].copy_from_slice(&counter.to_le_bytes());
    *Nonce::from_slice(&n)
}

/// The handshake state. Call [`Handshake::start`] to get the hello to send, then
/// [`Handshake::recv_hello`] with the peer's hello, then exchange [`Handshake::confirm`]
/// and [`Handshake::recv_confirm`]. What remains is a [`Session`].
pub struct Handshake {
    role: Role,
    secret: StaticSecret,
    public: PublicKey,
}

/// A live encrypted channel, after the handshake. Confirm it, then [`split`](Session::split)
/// it into a [`Sealer`] (outgoing) and an [`Opener`] (incoming) so the two can be used from
/// separate tasks. One per connection; drop it when the connection ends.
pub struct Session {
    send_key: ChaCha20Poly1305,
    recv_key: ChaCha20Poly1305,
    send_ctr: u64,
    recv_ctr: u64,
}

/// The outgoing half: encrypts each message to send. Hold one per connection; sends must be
/// serialised (the counter must step by one per message), which a single writer task gives.
pub struct Sealer {
    key: ChaCha20Poly1305,
    ctr: u64,
}

/// The incoming half: decrypts and checks each message received, in order.
pub struct Opener {
    key: ChaCha20Poly1305,
    ctr: u64,
}

impl Handshake {
    /// Begin. `seed` is 32 fresh random bytes from the caller (hardware RNG on the bot,
    /// OS RNG on the PC). Returns the handshake state and the hello to send to the peer.
    pub fn start(role: Role, seed: &[u8; SEED_LEN]) -> (Handshake, Vec<u8>) {
        let secret = StaticSecret::from(*seed);
        let public = PublicKey::from(&secret);
        let mut hello = Vec::with_capacity(HELLO_LEN);
        hello.push(PROTO);
        hello.push(role.byte());
        hello.extend_from_slice(public.as_bytes());
        (Handshake { role, secret, public }, hello)
    }

    /// Take the peer's hello together with the link token, and derive the session keys.
    /// The returned [`Session`] is not usable until key confirmation has passed (see
    /// [`Session::confirm`] and [`Session::recv_confirm`]). Takes `&self` so the server can
    /// try more than one candidate token (current, then previous) against the same handshake.
    pub fn recv_hello_with(&self, hello: &[u8], token: &[u8]) -> Result<Session, Fail> {
        if hello.len() != HELLO_LEN || hello[0] != PROTO || hello[1] != self.role.peer().byte() {
            return Err(Fail::BadHello);
        }
        let mut peer_pub = [0u8; 32];
        peer_pub.copy_from_slice(&hello[2..]);
        let peer_pub = PublicKey::from(peer_pub);
        let shared = self.secret.diffie_hellman(&peer_pub);

        let (client_pub, server_pub) = match self.role {
            Role::Client => (self.public, peer_pub),
            Role::Server => (peer_pub, self.public),
        };
        let mut info = Vec::with_capacity(TAG.len() + 64);
        info.extend_from_slice(TAG);
        info.extend_from_slice(client_pub.as_bytes());
        info.extend_from_slice(server_pub.as_bytes());

        let psk = psk_from_token(token);
        let hk = Hkdf::<Sha256>::new(Some(&psk), shared.as_bytes());
        let mut okm = [0u8; KEY_LEN * 2];
        hk.expand(&info, &mut okm).map_err(|_| Fail::Auth)?;
        let k_c2s = Key::from_slice(&okm[..KEY_LEN]);
        let k_s2c = Key::from_slice(&okm[KEY_LEN..]);

        // Send with my direction's key; receive with the peer's.
        let (send_key, recv_key) = match self.role {
            Role::Client => (ChaCha20Poly1305::new(k_c2s), ChaCha20Poly1305::new(k_s2c)),
            Role::Server => (ChaCha20Poly1305::new(k_s2c), ChaCha20Poly1305::new(k_c2s)),
        };
        Ok(Session { send_key, recv_key, send_ctr: 0, recv_ctr: 0 })
    }
}

impl Session {
    /// Produce this side's key-confirmation frame (send it to the peer). Uses counter 0.
    pub fn confirm(&mut self) -> Result<Vec<u8>, Fail> {
        let out = self
            .send_key
            .encrypt(&nonce_for(0), Payload { msg: &[], aad: AAD_CONFIRM })
            .map_err(|_| Fail::Auth)?;
        self.send_ctr = 1;
        Ok(out)
    }

    /// Check the peer's key-confirmation frame. Err means wrong token or tampering — refuse.
    pub fn recv_confirm(&mut self, frame: &[u8]) -> Result<(), Fail> {
        self.recv_key
            .decrypt(&nonce_for(0), Payload { msg: frame, aad: AAD_CONFIRM })
            .map_err(|_| Fail::Auth)?;
        self.recv_ctr = 1;
        Ok(())
    }

    /// Split into the two halves for use from separate tasks. Call after both confirmations pass.
    pub fn split(self) -> (Sealer, Opener) {
        (
            Sealer { key: self.send_key, ctr: self.send_ctr },
            Opener { key: self.recv_key, ctr: self.recv_ctr },
        )
    }
}

impl Sealer {
    /// Encrypt one message. `kind` tags the payload (0 = JSON text, 1 = binary app frame)
    /// so the far side can route it. Returns the bytes to send as one WebSocket binary frame.
    pub fn seal(&mut self, kind: u8, plaintext: &[u8]) -> Result<Vec<u8>, Fail> {
        if self.ctr == u64::MAX {
            return Err(Fail::Exhausted);
        }
        let mut msg = Vec::with_capacity(1 + plaintext.len());
        msg.push(kind);
        msg.extend_from_slice(plaintext);
        let out = self
            .key
            .encrypt(&nonce_for(self.ctr), Payload { msg: &msg, aad: AAD_DATA })
            .map_err(|_| Fail::Auth)?;
        self.ctr += 1;
        Ok(out)
    }
}

impl Opener {
    /// Decrypt one message. Returns (kind, plaintext). Any error means refuse the link.
    pub fn open(&mut self, frame: &[u8]) -> Result<(u8, Vec<u8>), Fail> {
        let mut buf = frame.to_vec();
        let kind = self.open_in_place(&mut buf)?;
        Ok((kind, buf[KIND_LEN..buf.len() - TAG_LEN].to_vec()))
    }

    /// The same without a second buffer, for the bot (album art is 80 KB): decrypts `frame` where
    /// it lies and returns the kind. The message is then `frame[KIND_LEN..frame.len() - TAG_LEN]`.
    pub fn open_in_place(&mut self, frame: &mut [u8]) -> Result<u8, Fail> {
        if self.ctr == u64::MAX {
            return Err(Fail::Exhausted);
        }
        if frame.len() < KIND_LEN + TAG_LEN {
            return Err(Fail::Auth);
        }
        let (msg, tag) = frame.split_at_mut(frame.len() - TAG_LEN);
        self.key
            .decrypt_in_place_detached(&nonce_for(self.ctr), AAD_DATA, msg, Tag::from_slice(tag))
            .map_err(|_| Fail::Auth)?;
        self.ctr += 1;
        Ok(msg[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Run a full client<->server handshake with the same token; return both sides, split.
    // Returns ((client_sealer, client_opener), (server_sealer, server_opener)).
    #[allow(clippy::type_complexity)]
    fn pair(token_c: &[u8], token_s: &[u8]) -> Result<((Sealer, Opener), (Sealer, Opener)), Fail> {
        let (hc, hello_c) = Handshake::start(Role::Client, &[7u8; SEED_LEN]);
        let (hs, hello_s) = Handshake::start(Role::Server, &[9u8; SEED_LEN]);
        let mut sc = hc.recv_hello_with(&hello_s, token_c)?;
        let mut ss = hs.recv_hello_with(&hello_c, token_s)?;
        let cc = sc.confirm()?;
        let cs = ss.confirm()?;
        ss.recv_confirm(&cc)?;
        sc.recv_confirm(&cs)?;
        Ok((sc.split(), ss.split()))
    }

    #[test]
    fn round_trip_both_ways() {
        let ((mut cs, mut co), (mut ss, mut so)) = pair(b"shared-token", b"shared-token").unwrap();
        // client -> server
        let wire = cs.seal(0, b"{\"t\":\"hello\"}").unwrap();
        let (kind, pt) = so.open(&wire).unwrap();
        assert_eq!(kind, 0);
        assert_eq!(pt, b"{\"t\":\"hello\"}");
        // server -> client, binary
        let wire = ss.seal(1, &[1, 2, 3, 4, 5]).unwrap();
        let (kind, pt) = co.open(&wire).unwrap();
        assert_eq!(kind, 1);
        assert_eq!(pt, &[1, 2, 3, 4, 5]);
        // several in a row keep the counters in step
        for i in 0..50u8 {
            let w = cs.seal(0, &[i; 3]).unwrap();
            let (_, p) = so.open(&w).unwrap();
            assert_eq!(p, &[i; 3]);
        }
    }

    #[test]
    fn wrong_token_fails_confirmation() {
        // Different tokens -> different keys -> confirmation must fail (this is the mutual auth).
        let (hc, hello_c) = Handshake::start(Role::Client, &[7u8; SEED_LEN]);
        let (hs, hello_s) = Handshake::start(Role::Server, &[9u8; SEED_LEN]);
        let mut sc = hc.recv_hello_with(&hello_s, b"real-token").unwrap();
        let mut ss = hs.recv_hello_with(&hello_c, b"attacker-guess").unwrap();
        let cc = sc.confirm().unwrap();
        assert_eq!(ss.recv_confirm(&cc), Err(Fail::Auth));
    }

    #[test]
    fn tamper_is_rejected() {
        let ((mut cs, _co), (_ss, mut so)) = pair(b"tok", b"tok").unwrap();
        let mut wire = cs.seal(0, b"move the money").unwrap();
        wire[0] ^= 0x01; // flip a bit
        assert_eq!(so.open(&wire), Err(Fail::Auth));
    }

    #[test]
    fn reorder_is_rejected() {
        let ((mut cs, _co), (_ss, mut so)) = pair(b"tok", b"tok").unwrap();
        let w0 = cs.seal(0, b"first").unwrap();
        let w1 = cs.seal(0, b"second").unwrap();
        // delivering the second frame first fails: its nonce is the counter, which won't match.
        assert_eq!(so.open(&w1), Err(Fail::Auth));
        // the in-order frame still opens.
        assert!(so.open(&w0).is_ok());
    }

    #[test]
    fn opens_in_place() {
        let ((_cs, mut co), (mut ss, _so)) = pair(b"tok", b"tok").unwrap();
        let art: Vec<u8> = (0..80_004u32).map(|i| i as u8).collect();
        let mut wire = ss.seal(1, &art).unwrap();
        assert_eq!(co.open_in_place(&mut wire), Ok(1));
        assert_eq!(&wire[KIND_LEN..wire.len() - TAG_LEN], &art[..]);
        // an empty message is fine, one too short to hold a tag isn't
        let mut wire = ss.seal(0, b"").unwrap();
        assert_eq!(co.open_in_place(&mut wire), Ok(0));
        assert_eq!(co.open_in_place(&mut [0u8; 16]), Err(Fail::Auth));
    }

    #[test]
    fn bad_hello_shapes() {
        let (hc, _) = Handshake::start(Role::Client, &[7u8; SEED_LEN]);
        assert!(matches!(hc.recv_hello_with(&[0u8; 10], b"t"), Err(Fail::BadHello)));
        let (hc, _) = Handshake::start(Role::Client, &[7u8; SEED_LEN]);
        // a Client hello handed to a Client (wrong role byte)
        let (_, hello_c) = Handshake::start(Role::Client, &[1u8; SEED_LEN]);
        assert!(matches!(hc.recv_hello_with(&hello_c, b"t"), Err(Fail::BadHello)));
    }
}
