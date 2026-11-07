<p align="center"><img src="docs/hero.svg" alt="termanim" width="680"></p>

<p align="center">
  <b>Terminal için 61 ASCII animasyon: yükleme göstergeleri, metin efektleri ve sahneler.</b><br>
  Rust ile yazılmış küçük bir kütüphane ve CLI galerisi. cmd, PowerShell ve Windows Terminal'de, ayrıca Linux ve macOS'ta çalışır.
</p>

<p align="center">
  <a href="https://github.com/Talkdedsec/termanim/releases/latest">İndir</a> ·
  <a href="README.md">English</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="SECURITY.md">Güvenlik</a> ·
  <a href="https://talkdedsec.com">talkdedsec.com</a>
</p>

<p align="center"><img src="docs/demo.svg" alt="donut, matrix, cube, fireworks, starfield ve aquarium efektleri" width="680"></p>

## Kurulum

**Windows:** [Releases](https://github.com/Talkdedsec/termanim/releases/latest) sayfasından `termanim.exe` dosyasını indirip çalıştır.

**Kaynaktan** (her işletim sistemi, [Rust](https://rustup.rs) gerekir):

```sh
cargo install --git https://github.com/Talkdedsec/termanim
```

## Kullanım

```sh
termanim                           # tüm efektleri gez: <- -> değiştir, +/- fps, q çık
termanim loaders                   # bir grubu gez: loaders | text | scenes
termanim list                      # efekt adlarını listele
termanim play fire                 # tek efekt oynat, herhangi bir tuş kapatır
termanim play wave --text MERHABA  # metin efektleri ve yükleyiciler --text kullanır
termanim frames art.txt --fps 6    # kendi ASCII karelerini oynat ('---' satırıyla ayrılmış)
```

Seçenekler: `--text <s>`, `--fps <n>` (varsayılan 30), `--secs <n>` (n saniye sonra dur).

## Efektler

| Grup | Efektler |
|---|---|
| Yükleme (23) | spin-line, spin-dots, spin-braille, spin-arc, spin-arrow, spin-quadrant, spin-grow, spin-ball, spin-pipe, spin-clock, spin-star, spin-box, spin-flip, spin-trigram, progress, progress-smooth, progress-multi, progress-rainbow, scanner, equalizer, snake-box, jump-dots, percent |
| Metin (16) | typewriter, matrix, glitch, decrypt, wave, rainbow, marquee, fade-in, bounce, shimmer, boot-log, hexdump, neon, flap, explode, stopwatch |
| Sahne (22) | fire, starfield, hyperspace, snow, rain, plasma, fireworks, tunnel, donut, cube, life, ocean, metaballs, mandelbrot, spiral, dna, radar, bouncer, aquarium, ecg, maze, swarm |

## Kütüphane olarak

```toml
[dependencies]
termanim = { git = "https://github.com/Talkdedsec/termanim" }
```

```rust
// Hazır bir efekti 3 saniye oynat.
let fire = termanim::find("fire").unwrap();
termanim::play((fire.make)(""), 30, Some(3.0))?;

// Ya da kendi efektini yaz: her karede canvas'a çiz.
let mine = termanim::effect(|c, t, _dt| {
    let x = (c.w as f64 / 2.0 + t.sin() * 10.0) as i32;
    c.text(x, c.cy(), "merhaba", termanim::hsv(t * 0.2, 0.8, 1.0));
});
termanim::play(mine, 30, None)?;
```

`Canvas` üzerinde `set`, `text`, `center` ve `line` var; `big_text` 5 satırlık blok fontla yazar. Renkler 24-bit RGB.

## Notlar

- Consolas fontlu klasik cmd penceresinde birkaç sembol (braille, ◴, ✶) kutu olarak görünebilir. Windows Terminal hepsini gösterir.
- Yukarıdaki animasyonlar `cargo run --release --example record` ile üretilir.

---

<p align="center">MIT © Talkdedsec · <a href="https://talkdedsec.com">talkdedsec.com</a></p>
