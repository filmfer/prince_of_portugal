#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! PRINCE OF PORTUGAL - a ZX Spectrum style cinematic platformer.
//! Mission 1: Afonso Henriques in the castle of Guimarães, 1128.
mod game;
mod level;
mod pix;
mod render;
mod sound;
mod splash;
mod sprites;

use game::{Game, Input, Outcome};
use macroquad::prelude::*;
use pix::{c, rect, txt, txt_c, wrap, zx, VH, VW};
use sound::{Audio, Sfx};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Loading,
    Title,
    Controls,
    Briefing,
    Playing,
    Tasks,
    Paused,
    GameOver,
    Victory,
    WorldMap,
}

const BRIEFING: &str = "GUIMARÃES, JUNE 1128.\n\n\
COUNT FERNÃO PERES DE TRAVA RULES THE COUNTY OF PORTUCALE AND HIS MEN HOLD THE CASTLE OF GUIMARÃES. \
THEY HAVE THROWN YOU, YOUNG AFONSO HENRIQUES, INTO THE DUNGEON.\n\n\
RECOVER YOUR SWORD, FIND THE KEY OF THE KEEP, TAKE THE BANNER OF PORTUGAL AND DEFEAT TRAVA. \
THEN THE CASTLE GATE WILL OPEN... AND A KINGDOM WILL BE BORN.";

const CONTROLS: [(&str, &str); 10] = [
    ("LEFT/RIGHT, A/D", "RUN"),
    ("SHIFT + ARROW", "CAREFUL STEP (SAFE ON SPIKES)"),
    ("UP, W", "JUMP / CLIMB / OPEN DOOR"),
    ("UP WHILE RUNNING", "RUNNING JUMP"),
    ("DOWN, S", "CROUCH"),
    ("SPACE, Z", "SWORD STRIKE"),
    ("X, CTRL", "PARRY"),
    ("TAB", "MISSION TASKS"),
    ("P, ESC", "PAUSE"),
    ("M / F11", "MUTE / FULLSCREEN"),
];

fn conf() -> Conf {
    Conf {
        window_title: "Prince of Portugal - Afonso Henriques".to_owned(),
        window_width: 1024,
        window_height: 768,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

fn read_input() -> Input {
    let k = |codes: &[KeyCode]| codes.iter().any(|c| is_key_down(*c));
    let p = |codes: &[KeyCode]| codes.iter().any(|c| is_key_pressed(*c));
    Input {
        left: k(&[KeyCode::Left, KeyCode::A]),
        right: k(&[KeyCode::Right, KeyCode::D]),
        up: k(&[KeyCode::Up, KeyCode::W]),
        up_pressed: p(&[KeyCode::Up, KeyCode::W]),
        down: k(&[KeyCode::Down, KeyCode::S]),
        careful: k(&[KeyCode::LeftShift, KeyCode::RightShift]),
        attack: p(&[KeyCode::Space, KeyCode::Z]),
        block: k(&[KeyCode::X, KeyCode::LeftControl, KeyCode::RightControl]),
    }
}

fn confirm() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space)
}

/// Line order in which a real Spectrum fills its screen bitmap.
fn spectrum_line(i: i32) -> i32 {
    let third = i / 64;
    let rem = i % 64;
    third * 64 + (rem % 8) * 8 + rem / 8
}

struct Splash {
    color: Texture2D,
    mono: Texture2D,
    map: Texture2D,
}

const LOAD_HEADER: f32 = 1.6;
const LOAD_BITMAP: f32 = 4.2;
const LOAD_ATTR: f32 = 1.2;

fn draw_loading(s: &Splash, t: f32) {
    rect(0.0, 0.0, VW, VH, c::WHITE);
    if t < LOAD_HEADER {
        if t > 0.9 {
            txt("PROGRAM: PRINCE", 0.0, 0.0, 1.0, c::BLACK);
        }
        return;
    }
    let tb = t - LOAD_HEADER;
    let lines = ((tb / LOAD_BITMAP) * 192.0).min(192.0) as i32;
    rect(0.0, 0.0, VW, VH, c::WHITE);
    for i in 0..lines {
        let y = spectrum_line(i) as f32;
        draw_texture_ex(&s.mono, 0.0, y, WHITE, DrawTextureParams {
            source: Some(Rect::new(0.0, y, 256.0, 1.0)),
            ..Default::default()
        });
    }
    if tb > LOAD_BITMAP {
        let cells = (((tb - LOAD_BITMAP) / LOAD_ATTR) * 768.0).min(768.0) as i32;
        for k in 0..cells {
            let (cx, cy) = ((k % 32) as f32 * 8.0, (k / 32) as f32 * 8.0);
            draw_texture_ex(&s.color, cx, cy, WHITE, DrawTextureParams {
                source: Some(Rect::new(cx, cy, 8.0, 8.0)),
                ..Default::default()
            });
        }
    }
}

