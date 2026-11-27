//! Presentation video: renders scripted scenes of every mission at 3840x2160 and streams
//! the frames to ffmpeg, with a synchronised beeper soundtrack and history subtitles.
//!
//!   PRINCE_VIDEO=prince_of_portugal_trailer.mp4 cargo run --release
//!   PRINCE_VIDEO_TEST=<dir>  (instead: saves a few sample frames as PNG)
use super::{draw_loading, draw_map, draw_title, marker_pos, MapState, Pics, LOAD_TOTAL};
use crate::game::{self, Game, Input, St};
use crate::level::{self, MISSION_COUNT};
use crate::pix::{col, cola, mix, rgb, PixBuf, PH, PW, VH, VW};
use crate::render::{self, Assets, RoomCache};
use crate::sound::{self, Sfx};
use crate::splash;
use macroquad::prelude::*;
use std::io::Write;
use std::process::{Command, Stdio};

const W: u32 = 3840;
const H: u32 = 2160;
const FPS: f32 = 30.0;
const COMPANY: &str = "FilMFer - Game Division";

// game view: 4:3 at an integer 5x scale, centred, subtitles underneath
const GX: f32 = 640.0;
const GW: f32 = 2560.0;
const GH: f32 = 1920.0;

#[derive(Clone, Copy)]
enum Kind {
    Company,
    Loading,
    Title,
    Play { mission: usize, room: usize, col: i32, row: i32, dir: f32, climb_at: Option<i32> },
    Map,
    End,
}

struct Shot {
    kind: Kind,
    dur: f32,
}

fn play(mission: usize, room: usize, col: i32, row: i32, dir: f32, climb_at: Option<i32>) -> Shot {
    Shot { kind: Kind::Play { mission, room, col, row, dir, climb_at }, dur: 3.5 }
}

fn shots() -> Vec<Shot> {
    vec![
        Shot { kind: Kind::Company, dur: 4.0 },
        Shot { kind: Kind::Loading, dur: 6.5 },
        Shot { kind: Kind::Title, dur: 3.5 },
        // 1 Guimarães
        play(0, 0, 3, 2, 1.0, Some(10)),
        play(0, 10, 7, 1, 1.0, None),
        // 2 Lisboa
        play(1, 1, 7, 2, 1.0, None),
        play(1, 6, 1, 2, 1.0, None),
        // 3 Tomar
        play(2, 1, 1, 2, 1.0, None),
        play(2, 7, 7, 2, 1.0, None),
        // 4 Aljubarrota
        play(3, 1, 0, 2, 1.0, None),
        play(3, 5, 1, 2, 1.0, None),
        // 5 Ceuta
        play(4, 1, 7, 2, 1.0, Some(9)),
        play(4, 6, 0, 2, 1.0, None),
        // 6 the caravel
        play(5, 2, 1, 2, 1.0, None),
        play(5, 5, 7, 2, 1.0, None),
        // 7 Cape of Storms
        play(6, 0, 13, 2, -1.0, None),
        play(6, 7, 2, 2, 1.0, None),
        // 8 the final mission: Lisboa and the Castelo dos Mouros
        play(7, 1, 1, 2, 1.0, None),
        play(7, 6, 7, 2, 1.0, None),
        Shot { kind: Kind::Map, dur: 7.0 },
        Shot { kind: Kind::End, dur: 5.0 },
    ]
}

