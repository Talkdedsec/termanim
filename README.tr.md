<p align="center"><img src="docs/hero.gif" alt="termanim" width="680"></p>

<p align="center">
  <b>Terminal için 77 ASCII animasyon ve bir araç seti.</b><br>
  Yükleme göstergeleri, metin efektleri, sahneler, parçacık fiziği, 3D modeller, canlı ses görselleştiriciler, resim/GIF → ASCII,<br>
  zaman çizelgesi script'leri ve GIF/SVG dışa aktarma. Rust kütüphanesi + CLI galerisi. cmd, PowerShell, Windows Terminal, Linux ve macOS'ta çalışır.
</p>

<p align="center">
  <a href="https://github.com/Talkdedsec/termanim/releases/latest">İndir</a> ·
  <a href="README.md">English</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="SECURITY.md">Güvenlik</a> ·
  <a href="https://talkdedsec.com">talkdedsec.com</a>
</p>

<p align="center"><img src="docs/demo.gif" alt="donut, galaksi, matrix, 3D düğüm, havai fişek, kumaş ve akvaryum" width="680"></p>

## Kurulum

**Windows:** [Releases](https://github.com/Talkdedsec/termanim/releases/latest) sayfasından `termanim.exe` dosyasını indirip çalıştır.

**Kaynaktan** (her işletim sistemi, [Rust](https://rustup.rs) gerekir):

```sh
cargo install --git https://github.com/Talkdedsec/termanim
```

## Galeri

`termanim` yazınca her şeyi gezersin. Galeride canlı kontrol paneli var:

| Tuş | İş |
|---|---|
| `←` `→` | önceki / sonraki efekt |
| `/` | ada ya da gruba göre ara, `Enter` ile oynat |
| `o` | ayar paneli: metin, tema, hız, fps, sadece favoriler |
| `f` / `v` | favori işaretle / sadece favorileri göster (kalıcı) |
| `space` · `r` | duraklat · baştan başlat |
| `t` · `[` `]` · `+` `-` | sonraki tema · hız · fps |
| `q` | çık |

Temalar her efekti yeniden renklendirir: `original matrix amber neon gold ice fire mono`.

## Komutlar

```sh
termanim                           # galeri
termanim physics                   # tek grup: loaders text scenes physics models audio
termanim list                      # tüm adlar
termanim play fire --theme amber   # tek efekt (--text, --speed, --fps, --secs)
termanim audio                     # görselleştiriciler: bilgisayarın çaldığı ses (--text mic ile mikrofon)
termanim image kedi.gif            # resim ya da GIF'i ASCII olarak göster (--mode blocks|braille|ascii|edges)
termanim model teapot.obj          # herhangi bir OBJ modeli ışıklı döndür
termanim script examples/intro.tm  # geçişli ve katmanlı zaman çizelgesi
termanim export galaxy out.gif     # .gif, .svg ya da .txt olarak kaydet (--cols --rows --fps --secs)
termanim frames art.txt            # kendi karelerini oynat ('---' satırıyla ayrılmış)
```

## Efektler

| Grup | Efektler |
|---|---|
| Yükleme (23) | spin-line, spin-dots, spin-braille, spin-arc, spin-arrow, spin-quadrant, spin-grow, spin-ball, spin-pipe, spin-clock, spin-star, spin-box, spin-flip, spin-trigram, progress, progress-smooth, progress-multi, progress-rainbow, scanner, equalizer, snake-box, jump-dots, percent |
| Metin (16) | typewriter, matrix, glitch, decrypt, wave, rainbow, marquee, fade-in, bounce, shimmer, boot-log, hexdump, neon, flap, explode, stopwatch |
| Sahne (22) | fire, starfield, hyperspace, snow, rain, plasma, fireworks, tunnel, donut, cube, life, ocean, metaballs, mandelbrot, spiral, dna, radar, bouncer, aquarium, ecg, maze, swarm |
| Fizik (8) | fountain, vortex, galaxy, balls, sand, smoke, magnets, cloth |
| 3D model (5) | model-cube, model-sphere, model-torus, model-knot, model-gem |
| Ses (3) | audio-bars, audio-wave, audio-ring |

## Zaman çizelgesi script'leri

```text
fps 30
text TERMANIM
play 3 matrix
dissolve 0.8                      # sonraki satıra geçiş: fade | wipe | dissolve | slide
play 4 starfield + neon text=ONLINE   # '+' katmanları üst üste çizer
wipe 0.6
play 4 model-knot
loop
```

## Kütüphane olarak

```toml
[dependencies]
termanim = { git = "https://github.com/Talkdedsec/termanim" }
# İsteğe bağlı parçalar kapatılabilir: default-features = false, features = ["media", "audio", "export"]
```

Kendi CLI'ın için satır içi bileşenler; ekranı kaplamadan yerinde çizilir:

```rust
use termanim::inline::{Progress, Spinner};

let sp = Spinner::start("Bağımlılıklar çözülüyor");
sp.set("Derleniyor");
sp.finish("Derleme bitti");

let p = Progress::new();
let bar = p.add("assets.pak", 300); // klonlayıp iş parçacıklarına verebilirsin
bar.inc(1);
p.finish();
```

Tam ekran efektler, hazır ya da kendi yazdığın:

```rust
let fire = termanim::find("fire").unwrap();
termanim::play((fire.make)(""), 30, Some(3.0))?;

let mine = termanim::effect(|c, t, _dt| {
    let x = (c.w as f64 / 2.0 + t.sin() * 10.0) as i32;
    c.text(x, c.cy(), "merhaba", termanim::hsv(t * 0.2, 0.8, 1.0));
});
termanim::play(mine, 30, None)?;
```

Modüller: `physics` (yerçekimi, çekim noktaları ve çarpışmalı parçacık dünyası), `mesh` (OBJ yükleyici ve 3D çizici), `media` (resim → ASCII), `audio` (ses yakalama ve FFT), `script` (zaman çizelgesi), `export` (GIF/SVG/metin), `Theme`.

## Notlar

- Consolas fontlu klasik cmd penceresinde braille ve birkaç sembol kutu olarak görünebilir. Windows Terminal hepsini gösterir.
- Ses, Windows'ta bilgisayarın çaldığını WASAPI loopback ile dinler; diğer sistemlerde mikrofona geçer.
- Yukarıdaki animasyonlar `termanim export docs/demo.tm docs/demo.gif` ile üretildi.

---

<p align="center">MIT © Talkdedsec · <a href="https://talkdedsec.com">talkdedsec.com</a></p>
