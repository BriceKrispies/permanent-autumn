# Permanent Autumn

A first-person action roguelike in an autumn that never ends, painted and inked like a storybook.
Written in Rust with its own engine on wgpu; every model is made by Python scripts in Blender.

**Play it in a browser:** https://bricekrispies.github.io/permanent-autumn/ (needs WebGPU and a graphics card)

![Cider Hill, the first region](web/view.jpg)

Five regions, each laid out anew for every run. In each: finish three objectives, ring for the boss, defeat it,
move on. Four characters, more than a hundred items whose effects combine, five difficulties.
The game is in development; some of it is rough.

## Build and play

Rust is pinned in `rust-toolchain.toml`. On Linux, cpal and gilrs need the ALSA and udev development packages.

    cargo run --release -p pa_game

Saves are kept in `%APPDATA%\PermanentAutumn` on Windows and `~/.local/share/PermanentAutumn` on Linux.

| | |
|---|---|
| Browser version | `python tools/build_web.py`, then serve `target/web` |
| Check a served site in Chrome | `node tools/web_check.mjs http://127.0.0.1:8000/ shots wait:2 shot:page` |
| Let the automatic player play whole runs | `cargo run --release -p pa_bot --bin autoplay` |
| Rebuild models (Blender 4.5) | `python tools/build_assets.py <module>` |
| Tests | `cargo test --release` |

How it is put together: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Rules and numbers of the game:
[docs/GAME_SPEC.md](docs/GAME_SPEC.md). The look: [docs/ART_SPEC.md](docs/ART_SPEC.md).

## Music

The game ships without music and plays Ogg files you supply: see [assets/music/README.txt](assets/music/README.txt).

## Licence

Code and original artwork: [MIT](LICENSE). The typeface is under the SIL Open Font License; the sounds are layered
from CC0 recordings and the hands from a CC0 mesh. Every source is listed in
[assets/provenance.json](assets/provenance.json), the libraries in
[assets/licenses/libraries.txt](assets/licenses/libraries.txt).
