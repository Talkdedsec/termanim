<p align="center"><img src="docs/hero.gif" alt="termanim" width="680"></p>

<p align="center">
  <b>77 ASCII animations and a toolkit for the terminal.</b><br>
  Loaders, text effects, scenes, particle physics, 3D models, live audio visualizers, image/GIF to ASCII,<br>
  timeline scripts and GIF/SVG export. A Rust library with a CLI gallery. Works in cmd, PowerShell, Windows Terminal, Linux and macOS.
</p>

<p align="center">
  <a href="https://github.com/Talkdedsec/termanim/releases/latest">Download</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://talkdedsec.com">talkdedsec.com</a>
</p>

<p align="center"><img src="docs/demo.gif" alt="donut, galaxy, matrix, 3D knot, fireworks, cloth and aquarium" width="680"></p>

## Install

**Windows:** download `termanim.exe` from [Releases](https://github.com/Talkdedsec/termanim/releases/latest) and run it.

**From source** (any OS, needs [Rust](https://rustup.rs)):

```sh
cargo install --git https://github.com/Talkdedsec/termanim
```

## Gallery

Run `termanim` to browse everything. The gallery has a live control panel:

| Key | Action |
|---|---|
| `←` `→` | previous / next effect |
| `/` | search by name or group, `Enter` to play |
| `o` | options panel: text, theme, speed, fps, favourites only |
| `f` / `v` | mark favourite / show only favourites (saved between runs) |
| `space` · `r` | pause · restart |
| `t` · `[` `]` · `+` `-` | next theme · speed · fps |
| `q` | quit |

Themes recolour any effect: `original matrix amber neon gold ice fire mono`.

## Commands

```sh
termanim                           # gallery
termanim physics                   # one group: loaders text scenes physics models audio
termanim list                      # all names
termanim play fire --theme amber   # one effect (--text, --speed, --fps, --secs)
termanim audio                     # visualizers: what the PC plays (--text mic for the microphone)
termanim image cat.gif             # image or GIF as ASCII (--mode blocks|braille|ascii|edges)
termanim model teapot.obj          # spin any OBJ model, lit and shaded
termanim script examples/intro.tm  # timeline with transitions and layers
termanim export galaxy out.gif     # record to .gif, .svg or .txt (--cols --rows --fps --secs)
termanim frames art.txt            # play your own frames, separated by '---' lines
```

## Effects

| Group | Effects |
|---|---|
| Loaders (23) | spin-line, spin-dots, spin-braille, spin-arc, spin-arrow, spin-quadrant, spin-grow, spin-ball, spin-pipe, spin-clock, spin-star, spin-box, spin-flip, spin-trigram, progress, progress-smooth, progress-multi, progress-rainbow, scanner, equalizer, snake-box, jump-dots, percent |
| Text (16) | typewriter, matrix, glitch, decrypt, wave, rainbow, marquee, fade-in, bounce, shimmer, boot-log, hexdump, neon, flap, explode, stopwatch |
| Scenes (22) | fire, starfield, hyperspace, snow, rain, plasma, fireworks, tunnel, donut, cube, life, ocean, metaballs, mandelbrot, spiral, dna, radar, bouncer, aquarium, ecg, maze, swarm |
| Physics (8) | fountain, vortex, galaxy, balls, sand, smoke, magnets, cloth |
| 3D models (5) | model-cube, model-sphere, model-torus, model-knot, model-gem |
| Audio (3) | audio-bars, audio-wave, audio-ring |

## Timeline scripts

```text
fps 30
text TERMANIM
play 3 matrix
dissolve 0.8                      # fade | wipe | dissolve | slide into the next line
play 4 starfield + neon text=ONLINE   # '+' draws layers on top of each other
wipe 0.6
play 4 model-knot
loop
```

## As a library

```toml
[dependencies]
termanim = { git = "https://github.com/Talkdedsec/termanim" }
# Optional parts can be switched off: default-features = false, features = ["media", "audio", "export"]
```

Inline widgets for your own CLI, drawn in place without taking over the screen:

```rust
use termanim::inline::{Progress, Spinner};

let sp = Spinner::start("Resolving dependencies");
sp.set("Compiling");
sp.finish("Build finished");

let p = Progress::new();
let bar = p.add("assets.pak", 300); // clone and move into worker threads
bar.inc(1);
p.finish();
```

Full-screen effects, your own or built in:

```rust
let fire = termanim::find("fire").unwrap();
termanim::play((fire.make)(""), 30, Some(3.0))?;

let mine = termanim::effect(|c, t, _dt| {
    let x = (c.w as f64 / 2.0 + t.sin() * 10.0) as i32;
    c.text(x, c.cy(), "hello", termanim::hsv(t * 0.2, 0.8, 1.0));
});
termanim::play(mine, 30, None)?;
```

Modules: `physics` (particle world with gravity, attractors and collisions), `mesh` (OBJ loader and 3D rasterizer), `media` (image to ASCII), `audio` (capture and FFT), `script` (timelines), `export` (GIF/SVG/text), `Theme`.

## Notes

- Classic cmd windows with the Consolas font may show braille and a few symbols as boxes. Windows Terminal shows them all.
- Audio uses WASAPI loopback on Windows to hear what the PC plays; elsewhere it falls back to the microphone.
- The animations above are made with `termanim export docs/demo.tm docs/demo.gif`.

---

<p align="center">MIT © Talkdedsec · <a href="https://talkdedsec.com">talkdedsec.com</a></p>
