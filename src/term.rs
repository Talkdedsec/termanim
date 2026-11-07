use crate::{Canvas, Cell, Effect, Entry, Rgb, Theme};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Playback settings, all changeable live from the gallery's options panel.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Text or label handed to effects ("" = each effect's default).
    pub text: String,
    pub theme: Theme,
    /// Time multiplier: 0.5 is half speed.
    pub speed: f64,
    pub fps: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { text: String::new(), theme: Theme::Original, speed: 1.0, fps: 30 }
    }
}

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

/// Terminal-sized canvas plus effect time.
struct Stage {
    c: Canvas,
    buf: String,
    t: f64,
    last: Instant,
}

impl Stage {
    fn new() -> Self {
        Self { c: Canvas::new(0, 0), buf: String::new(), t: 0.0, last: Instant::now() }
    }

    /// Fits the canvas to the terminal, advances time unless paused and draws `fx`.
    fn draw(&mut self, fx: &mut Effect, s: &Settings, paused: bool) -> io::Result<()> {
        let (w, h) = terminal::size()?;
        // Last row is kept for the status bar so drawing never scrolls the screen.
        let (w, h) = ((w as usize).max(1), (h as usize).saturating_sub(1).max(1));
        if (w, h) != (self.c.w, self.c.h) {
            self.c.resize(w, h);
            execute!(io::stdout(), terminal::Clear(terminal::ClearType::All))?;
        }
        let real = self.last.elapsed().as_secs_f64().min(0.25);
        self.last = Instant::now();
        let dt = if paused { 0.0 } else { real * s.speed };
        self.t += dt;
        self.c.clear();
        fx(&mut self.c, self.t, dt);
        s.theme.apply(&mut self.c);
        Ok(())
    }

    fn show(&mut self, bar: &str) -> io::Result<()> {
        self.c.render(&mut self.buf);
        let _ = write!(self.buf, "\x1b[{};1H\x1b[2K\x1b[38;2;130;130;130m", self.c.h + 1);
        self.buf.extend(bar.chars().take(self.c.w.saturating_sub(1)));
        self.buf.push_str("\x1b[0m");
        let mut out = io::stdout();
        out.write_all(self.buf.as_bytes())?;
        out.flush()
    }
}

/// Waits for the rest of the frame; returns a key press if one came.
fn key(frame: Instant, fps: u32) -> io::Result<Option<KeyEvent>> {
    let budget = Duration::from_secs_f64(1.0 / fps.max(1) as f64).saturating_sub(frame.elapsed());
    if event::poll(budget)?
        && let Event::Key(k) = event::read()?
        && k.kind != KeyEventKind::Release
    {
        return Ok(Some(k));
    }
    Ok(None)
}

fn is_quit(k: &KeyEvent) -> bool {
    matches!(k.code, KeyCode::Char('q') | KeyCode::Esc) || (k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL))
}

/// Plays one effect full screen until a key press or until `secs` elapse.
pub fn play(fx: Effect, fps: u32, secs: Option<f64>) -> io::Result<()> {
    play_with(fx, &Settings { fps, ..Settings::default() }, secs)
}

pub fn play_with(mut fx: Effect, s: &Settings, secs: Option<f64>) -> io::Result<()> {
    let _scr = Screen::open()?;
    let mut st = Stage::new();
    let start = Instant::now();
    loop {
        let frame = Instant::now();
        if secs.is_some_and(|x| start.elapsed().as_secs_f64() >= x) {
            return Ok(());
        }
        st.draw(&mut fx, s, false)?;
        st.show("")?;
        if key(frame, s.fps)?.is_some() {
            return Ok(());
        }
    }
}

enum Overlay {
    None,
    Search { q: String, sel: usize },
    Options { row: usize, edit: Option<String> },
}

const OPTION_ROWS: usize = 5;
const SPEEDS: [f64; 9] = [0.1, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0];

fn step_speed(cur: f64, step: i32) -> f64 {
    let i = SPEEDS.iter().position(|&v| v >= cur - 1e-9).unwrap_or(SPEEDS.len() - 1) as i32;
    SPEEDS[(i + step).clamp(0, SPEEDS.len() as i32 - 1) as usize]
}

