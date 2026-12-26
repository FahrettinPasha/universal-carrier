# Universal Carrier

An offline film renderer written in **Rust, Vulkan and x86-64 assembly**, built on one idea: a film set only has to look right from where the camera stands.

A game engine never knows where the player will look next. A film does: the whole camera path and the sun position are fixed before the first frame. Universal Carrier uses that knowledge to skip work nobody will ever see.

![Frame from the 120-soldier test shot](docs/crowd.jpg)

*A frame from the 120-soldier test shot; part of the column is out of view.*

## Numbers
Measured on an RTX 4060 Laptop (8 GB), 1080p, 24 fps, at least 12 sub-frames per frame.

| | Previous three.js renderer | Universal Carrier |
|---|---|---|
| 78-shot film | 59 min | **14 min 52 s** |
| Average similarity to the old picture (SSIM) | | 0.97 |
| 6-second shot with 120 soldiers | not attempted | 31 s |

Assembly (AVX2 + FMA) is kept only where it beats plain Rust: terrain height about 3x, noise 2x, sky decoding 3.3x.

## How it gets fast
- **Baked shadows:** the sun does not move during a shot, so everything that stands still is shadowed once.
- **Paint once, reuse:** surface light is computed 3 times per frame, and the other sub-frames read it back.
- **Only the visible set:** objects, clusters and triangles that neither camera nor shadow can see are dropped on the GPU.
- **Per-second pieces:** the film is stored in one-second parts. Change one soldier and only the affected seconds are drawn again.
- **Self-checking tricks:** each shortcut can be compared with the honest render, and is switched off for a shot if the difference would show.

Nearby people, weapons, vehicles and hands are always drawn for real.

## Status
This is a working personal tool, not a ready-made package.
- **It does not run on its own yet.** Shots are written for an earlier three.js renderer whose scene code and assets are not in this repository. The engine compiles without them but has nothing to draw.
- Tested on Linux with one NVIDIA card. Needs Vulkan, `glslc`, `ffmpeg` with NVENC and a headless Chromium.
- Known issue: a very rare GPU fault (seen once, not reproduced in 572 attempts). A failed shot is retried automatically.

## Build
```sh
cargo build --release
cargo test --release
```
Commands and options are documented in Turkish in [KULLANIM.md](KULLANIM.md). The internal crate name is `motor_rs`.

## Kısaca Türkçe
Rust, Vulkan ve assembly ile yazılmış film motoru. Kameranın yolu baştan belli olduğu için yalnız görünen şeyi hesaplar: 78 planlık film 59 dakika yerine 14 dakika 52 saniyede çekilir.

## License
[MIT](LICENSE). Third-party notices are in [THIRD_PARTY.md](THIRD_PARTY.md).
