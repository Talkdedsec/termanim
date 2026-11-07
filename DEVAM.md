# DEVAM

Terminal (cmd / Windows Terminal) için ASCII animasyon kütüphanesi + CLI. Rust, tek bağımlılık crossterm.

## Yapı
- `src/lib.rs` — Canvas, ANSI render, renk/rng yardımcıları, efekt kaydı (`effects()`, `find()`)
- `src/font.rs` — 3x5 büyük blok font (A-Z, 0-9, `: . ! ? - + / %`, TR harfleri katlanır)
- `src/term.rs` — tam ekran oynatıcı (`play`) ve galeri (`gallery`)
- `src/fx/` — loaders (23), text (16), scenes (22), `frames()` kare oynatıcı
- `tests/smoke.rs` — tüm efektleri 1x1..203x61 boyutlarda çalıştırır

## Durum (2026-11-07)
- 61 efekt hazır, kullanıcı galeriden beğendiklerini seçecek.
- Sıradaki: seçilen efektleri parlatmak, istenmeyenleri silmek; yayın yoksa README/LICENSE yok.