const LOAD_TOTAL: f32 = LOAD_HEADER + LOAD_BITMAP + LOAD_ATTR;

/// Border: loading stripes or a flat colour, like a real Spectrum TV border.
fn draw_border(screen: Screen, t: f32, flat: u8) {
    let (sw, sh) = (screen_width(), screen_height());
    if screen == Screen::Loading && t < LOAD_TOTAL {
        let header = t < LOAD_HEADER;
        let (a, b, band) = if header { (c::RED, c::CYAN, 14.0) } else { (c::BLUE, c::B_YELLOW, 4.0) };
        let mut y = -((t * 900.0) % (band * 2.0));
        let mut k = 0;
        while y < sh {
            let h = if header { band } else { band * rand::gen_range(0.5, 2.5) };
            draw_rectangle(0.0, y, sw, h + 1.0, zx(if k % 2 == 0 { a } else { b }));
            y += h;
            k += 1;
        }
    } else {
        clear_background(zx(flat));
    }
}

fn draw_title(s: &Splash, t: f32) {
    draw_texture(&s.color, 0.0, 0.0, WHITE);
    if (t * 2.0) as i32 % 2 == 0 {
        txt_c("PRESS ENTER TO START", 182.0, 1.0, c::B_WHITE);
    } else {
        txt_c("C: CONTROLS", 182.0, 1.0, c::B_CYAN);
    }
}

fn draw_controls() {
    txt_c("CONTROLS", 12.0, 2.0, c::B_YELLOW);
    for (i, (k, v)) in CONTROLS.iter().enumerate() {
        let y = 40.0 + i as f32 * 12.0;
        txt(k, 8.0, y, 1.0, c::B_CYAN);
        txt(v, 112.0, y, 1.0, c::B_WHITE);
    }
    txt_c("ENTER: BACK", 176.0, 1.0, c::B_GREEN);
}

fn draw_briefing(t: f32) {
    txt_c("MISSION 1", 8.0, 2.0, c::B_YELLOW);
    txt_c("O PRIMEIRO CASTELO", 26.0, 1.0, c::B_CYAN);
    let lines = wrap(BRIEFING, 41);
    let shown = (t * 45.0) as usize; // typewriter effect
    let mut used = 0;
    for (i, l) in lines.iter().enumerate() {
        if used >= shown {
            break;
        }
        let n = l.chars().count().min(shown - used);
        let part: String = l.chars().take(n).collect();
        txt(&part, 4.0, 44.0 + i as f32 * 10.0, 1.0, c::B_WHITE);
        used += l.chars().count().max(1);
    }
    if (t * 2.0) as i32 % 2 == 0 {
        txt_c("PRESS ENTER", 180.0, 1.0, c::B_GREEN);
    }
}

fn draw_world_map(s: &Splash, assets: &render::Assets, t: f32) {
    draw_texture(&s.map, 0.0, 0.0, WHITE);
    let ms = splash::missions();
    for (i, m) in ms.iter().enumerate() {
        let (x, y) = (m.cell.0 as f32 * 8.0 + 4.0, m.cell.1 as f32 * 8.0 + 4.0);
        let col = if i == 0 { c::B_GREEN } else if (t * 3.0) as i32 % 2 == 0 { c::B_RED } else { c::B_YELLOW };
        rect(x - 2.0, y - 2.0, 4.0, 4.0, col);
    }
    // the caravel sails from Portugal towards the next voyage
    let from = vec2(14.0 * 8.0, 4.0 * 8.0);
    let to = vec2(11.0 * 8.0, 7.0 * 8.0 + 4.0);
    let k = ((t / 4.0).min(1.0) * std::f32::consts::PI / 2.0).sin();
    let p = from + (to - from) * k;
    let bob = (t * 3.0).sin().round();
    draw_texture_ex(&assets.props.caravel, (p.x - 12.0).round(), (p.y - 14.0 + bob).round(), WHITE, DrawTextureParams {
        flip_x: true,
        ..Default::default()
    });
    rect(0.0, 144.0, 256.0, 48.0, c::BLACK);
    txt_c("THE VOYAGES OF THE CARAVEL", 147.0, 1.0, c::B_YELLOW);
    let sel = ((t / 2.0) as usize) % ms.len();
    let m = &ms[sel];
    txt_c(m.name, 159.0, 1.0, if m.available { c::B_GREEN } else { c::B_WHITE });
    txt_c(if m.available { "COMPLETED!" } else { "COMING SOON" }, 169.0, 1.0, c::B_CYAN);
    txt_c("ENTER: TITLE SCREEN", 181.0, 1.0, c::WHITE);
}

