//! Intercom between two PCs at home: finding them, pairing with a number both people can compare, and passing one thing at a
//! time over a link that's encrypted with the pair's own key.
//!
//! It all goes through the bridge's own port, from home addresses only. A pair's key opens nothing but `serve` below, and
//! the bot of somebody who isn't signed in (`guest`) gets its cards and nothing else.
//!
//! Pairing: the one who asks promises a key before it sees the other's (a hash of it goes first), so somebody in the middle
//! can't pick keys that would give both sides the same six digits.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures_util::{SinkExt, StreamExt};
use hkdf::Hkdf;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::intercom::{self, Pair};
use crate::link::{WsSink, WsStream};
use crate::securelink::{Handshake, Opener, Role, SEED_LEN, Sealer};

const FIND: &str = "DBUDAI-IC? ";
const HERE: &str = "DBUDAI-IC! ";
const ASK: &[u8] = b"DBPAIR1";
const CHUNK: usize = 32 * 1024;
const SOON: Duration = Duration::from_secs(5);

/// Somebody who can be asked, on another PC.
#[derive(Clone)]
pub struct Near {
    pub pc: String,
    pub id: String,
    pub name: String,
    pub addr: SocketAddr,
}
/// What pairing makes, the same on both sides.
pub struct Made {
    pub id: String,
    pub key: String,
    pub code: String,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn seed() -> Result<[u8; SEED_LEN]> {
    let mut b = [0u8; SEED_LEN];
    getrandom::fill(&mut b).map_err(|_| anyhow!("no random numbers"))?;
    Ok(b)
}
/// Six digits out of something random.
pub fn digits(hex: &str) -> String {
    let n = Sha256::digest(hex.as_bytes());
    format!("{:06}", u64::from_le_bytes(n[..8].try_into().expect("8 bytes")) % 1_000_000)
}
fn id_ok(t: &str) -> bool {
    !t.is_empty() && t.len() <= 40 && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// ------------------------------------------------------------------- finding ---

/// Another PC asks who is here. It's told only while somebody has Intercom on, and only who does.
pub fn answer(msg: &str) -> Option<String> {
    let nonce = msg.strip_prefix(FIND).filter(|n| n.len() == 16 && n.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let l = intercom::to_be_found();
    (!l.is_empty()).then(|| format!("{HERE}{nonce} {}", json!({"pc": intercom::pc_id(), "people": l.into_iter().take(12).collect::<Vec<_>>()})))
}
fn read_answer(msg: &str, nonce: &str, addr: SocketAddr) -> Vec<Near> {
    let Some(v) = msg.strip_prefix(HERE).and_then(|m| m.strip_prefix(nonce)).and_then(|m| serde_json::from_str::<Value>(m.trim()).ok()) else { return vec![] };
    let Some(pc) = v["pc"].as_str().filter(|p| id_ok(p)) else { return vec![] };
    v["people"].as_array().into_iter().flatten().take(12).filter_map(|p| {
        let name = crate::bots::clean(&json!(crate::permit::seen(p[1].as_str()?)), 30);
        let id = p[0].as_str().filter(|i| id_ok(i))?;
        (!name.is_empty()).then(|| Near { pc: pc.into(), id: id.into(), name, addr })
    }).collect()
}
/// Ask the home network who is there. Anybody could answer: that's what the number is for.
pub async fn look() -> Vec<Near> {
    look_on(crate::desk::PORT.load(std::sync::atomic::Ordering::Relaxed)).await.unwrap_or_default()
}
async fn look_on(port: u16) -> Result<Vec<Near>> {
    let sock = tokio::net::UdpSocket::bind(("0.0.0.0", 0)).await?;
    sock.set_broadcast(true)?;
    let nonce = &crate::login::random_hex()[..16];
    let ask = format!("{FIND}{nonce}");
    let mut to = vec![SocketAddr::from(([255, 255, 255, 255], port))];
    // (Windows sends that one out of a single network card: this names the one the home network is on)
    let way = tokio::net::UdpSocket::bind(("0.0.0.0", 0)).await?;
    if way.connect("192.0.2.1:9").await.is_ok()
        && let Ok(SocketAddr::V4(me)) = way.local_addr()
        && me.ip().is_private()
    {
        let o = me.ip().octets();
        to.push(SocketAddr::from(([o[0], o[1], o[2], 255], port)));
    }
    // for the tests: a second bridge on the same PC
    if let Some(a) = std::env::var("DESKBOT_TEST_NEAR").ok().and_then(|a| a.parse().ok()) {
        to = vec![a];
    }
    for a in &to {
        let _ = sock.send_to(ask.as_bytes(), a).await;
    }
    let mut l: Vec<Near> = vec![];
    let mut buf = [0u8; 1500];
    let until = tokio::time::Instant::now() + Duration::from_millis(1200);
    while let Ok(r) = tokio::time::timeout_at(until, sock.recv_from(&mut buf)).await {
        // (on Windows an address with nobody at it makes the next read fail)
        let Ok((n, from)) = r else { continue };
        if !crate::setup::home(from.ip()) || l.len() > 60 {
            continue;
        }
        for x in read_answer(std::str::from_utf8(&buf[..n]).unwrap_or(""), nonce, from) {
            if !l.iter().any(|y| y.pc == x.pc && y.id == x.id) {
                l.push(x);
            }
        }
    }
    Ok(l)
}

// ------------------------------------------------------------------- pairing ---

fn promise(public: &[u8], nonce: &[u8]) -> [u8; 32] {
    Sha256::new().chain_update(b"deskbudai-pair promise").chain_update(public).chain_update(nonce).finalize().into()
}
/// `asker` and `other`: each side's public key and random number.
fn made(secret: &StaticSecret, theirs: &[u8; 32], asker: &[u8; 64], other: &[u8; 64]) -> Result<Made> {
    let shared = secret.diffie_hellman(&PublicKey::from(*theirs));
    if !shared.was_contributory() {
        bail!("a bad key");
    }
    let all = Sha256::new().chain_update(b"deskbudai-pair v1").chain_update(asker).chain_update(other).finalize();
    let mut out = [0u8; 48];
    Hkdf::<Sha256>::new(Some(&all), shared.as_bytes()).expand(b"deskbudai-pair key and name", &mut out).map_err(|_| anyhow!("no key"))?;
    Ok(Made { id: hex(&out[32..]), key: hex(&out[..32]), code: digits(&hex(&all)) })
}
/// A new secret, and its public key with a random number after it.
fn fresh() -> Result<(StaticSecret, [u8; 64])> {
    let s = StaticSecret::from(seed()?);
    let mut b = [0u8; 64];
    b[..32].copy_from_slice(PublicKey::from(&s).as_bytes());
    b[32..].copy_from_slice(&seed()?);
    Ok((s, b))
}
fn first32(b: &[u8; 64]) -> [u8; 32] {
    b[..32].try_into().expect("32 bytes")
}

/// Next binary message.
async fn bytes(rx: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin)) -> Result<Vec<u8>> {
    loop {
        match timeout(SOON, rx.next()).await {
            Ok(Some(Ok(Message::Binary(b)))) => return Ok(b.to_vec()),
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => {}
            _ => bail!("the other PC stopped answering"),
        }
    }
}
fn opened(o: &mut Opener, b: &[u8], kind: u8) -> Result<Vec<u8>> {
    match o.open(b) {
        Ok((k, t)) if k == kind => Ok(t),
        _ => bail!("that couldn\u{2019}t be opened"),
    }
}

type Client = WebSocketStream<TcpStream>;
async fn connect(addr: SocketAddr) -> Result<Client> {
    if !crate::setup::home(addr.ip()) {
        bail!("not an address at home");
    }
    if crate::doors::shut() {
        bail!("everything is disconnected: let them back in first, under Connectivity");
    }
    let s = timeout(Duration::from_millis(2500), TcpStream::connect(addr)).await??;
    let cfg = WebSocketConfig::default().max_message_size(Some(64 * 1024));
    Ok(timeout(SOON, tokio_tungstenite::client_async_with_config(format!("ws://{addr}/"), s, Some(cfg))).await??.0)
}
/// The usual encrypted link, from the side that connects.
async fn client(ws: &mut Client, key: &str) -> Result<(Sealer, Opener)> {
    let (hs, hello) = Handshake::start(Role::Client, &seed()?);
    ws.send(Message::Binary(hello.into())).await?;
    let theirs = bytes(ws).await?;
    let no = |_| anyhow!("the other PC has a different key");
    let mut s = hs.recv_hello_with(&theirs, key.as_bytes()).map_err(no)?;
    ws.send(Message::Binary(s.confirm().map_err(no)?.into())).await?;
    s.recv_confirm(&bytes(ws).await?).map_err(no)?;
    Ok(s.split())
}

/// Ask somebody on another PC. Their owner sees the same number.
pub async fn pair(to: &Near, me: &str, my_name: &str) -> Result<Made> {
    let go = async {
        let mut ws = connect(to.addr).await?;
        let (secret, mine) = fresh()?;
        ws.send(Message::Binary([ASK, &promise(&mine[..32], &mine[32..])].concat().into())).await?;
        let theirs: [u8; 64] = bytes(&mut ws).await?.try_into().map_err(|_| anyhow!("a bad answer"))?;
        ws.send(Message::Binary(mine.to_vec().into())).await?;
        let made = made(&secret, &first32(&theirs), &mine, &theirs)?;
        let (mut seal, mut open) = client(&mut ws, &made.key).await?;
        let who = json!({"to": to.id, "pc": intercom::pc_id(), "id": me, "name": my_name, "port": crate::desk::PORT.load(std::sync::atomic::Ordering::Relaxed)}).to_string();
        ws.send(Message::Binary(seal.seal(0, who.as_bytes()).map_err(|_| anyhow!("sealing"))?.into())).await?;
        let r = opened(&mut open, &bytes(&mut ws).await?, 0)?;
        let _ = ws.close(None).await;
        if r != b"asked" {
            bail!("no");
        }
        Ok(made)
    };
    timeout(Duration::from_secs(15), go).await.map_err(anyhow::Error::from).and_then(|r| r).map_err(|e: anyhow::Error| {
        tracing::info!("intercom: a request to pair didn't get through: {e:#}");
        anyhow!("{} can\u{2019}t be asked just now. Try again in a while.", to.name)
    })
}
/// The first message of somebody who wants to pair.
pub fn is_ask(b: &[u8]) -> bool {
    b.len() == ASK.len() + 32 && b.starts_with(ASK) && intercom::in_use()
}
/// The other side of `pair`.
pub async fn asked(mut sink: WsSink, mut rx: WsStream, first: &[u8], peer: SocketAddr) -> Result<()> {
    let (secret, mine) = fresh()?;
    sink.send(Message::Binary(mine.to_vec().into())).await?;
    let theirs: [u8; 64] = bytes(&mut rx).await?.try_into().map_err(|_| anyhow!("a bad key"))?;
    if promise(&theirs[..32], &theirs[32..]) != first[ASK.len()..] {
        bail!("not the key that was promised");
    }
    let made = made(&secret, &first32(&theirs), &theirs, &mine)?;
    let (hs, hello) = Handshake::start(Role::Server, &seed()?);
    let client_hello = bytes(&mut rx).await?;
    sink.send(Message::Binary(hello.into())).await?;
    let no = |_| anyhow!("a different key");
    let mut s = hs.recv_hello_with(&client_hello, made.key.as_bytes()).map_err(no)?;
    s.recv_confirm(&bytes(&mut rx).await?).map_err(no)?;
    sink.send(Message::Binary(s.confirm().map_err(no)?.into())).await?;
    let (mut seal, mut open) = s.split();
    let who: Value = serde_json::from_slice(&opened(&mut open, &bytes(&mut rx).await?, 0)?)?;
    let t = |k: &str| who[k].as_str().filter(|i| id_ok(i)).unwrap_or("").to_string();
    let name = crate::bots::clean(&json!(crate::permit::seen(who["name"].as_str().unwrap_or(""))), 30);
    let addr = SocketAddr::new(peer.ip(), who["port"].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(0));
    let ok = !name.is_empty() && !t("id").is_empty() && intercom::asked_from(&t("to"), made, &t("pc"), &t("id"), &name, addr);
    sink.send(Message::Binary(seal.seal(0, if ok { b"asked" } else { b"no" }).map_err(no)?.into())).await?;
    let _ = sink.close().await;
    Ok(())
}

// ------------------------------------------------------------- between a pair ---

/// Pass one thing on. The answer is one word; with it comes the address that worked.
pub async fn call(p: &Pair, env: &Value, pcm: Option<Vec<i16>>) -> Result<(String, String)> {
    if let Ok(a) = p.addr.parse::<SocketAddr>()
        && let Ok(r) = call_at(a, p, env, pcm.as_deref()).await
    {
        return Ok((r, p.addr.clone()));
    }
    // it may have another address now (whoever answers has to have the key)
    let a = look().await.into_iter().find(|n| n.pc == p.pc).context("that PC isn\u{2019}t there")?.addr;
    if a.to_string() == p.addr {
        bail!("that PC doesn\u{2019}t answer");
    }
    Ok((call_at(a, p, env, pcm.as_deref()).await?, a.to_string()))
}
async fn call_at(addr: SocketAddr, p: &Pair, env: &Value, pcm: Option<&[i16]>) -> Result<String> {
    let go = async {
        let mut ws = connect(addr).await?;
        let (mut seal, mut open) = client(&mut ws, &p.key).await?;
        let sound: Vec<u8> = pcm.unwrap_or_default().iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut env = env.clone();
        env["sound"] = json!(sound.len());
        let no = |_| anyhow!("sealing");
        ws.send(Message::Binary(seal.seal(0, env.to_string().as_bytes()).map_err(no)?.into())).await?;
        for c in sound.chunks(CHUNK) {
            ws.send(Message::Binary(seal.seal(1, c).map_err(no)?.into())).await?;
        }
        let r = String::from_utf8(opened(&mut open, &bytes(&mut ws).await?, 0)?)?;
        let _ = ws.close(None).await;
        Ok(r)
    };
    timeout(Duration::from_secs(20), go).await?
}
/// The other PC of a pair has connected, with the pair's key: it may pass one thing on, and that's all.
pub async fn serve(mut sink: WsSink, mut rx: WsStream, (mut seal, mut open): (Sealer, Opener), who: String, pair: String) -> Result<()> {
    let go = async {
        let env: Value = serde_json::from_slice(&opened(&mut open, &bytes(&mut rx).await?, 0)?)?;
        let n = env["sound"].as_u64().unwrap_or(0) as usize;
        if n > intercom::MOST_AUDIO {
            bail!("too long");
        }
        let mut sound = Vec::with_capacity(n);
        while sound.len() < n {
            let c = opened(&mut open, &bytes(&mut rx).await?, 1)?;
            if c.is_empty() || sound.len() + c.len() > n {
                bail!("not as long as it said");
            }
            sound.extend_from_slice(&c);
        }
        let pcm = (n > 0).then(|| crate::speech::samples(&sound).collect());
        let r = intercom::take(&who, &pair, &env, pcm);
        sink.send(Message::Binary(seal.seal(0, r.as_bytes()).map_err(|_| anyhow!("sealing"))?.into())).await?;
        let _ = sink.close().await;
        Ok(())
    };
    timeout(Duration::from_secs(20), go).await?
}

/// The bot of somebody who isn't signed in, and who wants to be reached all the same. It gets Intercom's cards; nothing of
/// theirs is open, so whatever else it asks for is turned down.
pub async fn guest(mut sink: WsSink, mut rx: WsStream, (mut seal, mut open): (Sealer, Opener), n: u64, who: String, bot: String) -> Result<()> {
    let hello: Value = serde_json::from_slice(&opened(&mut open, &bytes(&mut rx).await?, 0)?)?;
    if hello["t"] != "hello" || hello["ic"] != true {
        let _ = sink.close().await;
        return Ok(());
    }
    let (tx, mut out) = mpsc::unbounded_channel::<Message>();
    let writer = tokio::spawn(async move {
        while let Some(m) = out.recv().await {
            let end = matches!(m, Message::Close(_));
            let m = match m {
                Message::Text(t) => seal.seal(0, t.as_bytes()).map(|c| Message::Binary(c.into())),
                Message::Binary(b) => seal.seal(1, b.as_ref()).map(|c| Message::Binary(c.into())),
                m => Ok(m),
            };
            let Ok(m) = m else { break };
            if sink.send(m).await.is_err() || end {
                break;
            }
        }
    });
    let send = |v: Value| {
        let _ = tx.send(Message::text(v.to_string()));
    };
    send(json!({"t": "hello_ok", "pages": [], "wake": false, "bin": 2, "guest": true}));
    let dev = intercom::guest_in(n, &who, &bot, hello["post"] == true, tx.clone());
    let mut sound: Option<(u32, Vec<u8>)> = None;
    loop {
        // (it's looked at each time: they may have switched it off since)
        let m = match timeout(Duration::from_secs(15), rx.next()).await {
            _ if !intercom::guest_may(&who) || tx.is_closed() => break,
            Err(_) => {
                let _ = tx.send(Message::Ping(Vec::new().into()));
                continue;
            }
            Ok(Some(Ok(Message::Binary(b)))) => match open.open(&b) {
                Ok(m) => m,
                Err(_) => break,
            },
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
            _ => break,
        };
        if m.0 != 0 {
            if let Some((rate, pcm)) = sound.as_mut()
                && pcm.len() + m.1.len() <= *rate as usize * 2 * intercom::LONGEST
            {
                pcm.extend_from_slice(&m.1);
            }
            continue;
        }
        let Ok(msg) = serde_json::from_slice::<Value>(&m.1) else { continue };
        match msg["t"].as_str().unwrap_or("") {
            "ping" => send(json!({"t": "pong"})),
            "ic" => {
                let dev = dev.clone();
                tokio::spawn(async move { intercom::tap(&dev, &msg).await });
            }
            "hush" => drop(intercom::hush(&dev)),
            "voice" if msg["note"] == true => sound = note(&dev, &msg, sound),
            "voice" if msg["on"] != true => {}
            "voice" | "ask" | "press" => {
                send(json!({"t": "stop_listening"}));
                send(json!({"t": "error", "text": "Someone else is signed in on the PC, so only Intercom works here"}));
            }
            _ => {}
        }
    }
    intercom::guest_out(n);
    let _ = tx.send(Message::Close(None));
    drop(tx);
    let _ = timeout(SOON, writer).await;
    Ok(())
}
/// A device starts or ends a recording for Intercom.
pub fn note(dev: &str, msg: &Value, sound: Option<(u32, Vec<u8>)>) -> Option<(u32, Vec<u8>)> {
    if msg["on"] == true {
        intercom::hush(dev);
        let rate = msg["rate"].as_u64().unwrap_or(16_000).clamp(8_000, 48_000) as u32;
        return intercom::wants_audio(dev).then(|| (rate, vec![]));
    }
    if let Some((rate, pcm)) = sound.filter(|_| msg["cancel"] != true) {
        intercom::recorded(dev, pcm, rate);
    }
    None
}
/// A message for whoever listens on the home network, if it was for this.
pub async fn hear(sock: &tokio::net::UdpSocket, msg: &str, from: SocketAddr) -> bool {
    if !msg.starts_with(FIND) {
        return false;
    }
    if let Some(a) = answer(msg).filter(|_| !crate::doors::shut()) {
        let _ = sock.send_to(a.as_bytes(), from).await;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_get_the_same() {
        let ((a, pa), (b, pb)) = (fresh().unwrap(), fresh().unwrap());
        let x = made(&a, &first32(&pb), &pa, &pb).unwrap();
        let y = made(&b, &first32(&pa), &pa, &pb).unwrap();
        assert!(x.key == y.key && x.id == y.id && x.code == y.code && x.code.len() == 6 && x.key.len() == 64 && x.id.len() == 32);
        // somebody in the middle, with a key of their own for each side: the numbers don't match
        let (m, pm) = fresh().unwrap();
        let z = made(&m, &first32(&pb), &pm, &pb).unwrap();
        assert!(z.key != x.key && (z.code != x.code || made(&m, &first32(&pa), &pa, &pm).unwrap().code != x.code));
        assert!(made(&a, &[0; 32], &pa, &pb).is_err(), "a key that gives everybody the same secret");
    }
    #[test]
    fn a_promise_holds() {
        let (_, a) = fresh().unwrap();
        let (_, b) = fresh().unwrap();
        assert_eq!(promise(&a[..32], &a[32..]), promise(&a[..32], &a[32..]));
        assert_ne!(promise(&a[..32], &a[32..]), promise(&b[..32], &b[32..]));
    }
    #[test]
    fn reads_only_its_own_answers() {
        let from: SocketAddr = "192.168.1.9:8765".parse().unwrap();
        let t = format!("{HERE}0011223344556677 {}", json!({"pc": "ab12", "people": [["main", "Sam"], ["../x", "Bad"], ["alex-1", ""]]}));
        let l = read_answer(&t, "0011223344556677", from);
        assert!(l.len() == 1 && l[0].name == "Sam" && l[0].id == "main");
        assert!(read_answer(&t, "ffffffffffffffff", from).is_empty() && read_answer("nonsense", "0011223344556677", from).is_empty());
    }
}
