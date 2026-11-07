//! Inline widgets for your own program's output: a spinner and multi-line
//! progress bars drawn in place, without taking over the screen.
//!
//! ```no_run
//! let sp = termanim::inline::Spinner::start("Downloading");
//! sp.set("Unpacking");
//! sp.finish("Done");
//!
//! let p = termanim::inline::Progress::new();
//! let a = p.add("assets.pak", 100);
//! a.inc(40);
//! p.finish();
//! ```

use std::fmt::Write as _;
use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const BRAILLE: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
pub const LINE: &[&str] = &["|", "/", "-", "\\"];
pub const ARC: &[&str] = &["◜", "◠", "◝", "◞", "◡", "◟"];
pub const DOTS: &[&str] = &[".  ", ".. ", "...", " ..", "  .", "   "];

/// Makes sure ANSI sequences work (enables VT processing on Windows).
fn enable_vt() {
    let _ = crossterm::execute!(io::stdout(), crossterm::style::ResetColor);
}

/// Background thread that redraws until stopped.
struct Ticker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Ticker {
    fn spawn(every: Duration, mut tick: impl FnMut(bool) + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let handle = thread::spawn(move || {
            while !s.load(Ordering::Relaxed) {
                tick(false);
                thread::sleep(every);
            }
            tick(true);
        });
        Self { stop, handle: Some(handle) }
    }

    fn halt(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.halt();
    }
}

/// A one-line spinner with a message. Drop or `finish` it to stop.
pub struct Spinner {
    msg: Arc<Mutex<String>>,
    ticker: Ticker,
}

impl Spinner {
    pub fn start(msg: impl Into<String>) -> Self {
        Self::with_frames(msg, BRAILLE)
    }

    pub fn with_frames(msg: impl Into<String>, frames: &'static [&'static str]) -> Self {
        let msg = Arc::new(Mutex::new(msg.into()));
        let m = msg.clone();
        let tty = io::stdout().is_terminal();
        if tty {
            enable_vt();
        }
        let mut i = 0;
        let ticker = Ticker::spawn(Duration::from_millis(80), move |last| {
            if !tty {
                return;
            }
            let mut out = io::stdout().lock();
            if last {
                let _ = write!(out, "\r\x1b[2K");
            } else {
                let text = m.lock().map(|s| s.clone()).unwrap_or_default();
                let _ = write!(out, "\r\x1b[2K\x1b[38;2;255;214;0m{}\x1b[0m {text}", frames[i % frames.len().max(1)]);
                i += 1;
            }
            let _ = out.flush();
        });
        Self { msg, ticker }
    }

    pub fn set(&self, msg: impl Into<String>) {
        if let Ok(mut m) = self.msg.lock() {
            *m = msg.into();
        }
    }

    /// Stops and leaves a green check line.
    pub fn finish(self, msg: &str) {
        self.end("\x1b[38;2;80;220;120m✔\x1b[0m", msg);
    }

    /// Stops and leaves a red cross line.
    pub fn fail(self, msg: &str) {
        self.end("\x1b[38;2;255;80;80m✖\x1b[0m", msg);
    }

    fn end(mut self, mark: &str, msg: &str) {
        self.ticker.halt();
        if io::stdout().is_terminal() {
            println!("{mark} {msg}");
        } else {
            // Keep only the symbol between the colour codes for logs and pipes.
            let plain = mark.split('m').nth(1).and_then(|s| s.split('\x1b').next()).unwrap_or("");
            println!("{plain} {msg}");
        }
    }
}

struct BarState {
    label: String,
    done: u64,
    total: u64,
    start: Instant,
}

/// One line of a [`Progress`]; cheap to clone and send to worker threads.
#[derive(Clone)]
pub struct Bar {
    bars: Arc<Mutex<Vec<BarState>>>,
    idx: usize,
}

impl Bar {
    fn with(&self, f: impl FnOnce(&mut BarState)) {
        if let Ok(mut b) = self.bars.lock() {
            f(&mut b[self.idx]);
        }
    }

    pub fn inc(&self, n: u64) {
        self.with(|b| b.done = (b.done + n).min(b.total));
    }

    pub fn set(&self, v: u64) {
        self.with(|b| b.done = v.min(b.total));
    }

    pub fn set_total(&self, total: u64) {
        self.with(|b| {
            b.total = total;
            b.done = b.done.min(total);
        });
    }
}

/// Multi-line progress bars redrawn in place ten times a second.
pub struct Progress {
    bars: Arc<Mutex<Vec<BarState>>>,
    ticker: Ticker,
}

impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

impl Progress {
    pub fn new() -> Self {
        let bars: Arc<Mutex<Vec<BarState>>> = Arc::default();
        let b = bars.clone();
        let tty = io::stdout().is_terminal();
        if tty {
            enable_vt();
        }
        let mut drawn = 0;
        let ticker = Ticker::spawn(Duration::from_millis(100), move |last| {
            // Not a terminal: print only the final state, once.
            if !tty && !last {
                return;
            }
            let Ok(bars) = b.lock() else { return };
            let mut s = String::new();
            if drawn > 0 {
                let _ = write!(s, "\x1b[{drawn}A");
            }
            for bar in bars.iter() {
                if tty {
                    s.push_str("\r\x1b[2K");
                }
                s.push_str(&line(bar, 30, tty));
                s.push('\n');
            }
            drawn = bars.len();
            let mut out = io::stdout().lock();
            let _ = out.write_all(s.as_bytes());
            let _ = out.flush();
        });
        Self { bars, ticker }
    }

    pub fn add(&self, label: impl Into<String>, total: u64) -> Bar {
        let mut v = self.bars.lock().expect("progress lock");
        v.push(BarState { label: label.into(), done: 0, total, start: Instant::now() });
        Bar { bars: self.bars.clone(), idx: v.len() - 1 }
    }

    /// Draws the final state and stops redrawing.
    pub fn finish(mut self) {
        self.ticker.halt();
    }
}

/// `label  ━━━━━━────  42%  12.0/s  eta 3s`
fn line(b: &BarState, width: usize, color: bool) -> String {
    let p = if b.total == 0 { 1.0 } else { b.done as f64 / b.total as f64 };
    let fill = (p * width as f64).round() as usize;
    let secs = b.start.elapsed().as_secs_f64().max(1e-3);
    let rate = b.done as f64 / secs;
    let tail = if p >= 1.0 {
        "done".to_string()
    } else if rate > 0.0 {
        format!("{rate:.1}/s  eta {:.0}s", (b.total - b.done) as f64 / rate)
    } else {
        String::new()
    };
    let label: String = b.label.chars().take(18).collect();
    let (on, off, reset) = if !color {
        ("", "", "")
    } else if p >= 1.0 {
        ("\x1b[38;2;80;220;120m", "\x1b[38;2;70;70;70m", "\x1b[0m")
    } else {
        ("\x1b[38;2;0;180;255m", "\x1b[38;2;70;70;70m", "\x1b[0m")
    };
    format!("{label:<18} {on}{}{off}{}{reset} {:>3}%  {tail}", "━".repeat(fill), "─".repeat(width - fill), (p * 100.0) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_line_shows_percent_and_done() {
        let mut b = BarState { label: "file".into(), done: 50, total: 200, start: Instant::now() };
        let l = line(&b, 10, false);
        assert!(l.starts_with("file") && l.contains(" 25%") && l.contains("━━━──────"), "{l}");
        b.done = 200;
        assert!(line(&b, 10, false).contains("100%  done"));
        b.total = 0;
        assert!(line(&b, 10, false).contains("100%"));
    }
}