#[macroquad::main(conf)]
async fn main() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);
    let audio = Audio::new().await;
    let assets = render::Assets::build();
    let pic = splash::splash_picture();
    let splash = Splash {
        color: pic.to_texture(),
        mono: pic.mono(c::BLACK).to_texture(),
        map: splash::world_map().to_texture(),
    };

    let rt = render_target(VW as u32, VH as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
    cam.render_target = Some(rt.clone());

    let mut screen = Screen::Loading;
    let mut st = 0.0f32; // time in current screen
    let mut game = Game::new();
    let mut fullscreen = false;
    let mut audio = audio;
    let mut tune_played = false;
    // Developer aid: PRINCE_AUTOSHOT=<dir> walks through the screens, saves PNGs and exits.
    let autoshot = std::env::var("PRINCE_AUTOSHOT").ok();
    let mut shot_step = 0usize;
    let mut shot_frames = 0u32;

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        st += dt;
        let mut next = screen;

        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::M) {
            audio.muted = !audio.muted;
        }

        // ---------------- update
        match screen {
            Screen::Loading => {
                if st > LOAD_TOTAL + 0.3 || (st > 0.3 && (confirm() || is_key_pressed(KeyCode::Escape))) {
                    next = Screen::Title;
                }
            }
            Screen::Title => {
                if !tune_played {
                    audio.play(Sfx::Tune);
                    tune_played = true;
                }
                if confirm() {
                    audio.play(Sfx::Blip);
                    next = Screen::Briefing;
                } else if is_key_pressed(KeyCode::C) {
                    next = Screen::Controls;
                }
            }
            Screen::Controls => {
                if confirm() || is_key_pressed(KeyCode::Escape) {
                    next = Screen::Title;
                }
            }
            Screen::Briefing => {
                if confirm() && st > 0.3 {
                    game = Game::new();
                    next = Screen::Playing;
                }
            }
            Screen::Playing => {
                let inp = read_input();
                game.update(&inp, dt);
                for e in game.events.drain(..) {
                    audio.play(e);
                }
                if is_key_pressed(KeyCode::Tab) {
                    next = Screen::Tasks;
                } else if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    next = Screen::Paused;
                }
                match game.outcome {
                    Some(Outcome::Won) => next = Screen::Victory,
                    Some(Outcome::Lost) => next = Screen::GameOver,
                    None => {}
                }
            }
            Screen::Tasks => {
                if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Escape) || confirm() {
                    next = Screen::Playing;
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || confirm() {
                    next = Screen::Playing;
                } else if is_key_pressed(KeyCode::Q) {
                    next = Screen::Title;
                }
            }
            Screen::GameOver => {
                if confirm() && st > 0.5 {
                    game = Game::new();
                    next = Screen::Playing;
                } else if is_key_pressed(KeyCode::Escape) {
                    next = Screen::Title;
                }
            }
            Screen::Victory => {
                if confirm() && st > 1.0 {
                    next = Screen::WorldMap;
                }
            }
            Screen::WorldMap => {
                if confirm() && st > 0.5 {
                    tune_played = false;
                    next = Screen::Title;
                }
            }
        }

        // ---------------- draw the virtual Spectrum screen
        set_camera(&cam);
        clear_background(BLACK);
        match screen {
            Screen::Loading => draw_loading(&splash, st),
            Screen::Title => draw_title(&splash, st),
            Screen::Controls => draw_controls(),
            Screen::Briefing => draw_briefing(st),
            Screen::Playing => render::draw_game(&game, &assets),
            Screen::Tasks => {
                render::draw_game(&game, &assets);
                render::draw_tasks(&game);
            }
            Screen::Paused => {
                render::draw_game(&game, &assets);
                rect(64.0, 70.0, 128.0, 34.0, c::BLACK);
                txt_c("PAUSED", 76.0, 2.0, c::B_YELLOW);
                txt_c("Q: QUIT TO TITLE", 94.0, 1.0, c::WHITE);
            }
            Screen::GameOver => {
                render::draw_game(&game, &assets);
                rect(24.0, 56.0, 208.0, 56.0, c::BLACK);
                txt_c("AFONSO HAS FALLEN", 62.0, 2.0, c::B_RED);
                txt_c(game.death_reason, 82.0, 1.0, c::B_WHITE);
                txt_c("ENTER: TRY AGAIN   ESC: TITLE", 98.0, 1.0, c::B_CYAN);
            }
            Screen::Victory => {
                rect(0.0, 0.0, VW, VH, c::BLACK);
                let fig = &assets.afonso_armed.tex[sprites::F_VICTORY];
                draw_texture_ex(fig, 104.0, 40.0, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(48.0, 48.0)),
                    ..Default::default()
                });
                let fr = ((st * 8.0) as usize) % assets.props.banner.len();
                draw_texture(&assets.props.banner[fr], 150.0, 50.0, WHITE);
                txt_c("MISSION COMPLETE!", 100.0, 2.0, c::B_YELLOW);
                txt_c("24 JUNE 1128 - SÃO MAMEDE", 122.0, 1.0, c::B_CYAN);
                txt_c("THE COUNTY BECOMES A KINGDOM.", 134.0, 1.0, c::B_WHITE);
                let secs = game.time as i32;
                txt_c(&format!("TIME {:02}:{:02}", secs / 60, secs % 60), 150.0, 1.0, c::B_GREEN);
                txt_c("ENTER: TO THE CARAVEL", 176.0, 1.0, c::WHITE);
            }
            Screen::WorldMap => draw_world_map(&splash, &assets, st),
        }

        // ---------------- present: border + scaled screen
        set_default_camera();
        let border = if screen == Screen::Playing && game.flash > 0.0 {
            game.flash_col
        } else if screen == Screen::Loading && st >= LOAD_TOTAL {
            c::BLACK
        } else {
            c::BLACK
        };
        draw_border(screen, st, border);
        let (sw, sh) = (screen_width(), screen_height());
        // Spectrum proportions: 256x192 paper inside a 320x240 border
        let mut scale = (sw / 320.0).min(sh / 240.0);
        if scale >= 1.0 {
            scale = scale.floor();
        }
        let (w, h) = (VW * scale, VH * scale);
        let (ox, oy) = (((sw - w) / 2.0).floor(), ((sh - h) / 2.0).floor());
        draw_texture_ex(&rt.texture, ox, oy, WHITE, DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            flip_y: true,
            ..Default::default()
        });

        if let Some(dir) = &autoshot {
            shot_frames += 1;
            if shot_frames == 20 {
                // (name, screen, room to show)
                let plan: [(&str, Screen, Option<usize>); 14] = [
                    ("01_loading", Screen::Loading, None),
                    ("02_title", Screen::Title, None),
                    ("03_briefing", Screen::Briefing, None),
                    ("04_room_masmorra", Screen::Playing, Some(0)),
                    ("05_room_corredor", Screen::Playing, Some(1)),
                    ("06_room_espada", Screen::Playing, Some(2)),
                    ("07_room_portao", Screen::Playing, Some(3)),
                    ("08_room_salao_fight", Screen::Playing, Some(7)),
                    ("09_room_muralha", Screen::Playing, Some(8)),
                    ("10_room_menagem_boss", Screen::Playing, Some(10)),
                    ("11_room_porta", Screen::Playing, Some(11)),
                    ("12_tasks", Screen::Tasks, None),
                    ("13_victory", Screen::Victory, None),
                    ("14_worldmap", Screen::WorldMap, None),
                ];
                if shot_step > 0 {
                    get_screen_data().export_png(&format!("{dir}/{}.png", plan[shot_step - 1].0));
                }
                if shot_step >= plan.len() {
                    break;
                }
                let (_, scr, room) = plan[shot_step];
                if let Some(r) = room {
                    game.p.room = r;
                    game.has_sword = r >= 3;
                    game.p.st = game::St::Idle;
                    game.p.x = 40.0;
                    game.p.y = game::floor_y(match r { 0 => 2, 1 | 2 | 3 => 1, 7 | 8 => 2, _ => 1 });
                    if r == 7 || r == 10 {
                        // stand next to the enemy of the room
                        if let Some(e) = game.enemies.iter().find(|e| e.room == r) {
                            game.p.x = e.x - 22.0;
                            game.p.y = e.y;
                        }
                    }
                }
                next = scr;
                st = if scr == Screen::Loading { 4.6 } else { 3.0 };
                screen = scr;
                shot_step += 1;
                shot_frames = 0;
            }
        }

        if next != screen {
            screen = next;
            st = 0.0;
        }
        next_frame().await
    }
}
