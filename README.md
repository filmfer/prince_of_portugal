# Prince of Portugal

A ZX Spectrum–style cinematic platformer starring **Afonso Henriques**, first king of Portugal.
It runs at a native 256×192 resolution with the 15-colour Spectrum palette, a Spectrum-style
loading screen and border, and 1-bit beeper sound. All graphics, sound and levels are
original and are generated in code. There are no asset files.

## Mission 1: Castelo de Guimarães, 1128

Afonso has been thrown into the dungeon of the castle of Guimarães by Count Fernão Peres
de Trava. There are 12 rooms: dungeon, halls, ramparts and the keep.

1. Recover your sword (Sala da Espada).
2. Find the key of the keep (Armaria).
3. Take the banner of Portugal (Muralha Oeste).
4. Defeat Count Fernão Peres de Trava (Torre de Menagem).
5. Leave by the castle gate (Porta do Castelo).

Hazards: spikes, collapsing floors, falls, iron gates opened by pressure plates, and a
locked gate. Enemies: Trava's guards, a captain and the Count himself.

After the mission, a world map shows the caravel and the missions planned next:
Lisboa, aboard the caravel, Ceuta, Cape of Storms, Calicut and Terra de Vera Cruz.

## Controls

| Key | Action |
|---|---|
| ← → / A D | run |
| Shift + arrow | careful step (safe on spikes) |
| ↑ / W | jump, climb a ledge, open the gate |
| ↑ while running | running jump |
| ↓ / S | crouch |
| Space / Z | sword strike |
| X / Ctrl | parry |
| Tab | mission tasks |
| P / Esc | pause |
| M / F11 | mute / fullscreen |

## Build

You need Rust (stable): https://rustup.rs

```sh
cargo run --release      # play
cargo test --release     # gameplay tests (climbing, traps, combat, victory)
```

| Platform | Target | Notes |
|---|---|---|
| macOS Apple Silicon | `aarch64-apple-darwin` | `cargo build --release` on the Mac |
| Windows x86-64 | `x86_64-pc-windows-msvc` | needs Visual Studio Build Tools (C++) |
| Windows ARM64 | `aarch64-pc-windows-msvc` | `rustup target add aarch64-pc-windows-msvc`, then `cargo build --release --target aarch64-pc-windows-msvc` (needs the MSVC ARM64 build tools) |

The GitHub Actions workflow in `.github/workflows/build.yml` builds and uploads all three
executables on every push.

## Code layout

| File | Contents |
|---|---|
| `src/main.rs` | window, Spectrum border and scaling, screens (loading, title, briefing, game, map) |
| `src/game.rs` | physics, climbing, traps, combat, enemy AI, tasks; tests |
| `src/level.rs` | tile types and the room maps (16×3 cells per room) |
| `src/render.rs` | room, item, actor and status-bar drawing |
| `src/sprites.rs` | pose-based procedural character sprites, items, caravel |
| `src/splash.rs` | title picture of Guimarães, world map, mission list |
| `src/pix.rs` | Spectrum palette, pixel buffer, 5×7 font (with Portuguese accents) |
| `src/sound.rs` | beeper sound effects and title tune, synthesised as WAV |

Rooms are drawn as ASCII in `level.rs` (`_` floor, `#` wall, `^` spikes, `~` loose floor,
`|` gate, `L` locked gate, `p` plate, `D` exit door, `t` torch, `P` pillar), so new
missions are easy to add.

Developer aid: `PRINCE_AUTOSHOT=<dir> cargo run --release` saves screenshots of every
screen and exits.
