//! Live audio visualizers. Captures what the computer is playing (Windows
//! loopback) or the microphone, and draws a spectrum, a waveform or a ring.

use crate::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

const KEEP: usize = 4096;
const FFT: usize = 2048;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// Default input device.
    Mic,
    /// What the default output device is playing (loopback; Windows/WASAPI).
    System,
}

/// A running capture; the newest mono samples are kept in a ring.
pub struct Capture {
    samples: Arc<Mutex<Vec<f32>>>,
    _stream: cpal::Stream,
    pub rate: f64,
}

fn build<T>(dev: &cpal::Device, cfg: cpal::StreamConfig, buf: Arc<Mutex<Vec<f32>>>) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + Sample,
    f32: FromSample<T>,
{
    let ch = (cfg.channels as usize).max(1);
    dev.build_input_stream(
        cfg,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let Ok(mut b) = buf.lock() else { return };
            for frame in data.chunks(ch) {
                b.push(frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / ch as f32);
            }
            let extra = b.len().saturating_sub(KEEP);
            b.drain(..extra);
        },
        |_| {},
        None,
    )
}

impl Capture {
    pub fn open(src: Source) -> Result<Capture, String> {
        let host = cpal::default_host();
        let (dev, sup) = match src {
            Source::Mic => {
                let d = host.default_input_device().ok_or("no microphone found")?;
                let c = d.default_input_config().map_err(|e| e.to_string())?;
                (d, c)
            }
            Source::System => {
                let d = host.default_output_device().ok_or("no output device found")?;
                let c = d.default_output_config().map_err(|e| e.to_string())?;
                (d, c)
            }
        };
        let samples = Arc::new(Mutex::new(Vec::with_capacity(KEEP * 2)));
        let cfg = sup.config();
        let b = samples.clone();
        let stream = match sup.sample_format() {
            cpal::SampleFormat::F32 => build::<f32>(&dev, cfg, b),
            cpal::SampleFormat::I16 => build::<i16>(&dev, cfg, b),
            cpal::SampleFormat::U16 => build::<u16>(&dev, cfg, b),
            cpal::SampleFormat::I32 => build::<i32>(&dev, cfg, b),
            f => return Err(format!("unsupported sample format {f:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Capture { samples, _stream: stream, rate: sup.sample_rate() as f64 })
    }

    /// Newest `n` samples, oldest first (zero-padded at the start).
    pub fn latest(&self, n: usize) -> Vec<f32> {
        let b = self.samples.lock().map(|b| b.clone()).unwrap_or_default();
        let mut out = vec![0.0; n.saturating_sub(b.len())];
        out.extend_from_slice(&b[b.len().saturating_sub(n)..]);
        out
    }
}

/// In-place iterative radix-2 FFT; `re.len()` must be a power of two.
pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -TAU / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Opens the device on first use, then turns samples into smoothed bands.
struct Analyzer {
    want: Source,
    cap: Option<Result<Capture, String>>,
    bands: Vec<f64>,
    peaks: Vec<f64>,
    loud: f64,
}

impl Analyzer {
    fn new(s: &str) -> Self {
        let want = if s.eq_ignore_ascii_case("mic") { Source::Mic } else { Source::System };
        Self { want, cap: None, bands: vec![], peaks: vec![], loud: 1e-3 }
    }

    fn capture(&mut self) -> Result<&Capture, String> {
        if self.cap.is_none() {
            // Loopback is not available everywhere: fall back to the microphone.
            let c = Capture::open(self.want).or_else(|e| if self.want == Source::System { Capture::open(Source::Mic) } else { Err(e) });
            self.cap = Some(c);
        }
        match self.cap.as_ref() {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => Err(e.clone()),
            None => Err("no capture".into()),
        }
    }

    /// `n` log-spaced bands (40 Hz..16 kHz), 0..1, with falling peaks.
    fn spectrum(&mut self, n: usize, dt: f64) -> Result<(), String> {
        let (samples, rate) = {
            let c = self.capture()?;
            (c.latest(FFT), c.rate)
        };
        let mut re: Vec<f64> = samples.iter().enumerate().map(|(i, &s)| s as f64 * (0.5 - 0.5 * (TAU * i as f64 / FFT as f64).cos())).collect();
        let mut im = vec![0.0; FFT];
        fft(&mut re, &mut im);
        let mag: Vec<f64> = (0..FFT / 2).map(|i| re[i].hypot(im[i])).collect();
        let bin = |f: f64| ((f / rate * FFT as f64) as usize).clamp(1, FFT / 2 - 1);
        let raw: Vec<f64> = (0..n)
            .map(|b| {
                let f0 = 40.0 * (400.0f64).powf(b as f64 / n as f64);
                let f1 = 40.0 * (400.0f64).powf((b + 1) as f64 / n as f64);
                let (a, z) = (bin(f0), bin(f1).max(bin(f0) + 1));
                mag[a..z].iter().cloned().fold(0.0, f64::max)
            })
            .collect();
        // Auto gain: follow the loudest band, forget slowly.
        let top = raw.iter().cloned().fold(0.0, f64::max);
        self.loud = self.loud.max(top) * (1.0 - dt * 0.15) + top * dt * 0.15;
        let loud = self.loud.max(1e-3);
        if self.bands.len() != n {
            self.bands = vec![0.0; n];
            self.peaks = vec![0.0; n];
        }
        for (i, r) in raw.iter().enumerate() {
            let v = ((r / loud).max(1e-4).log10() / 2.0 + 1.0).clamp(0.0, 1.0);
            self.bands[i] = v.max(self.bands[i] - dt * 2.5);
            self.peaks[i] = self.bands[i].max(self.peaks[i] - dt * 0.6);
        }
        Ok(())
    }
}

fn no_audio(c: &mut Canvas, e: &str) {
    c.center(c.cy(), &format!("no audio: {e}"), (255, 120, 120));
}

const fn e(name: &'static str, make: fn(&str) -> Effect) -> Entry {
    Entry { name, kind: Kind::Audio, make }
}

pub fn list() -> Vec<Entry> {
    vec![e("audio-bars", bars), e("audio-wave", wave), e("audio-ring", ring)]
}

fn bars(s: &str) -> Effect {
    let mut a = Analyzer::new(s);
    effect(move |c, _, dt| {
        let n = (c.w / 2).clamp(1, 96);
        if let Err(err) = a.spectrum(n, dt) {
            return no_audio(c, &err);
        }
        let h = c.h as f64;
        let bw = (c.w / n).max(1);
        for (i, (&v, &p)) in a.bands.iter().zip(&a.peaks).enumerate() {
            let x0 = (i * bw) as i32;
            let top = v * h;
            for r in 0..c.h {
                let fill = (top - r as f64).clamp(0.0, 1.0);
                if fill <= 0.0 {
                    break;
                }
                let k = r as f64 / h;
                let col = hsv(0.66 - k * 0.66, 0.8, 0.6 + 0.4 * k);
                let ch = crate::fx::V8[((fill * 8.0).round() as usize).clamp(1, 8)];
                for dx in 0..bw.saturating_sub(1).max(1) as i32 {
                    c.set(x0 + dx, c.h as i32 - 1 - r as i32, ch, col);
                }
            }
            let py = c.h as i32 - 1 - (p * h) as i32;
            for dx in 0..bw.saturating_sub(1).max(1) as i32 {
                c.set(x0 + dx, py, '▔', (255, 255, 255));
            }
        }
    })
}

fn wave(s: &str) -> Effect {
    let mut a = Analyzer::new(s);
    let mut gain = 1.0f64;
    effect(move |c, t, dt| {
        let samples = match a.capture() {
            Ok(cap) => cap.latest(c.w * 4),
            Err(err) => return no_audio(c, &err),
        };
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs())) as f64;
        gain = gain * (1.0 - dt) + (0.9 / peak.max(0.02)) * dt;
        let cy = c.h as f64 / 2.0;
        let mut prev: Option<(i32, i32)> = None;
        for x in 0..c.w {
            let s = samples.get(x * 4).copied().unwrap_or(0.0) as f64;
            let y = (cy - s * gain * cy).round() as i32;
            let col = hsv(x as f64 / c.w as f64 * 0.3 + t * 0.05, 0.7, 1.0);
            match prev {
                Some((px, py)) => c.line(px, py, x as i32, y, None, col),
                None => c.set(x as i32, y, '-', col),
            }
            prev = Some((x as i32, y));
        }
    })
}

fn ring(s: &str) -> Effect {
    let mut a = Analyzer::new(s);
    effect(move |c, t, dt| {
        if let Err(err) = a.spectrum(64, dt) {
            return no_audio(c, &err);
        }
        let (cx, cy) = (c.w as f64 / 2.0, c.h as f64 / 2.0);
        let base = (cy * 0.45).max(1.0);
        let bass = a.bands.iter().take(6).sum::<f64>() / 6.0;
        for (i, &v) in a.bands.iter().enumerate() {
            // Mirror the bands so the ring is symmetric.
            for side in [1.0, -1.0] {
                let ang = -PI / 2.0 + side * (i as f64 + 0.5) / 64.0 * PI + t * 0.1;
                let (r0, r1) = (base * (1.0 + bass * 0.3), base * (1.0 + bass * 0.3) + v * cy * 0.6);
                let p = |r: f64| ((cx + ang.cos() * r * 2.0) as i32, (cy + ang.sin() * r) as i32);
                let ((x0, y0), (x1, y1)) = (p(r0), p(r1));
                c.line(x0, y0, x1, y1, Some('█'), hsv(i as f64 / 64.0 * 0.8 + t * 0.03, 0.75, 0.5 + v * 0.5));
            }
        }
        c.center(c.cy(), if bass > 0.7 { "●" } else { "·" }, (255, 255, 255));
    })
}

#[cfg(test)]
mod tests {
    use super::fft;

    #[test]
    fn fft_finds_a_pure_tone() {
        let n = 256;
        let mut re: Vec<f64> = (0..n).map(|i| (std::f64::consts::TAU * 16.0 * i as f64 / n as f64).sin()).collect();
        let mut im = vec![0.0; n];
        fft(&mut re, &mut im);
        let mag: Vec<f64> = (0..n / 2).map(|i| re[i].hypot(im[i])).collect();
        let top = (0..n / 2).max_by(|&a, &b| mag[a].total_cmp(&mag[b])).unwrap();
        assert_eq!(top, 16);
    }
}
