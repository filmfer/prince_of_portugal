# Prince of Portugal

A cinematic platformer starring **Afonso Henriques**, first king of Portugal, in the
spirit of 1980s computer games. It is rendered at 512×384 with shaded, outlined sprites,
textured stone, plaster and wood, light from torches and lanterns, sky and sea, and
smoothed pixel text. It still opens with a ZX Spectrum tape-loading intro and uses
beeper sound. All graphics, sound and levels are original and generated in code.

## Missions

After the title, choose a **player** or create a new one by typing a name (up to 8 players).
Each player has their own progress: completed missions are marked on the world map with their
**best time**, and finishing a mission faster shows **NEW RECORD!**. On the player screen:
**N** creates a new player, **R** resets all levels of the selected player, and **D** deletes a
player. Reset and delete ask for confirmation. Pick a mission on the world map, where the
caravel sails between them; finishing a mission unlocks the next one. Progress is saved in
`~/.prince_of_portugal.sav`, and an old save from an earlier version becomes a player
called "PLAYER".

| # | Mission | Setting | Goals |
|---|---|---|---|
| 1 | **Guimarães 1128**: the first castle | dungeon, halls, ramparts, keep (12 rooms) | sword, key, banner, defeat Count Trava, castle gate |
| 2 | **Lisboa 1147**: the great siege | city walls, Alfama, cisterns, Moorish palace | key of the alcáçova, defeat the Alcaide, banner, tower gate |
| 3 | **Tomar 1190**: the Knights Templar | the Templar castle and convent under Almohad siege; Master Gualdim Pais fights beside you | help the Templars hold the gate, key of the Charola, Templar relic, defeat the Almohad commander |
| 4 | **Aljubarrota 1385**: the royal battle | battlefield with stakes and wolf pits, Castilian tents, the village; the **Forno da Padeira** bakery, where Brites de Almeida fights with her bread shovel | standard of Castile, defeat the Castilian champion, help the Padeira, chapel of São Jorge |
| 5 | **Ceuta 1415**: the African fortress | a vertical climb from the beach to the Almina tower | key, governor's seal, defeat the governor, banner |
| 6 | **A Caravela**: mutiny on board | inside the ship's hold and on deck; the view rocks with the waves | astrolabe, nautical chart, defeat the boatswain, helm |
| 7 | **Cabo das Tormentas 1488** | a caravel in a tempest: rain, lightning, wind gusts on deck, a flooding hold, phantom sailors, and the **giant Adamastor** | compass, stone padrão, face Adamastor, round the Cape |
| 8 | **Lisboa e Sintra 1147**: the final mission | the Tagus shore, a siege tower with a crusader ally, the walls of Lisboa, then the misty Serra de Sintra, its Moorish walls and cistern (10 rooms) | help the crusaders, key of the gate, defeat the Wali of Sintra, banner over the Castelo dos Mouros; closing credits |

Each mission has 8 rooms unless noted. Allies (the Templars, the Padeira) fight the enemies in their room.

The game ends with the conquest of **Lisboa and the Castelo dos Mouros (Sintra, 1147)**, followed by closing credits.

Hazards: spikes, collapsing floors, falls, pressure plates, iron and locked gates.
Enemies (guards, captains and a boss in each mission) parry and counter-attack.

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
| `src/game.rs` | physics, climbing, traps, combat, enemy AI, mission tasks; tests (including a check that every mission can be completed) |
| `src/level.rs` | tiles, rooms, items, enemies and task definitions |
| `src/missions.rs` | the four missions, rooms drawn as ASCII |
| `src/paint.rs` | pre-renders each room at 2× (stone, plaster and azulejos, planks, sky, sea, sails, shadows) |
| `src/render.rs` | live drawing: torches and glow, gates, items, actors, sparks, status bar |
| `src/sprites.rs` | pose-based shaded character sprites for 4 factions, items, caravel |
| `src/splash.rs` | title picture of Guimarães, world map, mission list |
| `src/pix.rs` | colours, pixel buffer, 5×7 font smoothed with EPX (with Portuguese accents) |
| `src/sound.rs` | beeper sound effects and title tune, synthesised as WAV; trailer soundtrack mixer |
| `src/profile.rs` | player profiles: names, completed missions, best times, save file |
| `src/video.rs` | 4K presentation video renderer (scripted scenes, subtitles, ffmpeg) |

Rooms are drawn as ASCII in `missions.rs` (legend: `_` floor, `#` wall, `^` spikes, `~` loose floor,
`|` gate, `L` locked gate, `p` plate, `D` exit door, `t` torch or lantern, `w` window,
`P` pillar, mast, lance or stone cross, `b` barrels, `o` bread oven), so new missions are easy to add.

Developer aid: `PRINCE_AUTOSHOT=<dir> cargo run --release` saves screenshots of every
screen and exits.

## Presentation video (4K)

```sh
PRINCE_VIDEO=dist/Prince_of_Portugal_Trailer_4K.mp4 cargo run --release
```

This renders an 82-second 3840×2160 trailer at 30 fps with the game engine itself:
- a FilMFer – Game Division card;
- the Spectrum tape-loading screen and the title;
- two scripted shots from each of the 8 missions;
- the world map, with the caravel sailing home to Lisboa;
- an end card.

History subtitles are burned in, and also included as a separate subtitle track and an `.srt`
file. The soundtrack is built from the game's own beeper music and effects. It needs `ffmpeg`
and uses the macOS Georgia font for titles and subtitles.
`PRINCE_VIDEO_TEST=<dir>` saves a few sample frames as PNG instead.