/// (start, end, text) in seconds. History notes are short and in plain words.
fn subtitles() -> Vec<(f32, f32, &'static str)> {
    vec![
        (4.6, 10.3, "Prince of Portugal is a tribute to the 8-bit computer games of the 1980s - it even loads like a ZX Spectrum tape."),
        (10.6, 13.9, "Its hero is Afonso Henriques (c. 1109-1185), the first King of Portugal."),
        (14.1, 20.9, "1128 - Battle of São Mamede, near Guimarães: young Afonso Henriques defeats the nobles led by Count Fernão Peres de Trava and takes power in the County of Portucale."),
        (21.1, 27.9, "1147 - Helped by crusaders sailing to the Holy Land, Afonso Henriques conquers Lisboa after a four-month siege. Legend says the knight Martim Moniz died holding a castle gate open."),
        (28.1, 34.9, "1160 - Gualdim Pais, Master of the Knights Templar, founds the castle of Tomar. In 1190 its knights resist a great Almohad siege."),
        (35.1, 41.9, "1385 - At Aljubarrota, King João I and Nuno Álvares Pereira defeat the much larger army of Castile. Legend says the baker Brites de Almeida fought the soldiers hiding in her oven with her bread shovel."),
        (42.1, 48.9, "1415 - Portugal conquers Ceuta, in North Africa: the beginning of the great Portuguese expansion overseas."),
        (49.1, 55.9, "The caravel - small, fast and able to sail close to the wind - carried Portuguese navigators ever further along the coast of Africa."),
        (56.1, 62.9, "1488 - Bartolomeu Dias rounds the southern tip of Africa. A century later, the poet Luís de Camões imagined its storms as the giant Adamastor."),
        (63.1, 69.9, "1147 - After Lisboa fell, the Moorish castle on the misty hills of Sintra - the Castelo dos Mouros - surrendered to Afonso Henriques. This is the final mission."),
        (70.1, 76.9, "In the game, the legend of the first king travels through the ages - from Guimarães to the Cape of Good Hope, and home again to Lisboa."),
    ]
}

fn chapter_info(m: usize) -> (&'static str, &'static str, &'static str) {
    match m {
        0 => ("MISSION 1", "GUIMARÃES", "1128"),
        1 => ("MISSION 2", "LISBOA", "1147"),
        2 => ("MISSION 3", "TOMAR", "1190"),
        3 => ("MISSION 4", "ALJUBARROTA", "1385"),
        4 => ("MISSION 5", "CEUTA", "1415"),
        5 => ("MISSION 6", "A CARAVELA", "SÉC. XV"),
        6 => ("MISSION 7", "CABO DAS TORMENTAS", "1488"),
        _ => ("MISSION 8", "LISBOA E SINTRA", "1147"),
    }
}

/// Plays a shot like a player would: run, jump gaps, step carefully over spikes, climb, fight.
fn bot(g: &Game, dir: f32, climb_at: Option<i32>, climbed: &mut bool, frame: u32) -> Input {
    let mut inp = Input::default();
    if let Some(fi) = g.foe {
        let e = &g.enemies[fi];
        let dx = e.x - g.p.x;
        if e.st == St::Attack && e.t < 0.14 && frame % 3 != 0 {
            inp.block = true;
        } else if dx.abs() > 26.0 {
            if dx > 0.0 { inp.right = true } else { inp.left = true }
        } else if frame % 13 == 0 {
            inp.attack = true;
        }
        return inp;
    }
    if dir > 0.0 { inp.right = true } else { inp.left = true }
    if !g.p.grounded() {
        return inp;
    }
    let col = game::col_of(g.p.x);
    let row = g.p.row();
    if let Some(c) = climb_at {
        if !*climbed && col == c {
            *climbed = true;
            inp = Input { up_pressed: true, ..Default::default() };
            return inp;
        }
    }
    let ahead = col + dir as i32;
    let t = g.level.tile(g.p.room, ahead, row);
    if t == level::Tile::Spikes || g.level.tile(g.p.room, col, row) == level::Tile::Spikes {
        inp.careful = true;
    }
    let edge = if dir > 0.0 { (col + 1) as f32 * 16.0 - g.p.x } else { g.p.x - col as f32 * 16.0 };
    if !t.is_floor() && edge < 7.0 && g.p.st == St::Run {
        inp.up_pressed = true;
    }
    inp
}