/// Browses `list`: arrows switch, `/` searches, `o` opens live options, `f` marks favourites.
pub fn gallery(list: &[Entry], settings: Settings) -> io::Result<()> {
    if list.is_empty() {
        return Ok(());
    }
    let _scr = Screen::open()?;
    let mut s = settings;
    let mut favs = load_favs();
    let (mut i, mut paused, mut only_favs) = (0, false, false);
    let mut fx = (list[0].make)(&s.text);
    let mut st = Stage::new();
    let mut ov = Overlay::None;
    loop {
        let frame = Instant::now();
        st.draw(&mut fx, &s, paused)?;
        match &ov {
            Overlay::Search { q, sel } => draw_search(&mut st.c, list, q, *sel),
            Overlay::Options { row, edit } => draw_options(&mut st.c, &s, only_favs, *row, edit.as_deref()),
            Overlay::None => {}
        }
        let e = list[i];
        let star = if favs.contains(e.name) { "*" } else { " " };
        let flags = format!("{}{}", if paused { "  [paused]" } else { "" }, if only_favs { "  [favourites]" } else { "" });
        st.show(&format!(
            " {star}{:>2}/{}  {}  ({:?}){flags}   <- -> switch  / search  o options  f fav  space pause  q quit",
            i + 1,
            list.len(),
            e.name,
            e.kind
        ))?;

        let Some(k) = key(frame, s.fps)? else { continue };
        let (mut goto, mut rebuild, mut next_ov) = (None, false, None);
        match &mut ov {
            Overlay::Search { q, sel } => {
                let hits = search(list, q);
                match k.code {
                    KeyCode::Esc => next_ov = Some(Overlay::None),
                    KeyCode::Enter => {
                        goto = hits.get(*sel).copied();
                        next_ov = Some(Overlay::None);
                    }
                    KeyCode::Up => *sel = sel.saturating_sub(1),
                    KeyCode::Down => *sel = (*sel + 1).min(hits.len().saturating_sub(1)),
                    KeyCode::Backspace => {
                        q.pop();
                        *sel = 0;
                    }
                    KeyCode::Char(ch) => {
                        q.push(ch);
                        *sel = 0;
                    }
                    _ => {}
                }
            }
            Overlay::Options { row, edit: Some(buf) } => match k.code {
                KeyCode::Esc => next_ov = Some(Overlay::Options { row: *row, edit: None }),
                KeyCode::Enter => {
                    s.text = buf.clone();
                    rebuild = true;
                    next_ov = Some(Overlay::Options { row: *row, edit: None });
                }
                KeyCode::Backspace => _ = buf.pop(),
                KeyCode::Char(ch) => buf.push(ch),
                _ => {}
            },
            Overlay::Options { row, edit } => {
                let step = match k.code {
                    KeyCode::Left => -1,
                    KeyCode::Right => 1,
                    _ => 0,
                };
                match k.code {
                    KeyCode::Esc | KeyCode::Char('o') => next_ov = Some(Overlay::None),
                    KeyCode::Up => *row = row.saturating_sub(1),
                    KeyCode::Down => *row = (*row + 1).min(OPTION_ROWS - 1),
                    KeyCode::Enter if *row == 0 => *edit = Some(s.text.clone()),
                    _ if step != 0 => match *row {
                        0 => *edit = Some(s.text.clone()),
                        1 => s.theme = s.theme.cycle(step),
                        2 => s.speed = step_speed(s.speed, step),
                        3 => s.fps = (s.fps as i32 + step * 5).clamp(5, 120) as u32,
                        _ => only_favs = !only_favs,
                    },
                    _ => {}
                }
            }
            Overlay::None => match k.code {
                _ if is_quit(&k) => return Ok(()),
                KeyCode::Right | KeyCode::Char('n') => goto = Some(step_entry(list, i, 1, only_favs, &favs)),
                KeyCode::Left | KeyCode::Char('p') => goto = Some(step_entry(list, i, -1, only_favs, &favs)),
                KeyCode::Char('/') | KeyCode::Char('m') => next_ov = Some(Overlay::Search { q: String::new(), sel: 0 }),
                KeyCode::Char('o') => next_ov = Some(Overlay::Options { row: 0, edit: None }),
                KeyCode::Char('f') => {
                    if !favs.remove(e.name) {
                        favs.insert(e.name.to_string());
                    }
                    save_favs(&favs);
                }
                KeyCode::Char('v') => only_favs = !only_favs,
                KeyCode::Char(' ') => paused = !paused,
                KeyCode::Char('r') => rebuild = true,
                KeyCode::Char('t') => s.theme = s.theme.cycle(1),
                KeyCode::Char('+') => s.fps = (s.fps + 5).min(120),
                KeyCode::Char('-') => s.fps = s.fps.saturating_sub(5).max(5),
                KeyCode::Char(']') => s.speed = step_speed(s.speed, 1),
                KeyCode::Char('[') => s.speed = step_speed(s.speed, -1),
                _ => {}
            },
        }
        if let Some(o) = next_ov {
            ov = o;
        }
        if let Some(j) = goto {
            i = j;
            rebuild = true;
        }
        if rebuild {
            fx = (list[i].make)(&s.text);
            st.t = 0.0;
        }
    }
}

fn search(list: &[Entry], q: &str) -> Vec<usize> {
    let q = q.to_lowercase();
    (0..list.len())
        .filter(|&j| list[j].name.contains(&q) || format!("{:?}", list[j].kind).to_lowercase().contains(&q))
        .collect()
}

