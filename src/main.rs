use std::{env, fs, process};
use termanim::mesh::Mesh;
use termanim::script::Script;
use termanim::{Kind, Settings, Theme, effects, find, fx, gallery, play_with};

const GROUPS: [(Kind, &str); 6] = [
    (Kind::Loader, "loaders"),
    (Kind::Text, "text"),
    (Kind::Scene, "scenes"),
    (Kind::Physics, "physics"),
    (Kind::Model, "models"),
    (Kind::Audio, "audio"),
];

const HELP: &str = "termanim - ASCII animations for the terminal

usage:
  termanim                      browse every effect (<- -> switch, / search, o options, q quit)
  termanim <group>              browse one group: loaders text scenes physics models audio
                                (audio uses what the PC plays; --text mic for the microphone)
  termanim list                 list effect names
  termanim play <name>          play one effect, any key quits
  termanim frames <file>        play ASCII art frames separated by '---' lines
  termanim export <name|file.tm> <out.gif|.svg|.txt>
                                record an effect or script (--cols 80 --rows 24 --fps 15 --secs 4 --font f.ttf)
  termanim script <file.tm>     play a timeline: effects, transitions and layers (see examples/intro.tm)
  termanim model <file.obj>     spin a 3D model, lit and shaded
  termanim image <file>         show a png/jpg/webp/bmp or play a gif (--mode blocks|braille|ascii|edges)

options:
  --text <s>   text or label shown by the effect
  --fps <n>    frames per second (default 30, frames: 8)
  --secs <n>   stop after n seconds (play / frames)
  --speed <n>  time multiplier, e.g. 0.5 or 2
  --theme <t>  original matrix amber neon gold ice fire mono

gallery keys:
  <- ->  switch      /  search      o  options (text, theme, speed, fps)
  f  favourite       v  favourites only      space  pause      r  restart
  t  next theme      [ ]  speed      + -  fps      q  quit";

fn main() {
    if let Err(e) = run() {
        eprintln!("termanim: {e}");
        process::exit(1);
    }
}

fn take(args: &mut Vec<String>, flag: &str) -> Result<Option<String>, String> {
    let Some(i) = args.iter().position(|a| a == flag) else { return Ok(None) };
    if i + 1 >= args.len() {
        return Err(format!("{flag} needs a value"));
    }
    args.remove(i);
    Ok(Some(args.remove(i)))
}

fn num(args: &mut Vec<String>, flag: &str) -> Result<Option<f64>, String> {
    take(args, flag)?
        .map(|s| s.parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0).ok_or(format!("{flag}: positive number expected, got '{s}'")))
        .transpose()
}

// Some flags are only read by commands behind the media/export features.
#[cfg_attr(not(all(feature = "media", feature = "export")), allow(unused_variables))]
fn run() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let text = take(&mut args, "--text")?.unwrap_or_default();
    let fps = num(&mut args, "--fps")?;
    let secs = num(&mut args, "--secs")?;
    let speed = num(&mut args, "--speed")?.unwrap_or(1.0);
    let mode = take(&mut args, "--mode")?;
    let (cols, rows, font) = (num(&mut args, "--cols")?, num(&mut args, "--rows")?, take(&mut args, "--font")?);
    let theme = match take(&mut args, "--theme")? {
        Some(t) => Theme::parse(&t).ok_or(format!("unknown theme '{t}', one of: {}", Theme::ALL.map(Theme::name).join(" ")))?,
        None => Theme::Original,
    };
    let rate = |default: f64| fps.unwrap_or(default).clamp(1.0, 120.0) as u32;
    let settings = |default_fps: f64| Settings { text: text.clone(), theme, speed, fps: rate(default_fps) };
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let group = |k: Kind| effects().into_iter().filter(|e| e.kind == k).collect::<Vec<_>>();
    let io = |r: std::io::Result<()>| r.map_err(|e| e.to_string());
    match args.as_slice() {
        [] => io(gallery(&effects(), settings(30.0))),
        [g] if GROUPS.iter().any(|(_, n)| n == g) => {
            let k = GROUPS.iter().find(|(_, n)| n == g).map(|(k, _)| *k).unwrap_or(Kind::Scene);
            io(gallery(&group(k), settings(30.0)))
        }
        ["list"] => {
            for (k, title) in GROUPS {
                let names: Vec<_> = group(k).iter().map(|e| e.name).collect();
                println!("{title} ({}):\n  {}\n", names.len(), names.join("  "));
            }
            Ok(())
        }
        #[cfg(feature = "media")]
        ["image", path] => {
            use termanim::media::{Clip, Mode, clip_effect};
            let mode = match &mode {
                Some(m) => Mode::parse(m).ok_or(format!("unknown mode '{m}', one of: ascii blocks braille edges"))?,
                None => Mode::Blocks,
            };
            let clip = Clip::open(path).map_err(|e| format!("{path}: {e}"))?;
            io(play_with(clip_effect(clip, mode), &settings(30.0), secs))
        }
        #[cfg(feature = "export")]
        ["export", what, out] => {
            use termanim::export;
            let fx = if what.ends_with(".tm") {
                let src = fs::read_to_string(what).map_err(|e| format!("{what}: {e}"))?;
                Script::parse(&src).map_err(|e| format!("{what}: {e}"))?.into_effect()
            } else {
                (find(what).ok_or(format!("unknown effect '{what}', see `termanim list`"))?.make)(&text)
            };
            let (cols, rows) = (cols.unwrap_or(80.0) as usize, rows.unwrap_or(24.0) as usize);
            let fps = fps.unwrap_or(15.0).clamp(1.0, 60.0);
            let frames = export::record(fx, cols, rows, fps / speed, secs.unwrap_or(4.0), theme);
            let bytes = match out.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
                Some("gif") => {
                    let font = export::load_font(font.as_deref().map(std::path::Path::new))?;
                    export::to_gif(&frames, fps, &font, 16.0)?
                }
                Some("svg") => export::to_svg(&frames, fps).into_bytes(),
                Some("txt") => export::to_text(&frames).into_bytes(),
                _ => return Err("output must end in .gif, .svg or .txt".into()),
            };
            fs::write(out, &bytes).map_err(|e| format!("{out}: {e}"))?;
            println!("{out}: {} frames, {} KB", frames.len(), bytes.len() / 1024);
            Ok(())
        }
        ["script", path] => {
            let src = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let sc = Script::parse(&src).map_err(|e| format!("{path}: {e}"))?;
            let mut s = settings(sc.fps.map_or(30.0, f64::from));
            s.theme = sc.theme.unwrap_or(s.theme);
            // A non-looping script ends on its own unless --secs says otherwise.
            let stop = secs.or((!sc.looped).then(|| sc.duration() / s.speed));
            io(play_with(sc.into_effect(), &s, stop))
        }
        ["model", path] => {
            let src = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let mesh = Mesh::parse_obj(&src).map_err(|e| format!("{path}: {e}"))?;
            io(play_with(fx::models::spin(mesh, (255, 214, 0)), &settings(30.0), secs))
        }
        ["play", name] => {
            let e = find(name).ok_or(format!("unknown effect '{name}', see `termanim list`"))?;
            io(play_with((e.make)(&text), &settings(30.0), secs))
        }
        ["frames", path] => {
            let src = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let s = settings(8.0);
            io(play_with(fx::frames(&src, s.fps as f64), &s, secs))
        }
        ["help" | "-h" | "--help"] => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(format!("unknown command\n\n{HELP}")),
    }
}
