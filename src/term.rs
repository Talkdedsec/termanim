use crate::{Canvas, Effect, Entry};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::time::{Duration, Instant};

/// Alternate screen + raw mode, restored on drop (also on panic).
struct Screen;

impl Screen {
    fn open() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let s = Screen;
        execute!(io::stdout(), terminal::EnterAlternateScreen, cursor::Hide)?;
        Ok(s)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

enum Key {
    Quit,
    Next,
    Prev,
}

/// Plays one effect full screen until a key press or until `secs` elapse.
pub fn play(mut fx: Effect, fps: u32, secs: Option<f64>) -> io::Result<()> {
    let _s = Screen::open()?;
    let mut fps = fps.max(1);
    run(&mut fx, &mut fps, secs, |_| None).map(drop)
}

/// Browses `list` with arrow keys; `+`/`-` change fps, `q` quits.
pub fn gallery(list: &[Entry], text: &str, fps: u32) -> io::Result<()> {
    if list.is_empty() {
        return Ok(());
    }
    let _s = Screen::open()?;
    let (n, mut i, mut fps) = (list.len(), 0, fps.max(1));
    loop {
        let e = list[i];
        let mut fx = (e.make)(text);
        let bar = |fps: u32| {
            Some(format!(" {:>2}/{n}  {}  ({:?})    <- -> switch   +/- fps {fps}   q quit", i + 1, e.name, e.kind))
        };
        match run(&mut fx, &mut fps, None, bar)? {
            Key::Quit => return Ok(()),
            Key::Next => i = (i + 1) % n,
            Key::Prev => i = (i + n - 1) % n,
        }
    }
}

fn run(fx: &mut Effect, fps: &mut u32, secs: Option<f64>, bar: impl Fn(u32) -> Option<String>) -> io::Result<Key> {
    let mut out = io::stdout();
    let (mut c, mut buf) = (Canvas::new(0, 0), String::new());
    let browsing = bar(*fps).is_some();
    let start = Instant::now();
    let mut last = 0.0;
    loop {
        let frame = Instant::now();
        let (w, h) = terminal::size()?;
        // Last row is kept for the status bar so drawing never scrolls the screen.
        let (w, h) = ((w as usize).max(1), (h as usize).saturating_sub(1).max(1));
        if (w, h) != (c.w, c.h) {
            c.resize(w, h);
            execute!(out, terminal::Clear(terminal::ClearType::All))?;
        }
        let t = start.elapsed().as_secs_f64();
        if secs.is_some_and(|s| t >= s) {
            return Ok(Key::Quit);
        }
        c.clear();
        fx(&mut c, t, (t - last).min(0.25));
        last = t;
        c.render(&mut buf);
        let _ = write!(buf, "\x1b[{};1H\x1b[2K", h + 1);
        if let Some(b) = bar(*fps) {
            buf.push_str("\x1b[38;2;130;130;130m");
            buf.extend(b.chars().take(w.saturating_sub(1)));
            buf.push_str("\x1b[0m");
        }
        out.write_all(buf.as_bytes())?;
        out.flush()?;

        let budget = Duration::from_secs_f64(1.0 / *fps as f64).saturating_sub(frame.elapsed());
        if event::poll(budget)? {
            let Event::Key(k) = event::read()? else { continue };
            if k.kind != KeyEventKind::Press {
                continue;
            }
            match k.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(Key::Quit),
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok(Key::Quit),
                KeyCode::Char('+') => *fps = (*fps + 5).min(120),
                KeyCode::Char('-') => *fps = fps.saturating_sub(5).max(5),
                KeyCode::Right | KeyCode::Char('n') | KeyCode::Char(' ') if browsing => return Ok(Key::Next),
                KeyCode::Left | KeyCode::Char('p') if browsing => return Ok(Key::Prev),
                _ if !browsing => return Ok(Key::Quit),
                _ => {}
            }
        }
    }
}