/// Next index in direction `dir`, skipping non-favourites when `only` is on.
fn step_entry(list: &[Entry], i: usize, dir: i32, only: bool, favs: &BTreeSet<String>) -> usize {
    let n = list.len() as i32;
    (1..=n)
        .map(|k| (i as i32 + dir * k).rem_euclid(n) as usize)
        .find(|&j| !only || favs.is_empty() || favs.contains(list[j].name))
        .unwrap_or(i)
}

const PANEL_BG: Rgb = (22, 22, 22);
const ACCENT: Rgb = (255, 214, 0);

fn ptext(c: &mut Canvas, x: i32, y: i32, s: &str, fg: Rgb, bg: Rgb) {
    for (k, ch) in s.chars().enumerate() {
        c.put(x + k as i32, y, Cell { ch, fg, bg: Some(bg) });
    }
}

fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, title: &str) {
    for yy in 0..h {
        for xx in 0..w {
            let ch = match (xx, yy) {
                (0, 0) => '┌',
                (_, 0) if xx == w - 1 => '┐',
                (0, _) if yy == h - 1 => '└',
                _ if xx == w - 1 && yy == h - 1 => '┘',
                (_, 0) => '─',
                _ if yy == h - 1 => '─',
                (0, _) => '│',
                _ if xx == w - 1 => '│',
                _ => ' ',
            };
            c.put(x + xx, y + yy, Cell { ch, fg: (90, 90, 90), bg: Some(PANEL_BG) });
        }
    }
    ptext(c, x + 2, y, &format!(" {title} "), ACCENT, PANEL_BG);
}

fn fit(s: &str, w: usize) -> String {
    let mut v: String = s.chars().take(w).collect();
    let n = v.chars().count();
    v.extend(std::iter::repeat_n(' ', w - n));
    v
}

fn draw_search(c: &mut Canvas, list: &[Entry], q: &str, sel: usize) {
    let w = 46.min(c.w as i32);
    let h = (c.h as i32 - 2).clamp(5, 24);
    let (x, y) = (c.cx() - w / 2, 1);
    panel(c, x, y, w, h, "search");
    let inner = (w - 4).max(1) as usize;
    ptext(c, x + 2, y + 1, &fit(&format!("> {q}_"), inner), (240, 240, 240), PANEL_BG);
    let hits = search(list, q);
    let rows = (h - 5).max(1) as usize;
    let start = sel.saturating_sub(rows - 1);
    for (k, &j) in hits.iter().enumerate().skip(start).take(rows) {
        let line = fit(&format!("{:<22}{:?}", list[j].name, list[j].kind), inner);
        let (fg, bg) = if k == sel { ((20, 20, 20), ACCENT) } else { ((200, 200, 200), PANEL_BG) };
        ptext(c, x + 2, y + 3 + (k - start) as i32, &line, fg, bg);
    }
    ptext(c, x + 2, y + h - 2, &fit(&format!("{} found  enter play  esc close", hits.len()), inner), (110, 110, 110), PANEL_BG);
}

fn draw_options(c: &mut Canvas, s: &Settings, only_favs: bool, row: usize, edit: Option<&str>) {
    let w = 42.min(c.w as i32);
    let (x, y) = (c.w as i32 - w - 1, 1);
    panel(c, x, y, w, OPTION_ROWS as i32 + 5, "options");
    let text = match edit {
        Some(b) => format!("{b}_"),
        None if s.text.is_empty() => "(default)".into(),
        None => s.text.clone(),
    };
    let rows = [
        ("Text", text),
        ("Theme", format!("< {} >", s.theme.name())),
        ("Speed", format!("< {:.2}x >", s.speed)),
        ("FPS", format!("< {} >", s.fps)),
        ("Favourites only", format!("< {} >", if only_favs { "on" } else { "off" })),
    ];
    let inner = (w - 4).max(1) as usize;
    for (k, (label, val)) in rows.iter().enumerate() {
        let on = k == row;
        let line = fit(&format!("{}{:<16}{val}", if on { "> " } else { "  " }, label), inner);
        ptext(c, x + 2, y + 1 + k as i32, &line, if on { ACCENT } else { (200, 200, 200) }, PANEL_BG);
    }
    let hint = if edit.is_some() { "type, enter apply, esc cancel" } else { "up/down select  left/right change" };
    ptext(c, x + 2, y + OPTION_ROWS as i32 + 2, &fit(hint, inner), (110, 110, 110), PANEL_BG);
    ptext(c, x + 2, y + OPTION_ROWS as i32 + 3, &fit("t theme  [ ] speed  r restart", inner), (110, 110, 110), PANEL_BG);
}

fn fav_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("termanim").join("favorites.txt"))
}

fn load_favs() -> BTreeSet<String> {
    fav_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.lines().filter(|l| !l.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

/// Favourites are a convenience; a failed write only loses the mark.
fn save_favs(f: &BTreeSet<String>) {
    if let Some(p) = fav_path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, f.iter().cloned().collect::<Vec<_>>().join("\n"));
    }
}
