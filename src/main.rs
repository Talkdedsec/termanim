use std::{env, fs, process};
use termanim::{Kind, effects, find, fx, gallery, play};

const HELP: &str = "termanim - ASCII animations for the terminal

usage:
  termanim                      browse every effect (<- -> switch, +/- fps, q quit)
  termanim loaders|text|scenes  browse one group
  termanim list                 list effect names
  termanim play <name>          play one effect, any key quits
  termanim frames <file>        play ASCII art frames separated by '---' lines

options:
  --text <s>   text or label shown by the effect
  --fps <n>    frames per second (default 30, frames: 8)
  --secs <n>   stop after n seconds (play / frames)";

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

fn run() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let text = take(&mut args, "--text")?.unwrap_or_default();
    let fps = num(&mut args, "--fps")?;
    let secs = num(&mut args, "--secs")?;
    let rate = |default: f64| fps.unwrap_or(default).clamp(1.0, 120.0) as u32;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let group = |k: Kind| effects().into_iter().filter(|e| e.kind == k).collect::<Vec<_>>();
    let io = |r: std::io::Result<()>| r.map_err(|e| e.to_string());
    match args.as_slice() {
        [] => io(gallery(&effects(), &text, rate(30.0))),
        ["loaders"] => io(gallery(&group(Kind::Loader), &text, rate(30.0))),
        ["text"] => io(gallery(&group(Kind::Text), &text, rate(30.0))),
        ["scenes"] => io(gallery(&group(Kind::Scene), &text, rate(30.0))),
        ["list"] => {
            for (k, title) in [(Kind::Loader, "loaders"), (Kind::Text, "text"), (Kind::Scene, "scenes")] {
                let names: Vec<_> = group(k).iter().map(|e| e.name).collect();
                println!("{title} ({}):\n  {}\n", names.len(), names.join("  "));
            }
            Ok(())
        }
        ["play", name] => {
            let e = find(name).ok_or(format!("unknown effect '{name}', see `termanim list`"))?;
            io(play((e.make)(&text), rate(30.0), secs))
        }
        ["frames", path] => {
            let src = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let r = rate(8.0);
            io(play(fx::frames(&src, r as f64), r, secs))
        }
        ["help" | "-h" | "--help"] => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(format!("unknown command\n\n{HELP}")),
    }
}