fn azulejo_tile() -> Texture2D {
    let n = 64;
    let mut b = PixBuf::new(n, n, rgb(236, 232, 220));
    let blue = rgb(30, 66, 160);
    let light = rgb(90, 130, 200);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 - 31.5) / 31.5, (y as f32 - 31.5) / 31.5);
            let r = (u * u + v * v).sqrt();
            let d = u.abs() + v.abs();
            let corner = ((u.abs() - 1.0).powi(2) + (v.abs() - 1.0).powi(2)).sqrt();
            let p = if (r - 0.55).abs() < 0.06 || (d - 0.95).abs() < 0.05 || (corner - 0.42).abs() < 0.06 {
                blue
            } else if r < 0.2 || corner < 0.25 {
                light
            } else if (u.abs() < 0.04 || v.abs() < 0.04) && r < 0.5 {
                rgb(220, 170, 40)
            } else {
                continue;
            };
            b.put(x, y, p);
        }
    }
    let t = b.to_texture();
    t.set_filter(FilterMode::Linear);
    t
}

struct Fonts {
    serif: Option<Font>,
    bold: Option<Font>,
}

fn text_dim(f: &Option<Font>, s: &str, size: u16) -> TextDimensions {
    measure_text(s, f.as_ref(), size, 1.0)
}

fn text(f: &Option<Font>, s: &str, x: f32, y: f32, size: u16, c: Color) {
    // soft shadow for legibility
    let sh = Color::new(0.0, 0.0, 0.0, c.a * 0.7);
    for (dx, dy) in [(4.0, 4.0), (2.0, 2.0)] {
        draw_text_ex(s, x + dx, y + dy, TextParams { font: f.as_ref(), font_size: size, color: sh, ..Default::default() });
    }
    draw_text_ex(s, x, y, TextParams { font: f.as_ref(), font_size: size, color: c, ..Default::default() });
}

fn text_c(f: &Option<Font>, s: &str, cx: f32, y: f32, size: u16, c: Color) {
    let d = text_dim(f, s, size);
    text(f, s, cx - d.width / 2.0, y, size, c);
}

fn wrap_px(f: &Option<Font>, s: &str, size: u16, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for w in s.split_whitespace() {
        let cand = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
        if text_dim(f, &cand, size).width > max_w && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            line = w.to_string();
        } else {
            line = cand;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn draw_panels(tile: &Texture2D, darken: f32) {
    for (x0, x1) in [(0.0, GX), (GX + GW, W as f32)] {
        let mut y = 0.0;
        while y < H as f32 {
            let mut x = x0;
            while x < x1 {
                let w = (x1 - x).min(128.0);
                draw_texture_ex(tile, x, y, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(128.0, 128.0)),
                    source: Some(Rect::new(0.0, 0.0, 64.0 * w / 128.0, 64.0)),
                    ..Default::default()
                });
                x += 128.0;
            }
            y += 128.0;
        }
        draw_rectangle(x0, 0.0, x1 - x0, H as f32, Color::new(0.02, 0.03, 0.08, darken));
    }
    // gold frame around the game view
    draw_rectangle_lines(GX - 10.0, -10.0, GW + 20.0, GH + 20.0, 8.0, col(rgb(150, 110, 40)));
    draw_rectangle_lines(GX - 4.0, -4.0, GW + 8.0, GH + 8.0, 3.0, col(rgb(232, 190, 80)));
}

fn draw_stripes4k(t: f32) {
    let header = t < super::LOAD_HEADER;
    let (a, b, band) = if header { (rgb(215, 0, 0), rgb(0, 215, 215), 70.0) } else { (rgb(0, 0, 215), rgb(255, 230, 60), 20.0) };
    let mut y = -((t * 3600.0) % (band * 2.0));
    let mut k = 0;
    while y < H as f32 {
        let hgt = if header { band } else { band * rand::gen_range(0.5, 2.5) };
        draw_rectangle(0.0, y, W as f32, hgt + 1.0, col(if k % 2 == 0 { a } else { b }));
        y += hgt;
        k += 1;
    }
}

