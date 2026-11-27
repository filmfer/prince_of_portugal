#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! PRINCE OF PORTUGAL - a cinematic platformer starring Afonso Henriques.
mod game;
mod level;
mod missions;
mod paint;
mod pix;
mod profile;
mod render;
mod sound;
mod splash;
mod sprites;
mod video;

use game::{Game, Input, Outcome};
use level::MISSION_COUNT;
use macroquad::prelude::*;
use pix::{c, cola, col, draw_phys, rgb, txt, txt_c, wrap, PH, PW, VH, VW};
use render::{panel, Assets, RoomCache};
use profile::{fmt_time, Player, Profiles, MAX_NAME, MAX_PLAYERS};
use sound::{Audio, Sfx};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Loading,
    Title,
    Controls,
    Map,
    Briefing,
    Playing,
    Tasks,
    Paused,
    GameOver,
    Victory,
    Ending,
    Players,
    NameEntry,
    Confirm,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ask {
    Reset(usize),
    Delete(usize),
}

const CONTROLS: [(&str, &str); 10] = [
    ("LEFT/RIGHT, A/D", "RUN"),
    ("SHIFT + ARROW", "CAREFUL STEP (SAFE ON SPIKES)"),
    ("UP, W", "JUMP / CLIMB / OPEN THE GATE"),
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

// ---------------------------------------------------------------------------
// progress
// ---------------------------------------------------------------------------

// (player profiles and progress live in profile.rs)

// ---------------------------------------------------------------------------
// screens
// ---------------------------------------------------------------------------

/// Line order in which a ZX Spectrum fills its screen bitmap.
fn spectrum_line(i: i32) -> i32 {
    let third = i / 64;
    let rem = i % 64;
    third * 64 + (rem % 8) * 8 + rem / 8
}

struct Pics {
    color: Texture2D,
    mono: Texture2D,
    map: Texture2D,
}

const LOAD_HEADER: f32 = 1.4;
const LOAD_BITMAP: f32 = 3.6;
const LOAD_ATTR: f32 = 1.0;
const LOAD_TOTAL: f32 = LOAD_HEADER + LOAD_BITMAP + LOAD_ATTR;

fn draw_loading(s: &Pics, t: f32) {
    draw_rectangle(0.0, 0.0, VW, VH, col(c::B_WHITE));
    if t < LOAD_HEADER {
        if t > 0.8 {
            txt("PROGRAM: PRINCE", 2.0, 4.0, 1.0, c::BLACK);
        }
        return;
    }
    let tb = t - LOAD_HEADER;
    let lines = ((tb / LOAD_BITMAP) * 192.0).min(192.0) as i32;
    for i in 0..lines {
        let y = spectrum_line(i) as f32;
        draw_texture_ex(&s.mono, 0.0, y, WHITE, DrawTextureParams {
            source: Some(Rect::new(0.0, y * 2.0, 512.0, 2.0)),
            dest_size: Some(vec2(256.0, 1.0)),
            ..Default::default()
        });
    }
    if tb > LOAD_BITMAP {
        let cells = (((tb - LOAD_BITMAP) / LOAD_ATTR) * 768.0).min(768.0) as i32;
        for k in 0..cells {
            let (cx, cy) = ((k % 32) as f32 * 8.0, (k / 32) as f32 * 8.0);
            draw_texture_ex(&s.color, cx, cy, WHITE, DrawTextureParams {
                source: Some(Rect::new(cx * 2.0, cy * 2.0, 16.0, 16.0)),
                dest_size: Some(vec2(8.0, 8.0)),
                ..Default::default()
            });
        }
    }
}

fn draw_title(s: &Pics, t: f32) {
    draw_phys(&s.color, 0.0, 0.0, false, WHITE);
    let blink = (t * 1.6) as i32 % 2 == 0;
    txt_c(if blink { "PRESS ENTER TO PLAY" } else { "C: CONTROLS" }, 181.0, 1.0, if blink { c::B_WHITE } else { rgb(150, 220, 240) });
}

fn draw_controls() {
    draw_rectangle(0.0, 0.0, VW, VH, col(rgb(16, 12, 20)));
    panel(8.0, 6.0, 240.0, 180.0);
    txt_c("CONTROLS", 14.0, 2.0, c::GOLD);
    for (i, (k, v)) in CONTROLS.iter().enumerate() {
        let y = 40.0 + i as f32 * 12.5;
        txt(k, 16.0, y, 1.0, rgb(150, 220, 240));
        txt(v, 112.0, y, 1.0, c::B_WHITE);
    }
    txt_c("ENTER: BACK", 172.0, 1.0, c::B_GREEN);
}

struct MapState {
    sel: usize,
    ship: Vec2,
}

fn marker_pos(m: &splash::Mission) -> Vec2 {
    vec2(m.cell.0 as f32 * 8.0 + 4.0, m.cell.1 as f32 * 8.0 + 4.0)
}

fn draw_map(s: &Pics, a: &Assets, ms: &MapState, unlocked: usize, t: f32, pl: Option<&Player>) {
    draw_phys(&s.map, 0.0, 0.0, false, WHITE);
    let list = splash::missions();
    // route
    for w in list.windows(2) {
        let (p0, p1) = (marker_pos(&w[0]), marker_pos(&w[1]));
        let n = ((p1 - p0).length() / 3.0) as i32;
        for k in 0..n {
            if k % 2 == 0 {
                let p = p0 + (p1 - p0) * (k as f32 / n as f32);
                draw_rectangle(p.x, p.y, 1.0, 1.0, cola(rgb(250, 240, 210), 0.7));
            }
        }
    }
    for (i, m) in list.iter().enumerate() {
        let p = marker_pos(m);
        let open = matches!(m.playable, Some(k) if k < unlocked);
        let colr = if !open { rgb(120, 120, 130) } else if i == ms.sel { c::GOLD } else { c::B_RED };
        let r = if i == ms.sel { 3.0 + (t * 6.0).sin() * 0.6 } else { 2.2 };
        draw_circle(p.x, p.y, r + 0.8, col(c::INK));
        draw_circle(p.x, p.y, r, col(colr));
        if let (Some(pl), Some(k)) = (pl, m.playable) {
            if pl.completed(k) {
                draw_line(p.x - 1.6, p.y, p.x - 0.4, p.y + 1.4, 0.8, col(c::B_WHITE));
                draw_line(p.x - 0.4, p.y + 1.4, p.x + 1.8, p.y - 1.4, 0.8, col(c::B_WHITE));
            }
        }
    }
    if let Some(pl) = pl {
        let label = format!("{}  {}/{}", pl.name, pl.completed_count(), MISSION_COUNT);
        let w = pix::text_w(&label, 1.0) + 8.0;
        panel(2.0, 2.0, w, 12.0);
        txt(&label, 6.0, 5.0, 1.0, c::GOLD);
    }
    let bob = (t * 2.5).sin() * 0.8;
    let flip = list[ms.sel].cell.0 as f32 * 8.0 + 4.0 < ms.ship.x;
    draw_phys(&a.props.caravel, ms.ship.x - 16.0, ms.ship.y - 24.0 + bob, flip, WHITE);

    panel(0.0, 144.0, 256.0, 48.0);
    txt_c("THE VOYAGES OF THE CARAVEL", 150.0, 1.0, c::GOLD);
    let m = &list[ms.sel];
    let done = match (pl, m.playable) {
        (Some(pl), Some(k)) => pl.best[k],
        _ => None,
    };
    let best_line;
    let status = match m.playable {
        Some(_) if done.is_some() => {
            best_line = format!("COMPLETED - BEST {}   ENTER: PLAY AGAIN", fmt_time(done.unwrap()));
            (best_line.as_str(), c::B_GREEN)
        }
        Some(k) if k < unlocked => ("ENTER: SET SAIL", c::B_GREEN),
        Some(_) => ("LOCKED - COMPLETE THE PREVIOUS MISSION", rgb(200, 160, 120)),
        None => ("COMING SOON", rgb(150, 220, 240)),
    };
    txt_c(&format!("{}. {}", ms.sel + 1, m.name), 162.0, 1.0, c::B_WHITE);
    txt_c(status.0, 173.0, 1.0, status.1);
    txt_c("< > CHOOSE    ESC: PLAYERS", 183.5, 0.5, rgb(200, 190, 170));
}

fn draw_briefing(g: &Game, t: f32) {
    for y in 0..192 {
        let k = y as f32 / 192.0;
        draw_rectangle(0.0, y as f32, VW, 1.0, col(pix::mix(rgb(40, 28, 20), rgb(12, 8, 10), k)));
    }
    panel(6.0, 4.0, 244.0, 184.0);
    txt_c(&format!("MISSION {}", g.mission + 1), 12.0, 1.0, rgb(150, 220, 240));
    txt_c(g.level.title, 24.0, 2.0, c::GOLD);
    txt_c(g.level.subtitle, 44.0, 1.0, rgb(230, 210, 170));
    let lines = wrap(g.level.briefing, 39);
    let shown = (t * 50.0) as usize;
    let mut used = 0;
    for (i, l) in lines.iter().enumerate() {
        if used >= shown {
            break;
        }
        let n = l.chars().count().min(shown - used);
        let part: String = l.chars().take(n).collect();
        txt(&part, 12.0, 60.0 + i as f32 * 9.5, 1.0, c::B_WHITE);
        used += l.chars().count().max(1);
    }
    if (t * 2.0) as i32 % 2 == 0 {
        txt_c("PRESS ENTER", 176.0, 1.0, c::B_GREEN);
    }
}

fn draw_victory(g: &Game, a: &Assets, t: f32, record: bool) {
    for y in 0..192 {
        let k = y as f32 / 192.0;
        draw_rectangle(0.0, y as f32, VW, 1.0, col(pix::mix(rgb(30, 40, 90), rgb(230, 150, 90), k)));
    }
    let fig = &a.afonso_armed.tex[sprites::F_VICTORY];
    draw_ellipse(118.0, 92.0, 14.0, 2.0, 0.0, cola(c::BLACK, 0.4));
    draw_phys(fig, 95.0, 44.0, false, WHITE);
    let fr = ((t * 10.0) as usize) % a.props.banner.len();
    draw_phys(&a.props.banner[fr], 134.0, 60.0, false, WHITE);
    panel(16.0, 98.0, 224.0, 88.0);
    txt_c("MISSION COMPLETE!", 106.0, 2.0, c::GOLD);
    txt_c(g.level.victory[0], 128.0, 1.0, rgb(150, 220, 240));
    txt_c(g.level.victory[1], 140.0, 1.0, c::B_WHITE);
    let secs = g.time as i32;
    let tm = format!("TIME {:02}:{:02}", secs / 60, secs % 60);
    if record && (t * 3.0) as i32 % 2 == 0 {
        txt_c(&format!("{tm}  -  NEW RECORD!"), 156.0, 1.0, c::GOLD);
    } else {
        txt_c(&tm, 156.0, 1.0, c::B_GREEN);
    }
    txt_c("ENTER: BACK TO THE CARAVEL", 172.0, 1.0, c::B_WHITE);
}

const ENDING: [(&str, u8); 22] = [
    ("THE END", 2),
    ("", 0),
    ("AFONSO HENRIQUES", 1),
    ("FIRST KING OF PORTUGAL", 3),
    ("", 0),
    ("1128  VICTORY AT SÃO MAMEDE", 0),
    ("1139  PROCLAIMED KING AFTER OURIQUE", 0),
    ("1143  TREATY OF ZAMORA", 0),
    ("1147  LISBOA AND SINTRA ARE TAKEN", 0),
    ("1179  THE POPE RECOGNISES THE KINGDOM", 0),
    ("1185  THE FIRST KING DIES IN COIMBRA", 0),
    ("", 0),
    ("HIS LEGEND SAILED ON: TOMAR, ALJUBARROTA,", 3),
    ("CEUTA, THE CARAVELS AND THE CAPE.", 3),
    ("", 0),
    ("A GAME BY", 3),
    ("FILMFER - GAME DIVISION", 1),
    ("", 0),
    ("THANK YOU FOR PLAYING", 0),
    ("OBRIGADO!", 2),
    ("", 0),
    ("PRESS ENTER", 4),
];

/// Closing credits after the final mission: dawn over the castle, scrolling history.
fn draw_ending(a: &Assets, t: f32) {
    for y in 0..192 {
        let k = y as f32 / 192.0;
        draw_rectangle(0.0, y as f32, VW, 1.0, col(pix::mix(rgb(20, 24, 70), rgb(250, 170, 100), (k * 1.4 - (t * 0.02).min(0.3)).clamp(0.0, 1.0))));
    }
    draw_circle(200.0, 150.0 - (t * 1.5).min(40.0), 14.0, cola(rgb(255, 220, 140), 0.9));
    draw_rectangle(0.0, 150.0, VW, 42.0, col(rgb(30, 50, 34)));
    let fig = &a.afonso_armed.tex[sprites::F_VICTORY];
    draw_phys(fig, 20.0, 104.0, false, WHITE);
    let fr = ((t * 10.0) as usize) % a.props.banner.len();
    draw_phys(&a.props.banner[fr], 58.0, 120.0, false, WHITE);
    let scroll = 200.0 - t * 14.0;
    for (i, (line, style)) in ENDING.iter().enumerate() {
        let y = scroll + i as f32 * 14.0;
        let y = if i == ENDING.len() - 1 { y.max(170.0) } else { y };
        if !(-20.0..200.0).contains(&y) || line.is_empty() {
            continue;
        }
        let (scale, c) = match style {
            1 => (1.0, c::GOLD),
            2 => (2.0, c::GOLD),
            3 => (1.0, rgb(200, 230, 245)),
            4 => (1.0, if (t * 2.0) as i32 % 2 == 0 { c::B_GREEN } else { c::B_WHITE }),
            _ => (1.0, c::B_WHITE),
        };
        txt_c(line, y, scale, c);
    }
}

fn backdrop() {
    for y in 0..192 {
        let k = y as f32 / 192.0;
        draw_rectangle(0.0, y as f32, VW, 1.0, col(pix::mix(rgb(24, 30, 70), rgb(12, 10, 18), k)));
    }
}

fn draw_players(pr: &Profiles, sel: usize, a: &Assets, t: f32) {
    backdrop();
    panel(8.0, 6.0, 240.0, 180.0);
    txt_c("WHO RIDES WITH AFONSO?", 14.0, 1.0, c::GOLD);
    txt_c("CHOOSE YOUR PLAYER", 25.0, 1.0, rgb(150, 220, 240));
    let rows = pr.players.len() + usize::from(pr.players.len() < MAX_PLAYERS);
    for i in 0..rows {
        let y = 40.0 + i as f32 * 14.0;
        if i == sel {
            draw_rectangle(14.0, y - 3.0, 228.0, 13.0, cola(c::GOLD, 0.25 + 0.1 * (t * 4.0).sin()));
            txt(">", 17.0, y, 1.0, c::GOLD);
        }
        if let Some(p) = pr.players.get(i) {
            txt(&p.name, 26.0, y, 1.0, if i == pr.current { c::B_WHITE } else { rgb(210, 205, 190) });
            for m in 0..MISSION_COUNT {
                let x = 118.0 + m as f32 * 8.0;
                let colr = if p.completed(m) { c::GOLD } else { rgb(60, 56, 70) };
                draw_rectangle(x, y, 6.0, 6.0, col(colr));
                draw_rectangle_lines(x, y, 6.0, 6.0, 0.5, col(c::INK));
            }
            txt(&format!("{}/{}", p.completed_count(), MISSION_COUNT), 186.0, y, 1.0, rgb(150, 220, 240));
        } else {
            txt("+ NEW PLAYER", 26.0, y, 1.0, c::B_GREEN);
        }
    }
    let shield = &a.props.shield_full;
    draw_phys(shield, 226.0, 9.0, false, WHITE);
    txt_c("ENTER: PLAY   N: NEW PLAYER   ESC: TITLE", 164.0, 0.5, c::B_WHITE);
    txt_c("R: RESET ALL LEVELS   D: DELETE PLAYER", 174.0, 0.5, rgb(240, 170, 140));
}

fn draw_name_entry(buf: &str, err: &str, t: f32) {
    backdrop();
    panel(24.0, 50.0, 208.0, 92.0);
    txt_c("NEW PLAYER", 58.0, 2.0, c::GOLD);
    txt_c("TYPE YOUR NAME:", 80.0, 1.0, rgb(150, 220, 240));
    draw_rectangle(50.0, 92.0, 156.0, 14.0, col(rgb(10, 8, 14)));
    draw_rectangle_lines(50.0, 92.0, 156.0, 14.0, 1.0, col(c::GOLD_DK));
    let cursor = if (t * 2.5) as i32 % 2 == 0 { "_" } else { "" };
    txt(&format!("{buf}{cursor}"), 55.0, 96.0, 1.0, c::B_WHITE);
    if !err.is_empty() {
        txt_c(err, 112.0, 1.0, c::B_RED);
    }
    txt_c(&format!("MAX {MAX_NAME} LETTERS    ENTER: OK    ESC: CANCEL"), 128.0, 0.5, rgb(200, 190, 170));
}

fn draw_confirm(pr: &Profiles, ask: Ask, a: &Assets, sel: usize, t: f32) {
    draw_players(pr, sel, a, t);
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.55));
    panel(20.0, 64.0, 216.0, 60.0);
    let (q, name) = match ask {
        Ask::Reset(i) => ("RESET ALL LEVELS OF", pr.players.get(i).map(|p| p.name.as_str()).unwrap_or("")),
        Ask::Delete(i) => ("DELETE THE PLAYER", pr.players.get(i).map(|p| p.name.as_str()).unwrap_or("")),
    };
    txt_c(q, 72.0, 1.0, c::B_WHITE);
    txt_c(&format!("{name}?"), 84.0, 2.0, c::GOLD);
    txt_c("Y: YES      N: NO", 108.0, 1.0, rgb(240, 170, 140));
}

