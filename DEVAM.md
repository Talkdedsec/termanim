# DEVAM

Terminal (cmd / Windows Terminal) için ASCII animasyon kütüphanesi + CLI. Rust, tek bağımlılık crossterm.

## Yapı
- `src/lib.rs` — Canvas, ANSI render, renk/rng yardımcıları, efekt kaydı (`effects()`, `find()`)
- `src/font.rs` — 3x5 büyük blok font (A-Z, 0-9, `: . ! ? - + / %`, TR harfleri katlanır)
- `src/term.rs` — tam ekran oynatıcı (`play`) ve galeri (`gallery`)
- `src/fx/` — loaders (23), text (16), scenes (22), `frames()` kare oynatıcı
- `tests/smoke.rs` — tüm efektleri 1x1..203x61 boyutlarda çalıştırır

## Durum (2026-11-07)
- 61 efekt, v1.0.0 yayına hazır (README EN+TR, MIT, SECURITY, docs/ Pages sitesi).
- README görselleri: `cargo run --release --example record -- docs/demo.svg 72 20 10 2.5 donut matrix ...`
- OG görseli: `Desktop\Medya\og-images\termanim.png` (`node generate-og.mjs termanim`, panel `termanim-panel.svg`).
- Sıradaki: kütüphaneyi genişletmek (kullanıcı yeni özellikler ekleyecek).