pub async fn make(out: Option<String>, test_dir: Option<String>, assets: &Assets, pics: &Pics) {
    let fonts = Fonts {
        serif: load_ttf_font("/System/Library/Fonts/Supplemental/Georgia.ttf").await.ok(),
        bold: load_ttf_font("/System/Library/Fonts/Supplemental/Georgia Bold.ttf").await.ok(),
    };
    let tile = azulejo_tile();
    let shots = shots();
    let subs = subtitles();
    let total: f32 = shots.iter().map(|s| s.dur).sum();
    let nframes = (total * FPS) as u32;

    let rt = render_target(PW, PH);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
    cam.render_target = Some(rt.clone());
    let rt4 = render_target(W, H);
    rt4.texture.set_filter(FilterMode::Linear);
    let mut cam4 = Camera2D::from_display_rect(Rect::new(0.0, 0.0, W as f32, H as f32));
    cam4.render_target = Some(rt4.clone());

    let silent = out.as_ref().map(|o| format!("{o}.video.mp4"));
    let mut ff = silent.as_ref().map(|path| {
        Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pixel_format", "rgba", "-video_size", "3840x2160"])
            .args(["-framerate", "30", "-i", "-", "-vf", "vflip", "-c:v", "libx264", "-preset", "fast", "-crf", "17"])
            .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart", path])
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg is required to render the video")
    });
    let test_frames: Vec<u32> = vec![60, 230, 1960, 2070, 2200, 2400];

    let mut cache = RoomCache::default();
    let mut game = Game::new(0);
    let mut sfx_events: Vec<(f32, Sfx)> = Vec::new();
    let list = splash::missions();
    let mut map = MapState { sel: 6, ship: marker_pos(&list[6]) };
    let mut cur_shot = usize::MAX;
    let mut climbed = false;
    let dt = 1.0 / FPS;

    for frame in 0..nframes {
        let t = frame as f32 / FPS;
        // which shot?
        let mut acc = 0.0;
        let mut si = 0;
        for (i, s) in shots.iter().enumerate() {
            if t < acc + s.dur {
                si = i;
                break;
            }
            acc += s.dur;
            si = i;
        }
        let shot = &shots[si];
        let st = t - acc;
        if si != cur_shot {
            cur_shot = si;
            climbed = false;
            if let Kind::Play { mission, room, col, row, dir, .. } = shot.kind {
                game = Game::new(mission);
                cache.clear();
                game.has_sword = true;
                game.p.room = room;
                game.p.x = col as f32 * 16.0 + 8.0;
                game.p.y = game::floor_y(row);
                game.p.facing = dir;
                game.time = 1.0;
                game.msg_t = 0.0;
                game.p.max_hp = 3;
            }
            if let Kind::Title = shot.kind {
                sfx_events.push((t, Sfx::Blip));
            }
            if let Kind::Map = shot.kind {
                map = MapState { sel: list.len() - 1, ship: marker_pos(&list[6]) };
            }
        }

        // ---- the game screen (512x384)
        set_camera(&cam);
        clear_background(BLACK);
        match shot.kind {
            Kind::Company | Kind::End => {}
            Kind::Loading => draw_loading(pics, st * LOAD_TOTAL / (shot.dur - 0.5)),
            Kind::Title => draw_title(pics, st),
            Kind::Map => {
                let target = marker_pos(&list[map.sel]);
                map.ship += (target - map.ship) * (dt * 1.2);
                draw_map(pics, assets, &map, MISSION_COUNT, st, None);
            }
            Kind::Play { dir, climb_at, .. } => {
                let inp = bot(&game, dir, climb_at, &mut climbed, frame);
                game.update(&inp, dt);
                if game.p.alive() {
                    game.p.hp = game.p.max_hp;
                }
                for e in game.events.drain(..) {
                    sfx_events.push((t, e));
                }
                let theme = game.level.rooms[game.p.room].theme;
                if theme.is_ship() {
                    let mut rock = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
                    rock.render_target = Some(rt.clone());
                    let storm = game.level.storm && theme == level::Theme::StormDeck;
                    rock.rotation = if storm { (game.time * 1.3).sin() * 2.4 } else { (game.time * 1.1).sin() * 0.9 };
                    rock.zoom *= if storm { 1.08 } else { 1.035 };
                    set_camera(&rock);
                }
                render::draw_world(&game, assets, &mut cache);
                set_camera(&cam);
                render::draw_weather(&game);
                render::draw_flash(&game);
                render::draw_hud(&game, assets);
            }
        }

        // ---- compose the 4K frame
        set_camera(&cam4);
        clear_background(col(rgb(10, 12, 24)));
        let gold = col(rgb(236, 196, 90));
        let white = Color::new(0.97, 0.96, 0.93, 1.0);
        match shot.kind {
            Kind::Company => {
                draw_panels(&tile, 0.25);
                draw_rectangle(GX, 0.0, GW, H as f32, col(rgb(8, 10, 20)));
                let a = (st / 0.8).min(1.0).min((shot.dur - st) / 0.6);
                let c = Color::new(gold.r, gold.g, gold.b, a.max(0.0));
                let w = Color::new(white.r, white.g, white.b, a.max(0.0));
                text_c(&fonts.bold, "FilMFer", W as f32 / 2.0, 980.0, 260, c);
                text_c(&fonts.serif, "GAME DIVISION", W as f32 / 2.0, 1180.0, 110, w);
                text_c(&fonts.serif, "presents", W as f32 / 2.0, 1420.0, 80, Color::new(0.7, 0.75, 0.85, a.max(0.0)));
            }
            Kind::Loading => {
                draw_stripes4k(st * LOAD_TOTAL / (shot.dur - 0.5));
            }
            Kind::End => {
                draw_panels(&tile, 0.55);
                draw_texture_ex(&pics.color, GX, 0.0, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(GW, GH)),
                    flip_y: false,
                    ..Default::default()
                });
                draw_rectangle(GX, 1380.0, GW, 540.0, Color::new(0.03, 0.03, 0.06, 0.93));
                text_c(&fonts.bold, "PRINCE OF PORTUGAL", W as f32 / 2.0, 1560.0, 150, gold);
                text_c(&fonts.serif, "8 missions  -  from Guimarães to the Castelo dos Mouros", W as f32 / 2.0, 1700.0, 64, white);
                text_c(&fonts.serif, "macOS (Apple Silicon)   |   Windows x64   |   Windows ARM64", W as f32 / 2.0, 1820.0, 60, Color::new(0.7, 0.85, 0.95, 1.0));
                text_c(&fonts.bold, COMPANY, W as f32 / 2.0, 2080.0, 90, gold);
            }
            _ => {
                draw_panels(&tile, 0.55);
            }
        }
        if !matches!(shot.kind, Kind::Company | Kind::End) {
            draw_texture_ex(&rt.texture, GX, 0.0, WHITE, DrawTextureParams {
                dest_size: Some(vec2(GW, GH)),
                flip_y: true,
                ..Default::default()
            });
        }
        // side panels: chapter on the left, studio on the right
        if let Kind::Play { mission, .. } = shot.kind {
            let (m, place, year) = chapter_info(mission);
            draw_rectangle(70.0, 640.0, 500.0, 700.0, Color::new(0.02, 0.03, 0.08, 0.8));
            draw_rectangle_lines(70.0, 640.0, 500.0, 700.0, 4.0, gold);
            text_c(&fonts.serif, m, 320.0, 780.0, 64, white);
            let size = if place.chars().count() > 12 { 46 } else { 70 };
            for (i, l) in wrap_px(&fonts.bold, place, size, 460.0).iter().enumerate() {
                text_c(&fonts.bold, l, 320.0, 920.0 + i as f32 * 80.0, size, gold);
            }
            text_c(&fonts.bold, year, 320.0, 1200.0, 120, white);
        }
        if !matches!(shot.kind, Kind::Company | Kind::End | Kind::Loading) {
            let rx = GX + GW + 320.0;
            draw_rectangle(rx - 250.0, 760.0, 500.0, 460.0, Color::new(0.02, 0.03, 0.08, 0.8));
            draw_rectangle_lines(rx - 250.0, 760.0, 500.0, 460.0, 4.0, gold);
            text_c(&fonts.serif, "PRINCE OF", rx, 870.0, 58, white);
            text_c(&fonts.serif, "PORTUGAL", rx, 940.0, 58, white);
            text_c(&fonts.bold, "FilMFer", rx, 1080.0, 96, gold);
            text_c(&fonts.serif, "GAME DIVISION", rx, 1150.0, 44, white);
        }
        // subtitles
        if let Some((s0, s1, sub)) = subs.iter().find(|(a, b, _)| t >= *a && t < *b) {
            let a = ((t - s0) / 0.35).min(1.0).min((s1 - t) / 0.35).clamp(0.0, 1.0);
            let lines = wrap_px(&fonts.serif, sub, 58, GW - 160.0);
            let band_h = 70.0 * lines.len() as f32 + 60.0;
            let by = if matches!(shot.kind, Kind::Loading) { H as f32 - band_h - 20.0 } else { GH + (H as f32 - GH - band_h).max(0.0) / 2.0 };
            let by = by.min(H as f32 - band_h);
            draw_rectangle(GX, by, GW, band_h, Color::new(0.0, 0.0, 0.0, 0.72 * a));
            for (i, l) in lines.iter().enumerate() {
                text_c(&fonts.serif, l, W as f32 / 2.0, by + 78.0 + i as f32 * 70.0, 58, Color::new(1.0, 0.98, 0.9, a));
            }
        }
        // fades between shots
        let fade = (st / 0.3).min((shot.dur - st) / 0.3).clamp(0.0, 1.0);
        if fade < 1.0 && !matches!(shot.kind, Kind::Loading) {
            draw_rectangle(0.0, 0.0, W as f32, H as f32, Color::new(0.0, 0.0, 0.0, 1.0 - fade));
        }

        // small preview in the window
        set_default_camera();
        clear_background(BLACK);
        let sw = screen_width();
        draw_texture_ex(&rt4.texture, 0.0, 0.0, WHITE, DrawTextureParams {
            dest_size: Some(vec2(sw, sw * 9.0 / 16.0)),
            flip_y: true,
            ..Default::default()
        });
        let _ = (mix(0, 0, 0.0), cola(0, 0.0));
        next_frame().await;

        // ---- read back (draw calls are only executed when the frame ends)
        let img = rt4.texture.get_texture_data();
        if let Some(ff) = ff.as_mut() {
            ff.stdin.as_mut().unwrap().write_all(&img.bytes).expect("ffmpeg pipe");
        }
        if let Some(dir) = &test_dir {
            if test_frames.contains(&frame) {
                let pb = Image { bytes: img.bytes.clone(), width: img.width, height: img.height };
                pb.export_png(&format!("{dir}/frame_{frame:05}.png"));
            }
            if frame > *test_frames.last().unwrap() {
                break;
            }
        }

    }

    // ---- finish: audio, subtitles, mux
    if let (Some(out), Some(mut ff)) = (out, ff) {
        drop(ff.stdin.take());
        ff.wait().expect("ffmpeg");
        let wav = format!("{out}.audio.wav");
        std::fs::write(&wav, sound::soundtrack(total, &sfx_events)).expect("write audio");
        let srt = std::path::Path::new(&out).with_extension("srt");
        let mut s = String::new();
        let ts = |t: f32| {
            let ms = (t * 1000.0) as u32;
            format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
        };
        for (i, (a, b, txt)) in subs.iter().enumerate() {
            s.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, ts(*a), ts(*b), txt));
        }
        std::fs::write(&srt, s).expect("write srt");
        let status = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i", silent.as_ref().unwrap(), "-i", &wav, "-i", srt.to_str().unwrap()])
            .args(["-map", "0:v", "-map", "1:a", "-map", "2:s", "-c:v", "copy", "-c:a", "aac", "-b:a", "192k"])
            .args(["-c:s", "mov_text", "-metadata:s:s:0", "language=eng", "-metadata", &format!("title=Prince of Portugal - {COMPANY}")])
            .args(["-metadata", &format!("artist={COMPANY}"), "-movflags", "+faststart", &out])
            .status()
            .expect("ffmpeg mux");
        if status.success() {
            let _ = std::fs::remove_file(silent.unwrap());
            let _ = std::fs::remove_file(&wav);
        }
    }
}
