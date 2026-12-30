//! Noise cancelling for this PC's microphone (RNNoise, by way of nnnoiseless), and the record and
//! play back test. Everything stays in this program's memory: nothing is saved or sent anywhere.

use nnnoiseless::DenoiseState;

/// The rate RNNoise works at, and how much it takes at a time (10 ms).
pub const RATE: u32 = 48_000;
const FRAME: usize = DenoiseState::FRAME_SIZE;

/// Straight-line resampling, from one rate to another.
pub struct Resample {
    step: f64,
    pos: f64,
    prev: f32,
}
impl Resample {
    pub fn new(from: u32, to: u32) -> Resample {
        Resample { step: from.max(1) as f64 / to.max(1) as f64, pos: 0.0, prev: 0.0 }
    }
    pub fn push(&mut self, v: f32, mut out: impl FnMut(f32)) {
        while self.pos < 1.0 {
            out(self.prev + (v - self.prev) * self.pos as f32);
            self.pos += self.step;
        }
        self.pos -= 1.0;
        self.prev = v;
    }
}

/// The cancelling itself: 48 kHz in and out, a frame (10 ms) behind.
struct Frames {
    state: Box<DenoiseState<'static>>,
    input: Vec<f32>,
    /// the frame before, untouched: it lines up with what RNNoise gives back now
    dry: Vec<f32>,
}
impl Frames {
    fn new() -> Frames {
        Frames { state: DenoiseState::new(), input: Vec::with_capacity(FRAME), dry: vec![0.0; FRAME] }
    }
    /// `v` is from -1 to 1; `strength` from 0 (as heard) to 1 (all of RNNoise).
    fn push(&mut self, v: f32, strength: f32, mut out: impl FnMut(f32)) {
        self.input.push(v * 32768.0); // RNNoise counts in 16-bit steps
        if self.input.len() < FRAME {
            return;
        }
        let mut clean = [0.0f32; FRAME];
        self.state.process_frame(&mut clean, &self.input);
        for (c, d) in clean.iter().zip(&self.dry) {
            out(((d + (c - d) * strength) / 32768.0).clamp(-1.0, 1.0));
        }
        std::mem::swap(&mut self.dry, &mut self.input);
        self.input.clear();
    }
}

/// From the microphone's rate to cleaned 48 kHz.
pub struct Clean {
    up: Resample,
    frames: Frames,
}
impl Clean {
    pub fn new(rate: u32) -> Clean {
        Clean { up: Resample::new(rate, RATE), frames: Frames::new() }
    }
    pub fn push(&mut self, v: f32, strength: f32, out: &mut impl FnMut(f32)) {
        let Clean { up, frames } = self;
        up.push(v, |s| frames.push(s, strength, &mut *out));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &[f32], strength: f32) -> Vec<f32> {
        let mut c = Clean::new(RATE);
        let mut out = vec![];
        for &v in input {
            c.push(v, strength, &mut |s| out.push(s));
        }
        out
    }
    fn power(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32
    }

    #[test]
    fn hiss_is_taken_out() {
        let mut seed = 1u32;
        let hiss: Vec<f32> = (0..RATE * 3).map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as f32 / 65_536.0 * 0.1 - 0.05
        }).collect();
        let from = RATE as usize;
        let (all, none) = (run(&hiss, 1.0), run(&hiss, 0.0));
        assert!(power(&all[from..]) < power(&hiss[from..]) * 0.2, "{} {}", power(&all[from..]), power(&hiss[from..]));
        // at nothing it is what went in, two frames late (ours and the resampler's sample)
        let late = FRAME + 1;
        for i in from..from + 100 {
            assert!((none[i] - hiss[i - late]).abs() < 1e-4, "{i}");
        }
    }

    #[test]
    fn resampling_keeps_the_length() {
        let mut r = Resample::new(44_100, RATE);
        let mut n = 0;
        for _ in 0..44_100 {
            r.push(0.5, |_| n += 1);
        }
        assert!((n - RATE as i32).abs() <= 2, "{n}");
    }
}