/// Spectrum-style loading stripes in the letterbox.
fn draw_stripes(t: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let header = t < LOAD_HEADER;
    let (a, b, band) = if header { (c::RED, c::CYAN, 18.0) } else { (c::BLUE, c::B_YELLOW, 5.0) };
    let mut y = -((t * 900.0) % (band * 2.0));
    let mut k = 0;
    while y < sh {
        let hgt = if header { band } else { band * rand::gen_range(0.5, 2.5) };
        draw_rectangle(0.0, y, sw, hgt + 1.0, col(if k % 2 == 0 { a } else { b }));
        y += hgt;
        k += 1;
    }
}

#[macroquad::main(conf)]
async fn main() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);
    let mut audio = Audio::new().await;
    let assets = Assets::build();
    let pic = splash::splash_picture();
    let pics = Pics { color: pic.to_texture(), mono: pic.dither_mono().to_texture(), map: splash::world_map().to_texture() };
    // PRINCE_VIDEO=<file.mp4> renders the 4K presentation video and exits.
    let vid_out = std::env::var("PRINCE_VIDEO").ok();
    let vid_test = std::env::var("PRINCE_VIDEO_TEST").ok();
    if vid_out.is_some() || vid_test.is_some() {
        video::make(vid_out, vid_test, &assets, &pics).await;
        return;
    }
    let mut cache = RoomCache::default();

    let rt = render_target(PW, PH);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
    cam.render_target = Some(rt.clone());

    let mut prof = Profiles::load();
    let mut psel = prof.current;
    let mut name_buf = String::new();
    let mut name_err: &str = "";
    let mut ask = Ask::Reset(0);
    let mut new_record = false;
    let mut screen = Screen::Loading;
    let mut st = 0.0f32;
    let mut game = Game::new(0);
    let mut fullscreen = false;
    let mut tune_played = false;
    let list = splash::missions();
    let mut map = MapState { sel: prof.unlocked() - 1, ship: marker_pos(&list[prof.unlocked() - 1]) };

    // Developer aid: PRINCE_AUTOSHOT=<dir> saves screenshots of many screens and exits.
    let autoshot = std::env::var("PRINCE_AUTOSHOT").ok();
    let mut shots: Vec<(String, Screen, usize, Option<usize>)> = Vec::new();
    if autoshot.is_some() {
        shots.push(("00_loading".into(), Screen::Loading, 0, None));
        shots.push(("01_title".into(), Screen::Title, 0, None));
        shots.push(("02_map".into(), Screen::Map, 0, None));
        shots.push(("03_players".into(), Screen::Players, 0, None));
        shots.push(("04_name".into(), Screen::NameEntry, 0, None));
        for m in 0..MISSION_COUNT {
            shots.push((format!("m{m}_briefing"), Screen::Briefing, m, None));
            for r in 0..level::mission(m).rooms.len() {
                shots.push((format!("m{m}_room{r:02}"), Screen::Playing, m, Some(r)));
            }
        }
        shots.push(("90_tasks".into(), Screen::Tasks, 1, None));
        shots.push(("91_victory".into(), Screen::Victory, 2, None));
        shots.push(("92_ending".into(), Screen::Ending, 7, None));
    }
    let mut shot_i = 0usize;
    let mut shot_frames = 0u32;

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        st += dt;
        let mut next = screen;

        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::M) && screen != Screen::NameEntry {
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
                    if prof.players.is_empty() {
                        name_buf.clear();
                        name_err = "";
                        next = Screen::NameEntry;
                    } else {
                        psel = prof.current;
                        next = Screen::Players;
                    }
                } else if is_key_pressed(KeyCode::C) {
                    next = Screen::Controls;
                }
            }
            Screen::Controls => {
                if confirm() || is_key_pressed(KeyCode::Escape) {
                    next = Screen::Title;
                }
            }
            Screen::Map => {
                let n = list.len();
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    map.sel = (map.sel + 1) % n;
                    audio.play(Sfx::Blip);
                } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                    map.sel = (map.sel + n - 1) % n;
                    audio.play(Sfx::Blip);
                }
                let target = marker_pos(&list[map.sel]);
                map.ship += (target - map.ship) * (dt * 3.0).min(1.0);
                if confirm() && st > 0.3 {
                    if let Some(k) = list[map.sel].playable {
                        if k < prof.unlocked() {
                            game = Game::new(k);
                            cache.clear();
                            next = Screen::Briefing;
                        }
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    psel = prof.current;
                    next = Screen::Players;
                }
            }
            Screen::Players => {
                let rows = prof.players.len() + usize::from(prof.players.len() < MAX_PLAYERS);
                let on_player = psel < prof.players.len();
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    psel = (psel + 1) % rows.max(1);
                    audio.play(Sfx::Blip);
                } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    psel = (psel + rows.max(1) - 1) % rows.max(1);
                    audio.play(Sfx::Blip);
                } else if (confirm() && !on_player || is_key_pressed(KeyCode::N)) && prof.players.len() < MAX_PLAYERS {
                    name_buf.clear();
                    name_err = "";
                    next = Screen::NameEntry;
                } else if confirm() && on_player && st > 0.2 {
                    prof.current = psel;
                    prof.save();
                    let u = prof.unlocked();
                    map = MapState { sel: u - 1, ship: marker_pos(&list[u - 1]) };
                    audio.play(Sfx::Pickup);
                    next = Screen::Map;
                } else if is_key_pressed(KeyCode::R) && on_player {
                    ask = Ask::Reset(psel);
                    next = Screen::Confirm;
                } else if (is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Delete)) && on_player {
                    ask = Ask::Delete(psel);
                    next = Screen::Confirm;
                } else if is_key_pressed(KeyCode::Escape) {
                    next = Screen::Title;
                }
            }
            Screen::NameEntry => {
                while let Some(ch) = get_char_pressed() {
                    if profile::name_char_ok(ch) && name_buf.chars().count() < MAX_NAME {
                        name_buf.extend(ch.to_uppercase());
                        name_err = "";
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    name_buf.pop();
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                    let clean = profile::clean_name(&name_buf);
                    if clean.is_empty() {
                        name_err = "PLEASE TYPE A NAME";
                    } else if prof.exists(&clean) {
                        name_err = "THAT NAME ALREADY EXISTS";
                    } else if prof.add(&clean) {
                        prof.save();
                        psel = prof.current;
                        map = MapState { sel: 0, ship: marker_pos(&list[0]) };
                        audio.play(Sfx::Pickup);
                        next = Screen::Map;
                    } else {
                        name_err = "NO ROOM FOR MORE PLAYERS";
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    next = if prof.players.is_empty() { Screen::Title } else { Screen::Players };
                }
            }
            Screen::Confirm => {
                if is_key_pressed(KeyCode::Y) {
                    match ask {
                        Ask::Reset(i) => {
                            if let Some(p) = prof.players.get_mut(i) {
                                p.reset();
                            }
                        }
                        Ask::Delete(i) => {
                            prof.remove(i);
                            psel = psel.min(prof.players.len().saturating_sub(1));
                        }
                    }
                    prof.save();
                    audio.play(Sfx::Door);
                    next = if prof.players.is_empty() { Screen::Title } else { Screen::Players };
                } else if is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::Escape) {
                    next = Screen::Players;
                }
            }
            Screen::Briefing => {
                if confirm() && st > 0.3 {
                    next = Screen::Playing;
                } else if is_key_pressed(KeyCode::Escape) {
                    next = Screen::Map;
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
                    Some(Outcome::Won) => {
                        let secs = (game.time as u32).max(1);
                        new_record = prof.player_mut().map(|p| p.complete(game.mission, secs)).unwrap_or(false);
                        prof.save();
                        next = Screen::Victory;
                    }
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
                    next = Screen::Map;
                }
            }
            Screen::GameOver => {
                if confirm() && st > 0.5 {
                    game = Game::new(game.mission);
                    cache.clear();
                    next = Screen::Playing;
                } else if is_key_pressed(KeyCode::Escape) {
                    next = Screen::Map;
                }
            }
            Screen::Victory => {
                if confirm() && st > 1.0 {
                    if game.mission == MISSION_COUNT - 1 {
                        audio.play(Sfx::Tune);
                        next = Screen::Ending;
                    } else {
                        map.sel = (game.mission + 1).min(list.len() - 1);
                        next = Screen::Map;
                    }
                }
            }
            Screen::Ending => {
                if confirm() && st > 3.0 {
                    tune_played = false;
                    next = Screen::Title;
                }
            }
        }

        // ---------------- draw the virtual screen (512x384 render target)
        set_camera(&cam);
        clear_background(BLACK);
        match screen {
            Screen::Loading => draw_loading(&pics, st),
            Screen::Title => draw_title(&pics, st),
            Screen::Controls => draw_controls(),
            Screen::Map => draw_map(&pics, &assets, &map, prof.unlocked(), st, prof.player()),
            Screen::Players => draw_players(&prof, psel, &assets, st),
            Screen::NameEntry => draw_name_entry(&name_buf, name_err, st),
            Screen::Confirm => draw_confirm(&prof, ask, &assets, psel, st),
            Screen::Briefing => draw_briefing(&game, st),
            Screen::Playing | Screen::Tasks | Screen::Paused | Screen::GameOver => {
                // aboard ship the whole view rocks gently with the waves
                let theme = game.level.rooms[game.p.room].theme;
                if theme.is_ship() {
                    let mut rock = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
                    rock.render_target = Some(rt.clone());
                    rock.rotation = (game.time * 1.1).sin() * 0.9;
                    rock.zoom *= 1.035;
                    rock.target.y = 96.0 + (game.time * 1.7).sin() * 0.8;
                    set_camera(&rock);
                }
                if game.level.storm && theme == level::Theme::StormDeck {
                    // the storm throws the ship around much harder
                    let mut rock = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
                    rock.render_target = Some(rt.clone());
                    rock.rotation = (game.time * 1.3).sin() * 2.4 + (game.time * 3.1).sin() * 0.5;
                    rock.zoom *= 1.08;
                    rock.target.y = 96.0 + (game.time * 1.9).sin() * 2.0;
                    set_camera(&rock);
                }
                render::draw_world(&game, &assets, &mut cache);
                set_camera(&cam);
                render::draw_weather(&game);
                render::draw_flash(&game);
                render::draw_hud(&game, &assets);
                match screen {
                    Screen::Tasks => render::draw_tasks(&game),
                    Screen::Paused => {
                        panel(60.0, 64.0, 136.0, 44.0);
                        txt_c("PAUSED", 72.0, 2.0, c::GOLD);
                        txt_c("Q: QUIT TO THE MAP", 94.0, 1.0, c::B_WHITE);
                    }
                    Screen::GameOver => {
                        panel(20.0, 54.0, 216.0, 62.0);
                        txt_c("AFONSO HAS FALLEN", 62.0, 2.0, c::B_RED);
                        txt_c(game.death_reason, 84.0, 1.0, c::B_WHITE);
                        txt_c("ENTER: TRY AGAIN   ESC: MAP", 100.0, 1.0, rgb(150, 220, 240));
                    }
                    _ => {}
                }
            }
            Screen::Victory => draw_victory(&game, &assets, st, new_record),
            Screen::Ending => draw_ending(&assets, st),
        }

        // ---------------- present
        set_default_camera();
        clear_background(BLACK);
        let (sw, sh) = (screen_width(), screen_height());
        let loading = screen == Screen::Loading && st < LOAD_TOTAL;
        if loading {
            draw_stripes(st);
        }
        let mut scale = (sw / VW).min(sh / VH);
        if loading {
            scale *= 0.8;
        }
        if scale >= 1.0 {
            scale = (scale * 2.0).floor() / 2.0;
        }
        // integer phys-pixel scaling stays crisp, otherwise smooth it
        let crisp = ((scale * 0.5).fract()).abs() < 0.01;
        rt.texture.set_filter(if crisp { FilterMode::Nearest } else { FilterMode::Linear });
        let (w, h) = (VW * scale, VH * scale);
        let (ox, oy) = (((sw - w) / 2.0).floor(), ((sh - h) / 2.0).floor());
        draw_texture_ex(&rt.texture, ox, oy, WHITE, DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            flip_y: true,
            ..Default::default()
        });

        // ---------------- developer screenshots
        if let Some(dir) = &autoshot {
            shot_frames += 1;
            if shot_frames == 8 {
                if shot_i > 0 {
                    get_screen_data().export_png(&format!("{dir}/{}.png", shots[shot_i - 1].0));
                }
                if shot_i >= shots.len() {
                    break;
                }
                let (_, scr, m, room) = shots[shot_i].clone();
                if game.mission != m || scr == Screen::Briefing {
                    game = Game::new(m);
                }
                if let Some(r) = room {
                    // put Afonso on a sensible floor in that room, next to an enemy if any
                    game.has_sword = true;
                    let lv = &game.level;
                    let spot = game
                        .enemies
                        .iter()
                        .find(|e| e.room == r)
                        .map(|e| (game::col_of(e.x) - 2, game::row_of(e.y - 2.0)))
                        .filter(|(cc, rr)| (0..16).contains(cc) && lv.rooms[r].tiles[*rr as usize][*cc as usize].is_floor())
                        .or_else(|| {
                            (0..3).rev().flat_map(|rr| (0..16).map(move |cc| (cc, rr))).find(|(cc, rr)| {
                                let t = lv.rooms[r].tiles[*rr as usize][*cc as usize];
                                t.is_floor() && t != level::Tile::Wall
                            })
                        })
                        .unwrap_or((4, 2));
                    game.p.room = r;
                    game.p.x = spot.0 as f32 * 16.0 + 8.0;
                    game.p.y = game::floor_y(spot.1);
                    game.p.st = game::St::Idle;
                    game.time = 3.0;
                    game.msg_t = 0.0;
                }
                if scr == Screen::NameEntry {
                    while get_char_pressed().is_some() {}
                }
                screen = scr;
                next = scr;
                st = if scr == Screen::Loading { 4.4 } else { 5.0 };
                shot_i += 1;
                shot_frames = 0;
            }
        }

        if next != screen {
            if next == Screen::NameEntry {
                // forget keys typed on earlier screens (N, Enter...)
                while get_char_pressed().is_some() {}
            }
            screen = next;
            st = 0.0;
        }
        next_frame().await
    }
}
