# DEVAM

Terminal (cmd / Windows Terminal) için ASCII animasyon kütüphanesi + CLI. Rust, tek bağımlılık crossterm.

## Yapı
- `src/lib.rs` — Canvas (fg + bg renk), ANSI render, renk/rng yardımcıları, efekt kaydı (`effects()`, `find()`)
- `src/term.rs` — oynatıcı ve galeri: arama (`/`), ayar paneli (`o`), favoriler (`%APPDATA%\termanim\favorites.txt`)
- `src/theme.rs` — her efekte uygulanan renk temaları
- `src/inline.rs` — satır içi Spinner / Progress (ekranı kaplamaz)
- `src/physics.rs` — parçacık dünyası; `src/fx/sim.rs` — 8 fizik sahnesi
- `src/mesh.rs` — OBJ yükleyici + z-buffer 3D çizici; `src/fx/models.rs` — 5 hazır model
- `src/media.rs` (feature media) — resim/GIF → ascii/blocks/braille/edges
- `src/audio.rs` (feature audio) — cpal ile WASAPI loopback / mikrofon, FFT, 3 görselleştirici
- `src/script.rs` — `.tm` zaman çizelgesi (play/fade/wipe/dissolve/slide/loop, `+` katman)
- `src/export.rs` (feature export) — GIF (fontdue ile raster), SVG, txt
- `src/fx/` — loaders 23, text 16, scenes 22 + `frames()`
- `tests/smoke.rs` — ses hariç tüm efektler 1x1..203x61 boyutlarda

## Durum (2026-11-07)
- v2.0.0 hazır: 77 efekt + yukarıdaki 8 özellik. v1.0.0 GitHub'da yayında (master dalı).
- README görselleri: `termanim export docs/demo.tm docs/demo.gif --cols 72 --rows 20 --fps 10 --secs 21`, `termanim export rainbow docs/hero.gif --cols 76 --rows 9 --fps 10 --secs 4`
- OG görseli: `Desktop\Medya\og-images\termanim.png` (`node generate-og.mjs termanim`).
- Kullanıcı exe'yi açık tutarken `target\release` kilitli olur: `--target-dir target/work` ile derle.
