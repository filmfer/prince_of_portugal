//! Live drawing: cached room pictures plus animated tiles, items, actors, effects and the HUD.
use crate::game::*;
use crate::level::*;
use crate::paint::{self, CH, CW, SLAB};
use crate::pix::{c, cola, col, draw_phys, mix, prect, prect_a, rgb, shade, text_w, txt, txt_c, Rgb};
use crate::sprites::*;
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct Assets {
    pub afonso: CharFrames,
    pub afonso_armed: CharFrames,
    pub enemies: HashMap<(u8, u8), CharFrames>,
    pub templar: CharFrames,
    pub padeira: CharFrames,
    pub crusader: CharFrames,
    pub props: Props,
}

fn fkey(f: Faction, k: EnemyKind) -> (u8, u8) {
    (f as u8, k as u8)
}

impl Assets {
    pub fn build() -> Self {
        let mut enemies = HashMap::new();
        for f in FACTIONS {
            for k in [EnemyKind::Guard, EnemyKind::Captain, EnemyKind::Boss] {
                enemies.insert(fkey(f, k), CharFrames::build(&enemy_look(f, k)));
            }
        }
        Assets {
            afonso: CharFrames::build(&look_afonso(false)),
            afonso_armed: CharFrames::build(&look_afonso(true)),
            enemies,
            templar: CharFrames::build(&look_templar()),
            padeira: CharFrames::build(&look_padeira()),
            crusader: CharFrames::build(&look_crusader()),
            props: Props::build(),
        }
    }
    pub fn enemy(&self, f: Faction, k: EnemyKind) -> &CharFrames {
        &self.enemies[&fkey(f, k)]
    }
}

/// Room pictures, repainted only when a room's tiles change.
#[derive(Default)]
pub struct RoomCache {
    map: HashMap<(usize, usize), (u32, Texture2D)>,
}

impl RoomCache {
    pub fn get(&mut self, g: &Game, ri: usize) -> Texture2D {
        let v = g.level.rooms[ri].version;
        let key = (g.mission, ri);
        if let Some((ver, t)) = self.map.get(&key) {
            if *ver == v {
                return t.clone();
            }
        }
        let t = paint::paint_room(&g.level, ri).to_texture();
        self.map.insert(key, (v, t.clone()));
        t
    }
    pub fn clear(&mut self) {
        self.map.clear();
    }
}

fn glow(x: f32, y: f32, r: f32, c: Rgb, strength: f32) {
    let n = 14;
    for i in 0..n {
        let k = 1.0 - i as f32 / n as f32;
        draw_circle(x, y, r * k.max(0.08), cola(c, 0.018 * strength));
    }
}

fn flame(x: f32, y: f32, t: f32, seed: f32, size: f32) {
    let f1 = (t * 13.0 + seed).sin();
    let f2 = (t * 21.0 + seed * 1.7).sin();
    let h = size * (1.0 + 0.15 * f1);
    draw_ellipse(x + f2 * 0.4, y - h * 0.45, size * 0.42, h * 0.62, 0.0, col(rgb(220, 60, 20)));
    draw_ellipse(x + f2 * 0.3, y - h * 0.38, size * 0.30, h * 0.48, 0.0, col(rgb(255, 150, 30)));
    draw_ellipse(x + f1 * 0.2, y - h * 0.30, size * 0.18, h * 0.32, 0.0, col(rgb(255, 230, 110)));
    draw_circle(x, y - h * 0.18, size * 0.09, col(c::B_WHITE));
}

fn draw_dynamic_tiles(g: &Game, ri: usize, time: f32) {
    let room = &g.level.rooms[ri];
    let m = paint::mat(room.theme);
    let exit_open = g.exit_open();
    for r in 0..3 {
        for cidx in 0..16 {
            let t = room.tiles[r][cidx];
            let (x0, y0) = ((cidx as i32 * CW) as f32, (r as i32 * CH) as f32);
            let fy = y0 + SLAB as f32;
            let (lx, ly) = (x0 * 0.5, y0 * 0.5);
            match t {
                Tile::Torch => {
                    let seed = cidx as f32 * 1.7 + r as f32;
                    if room.theme.is_ship() {
                        let a = 0.75 + 0.25 * (time * 9.0 + seed).sin();
                        glow(lx + 8.0, ly + 20.0, 34.0, rgb(255, 190, 90), a);
                        draw_circle(lx + 8.0, ly + 20.0, 2.2, cola(rgb(255, 240, 180), a));
                    } else {
                        glow(lx + 8.0, ly + 12.0, 44.0, rgb(255, 160, 60), 1.0 + 0.15 * (time * 7.0 + seed).sin());
                        flame(lx + 8.0, ly + 16.0, time, seed, 6.0);
                    }
                }
                Tile::Gate | Tile::Locked => {
                    let open = room.open[r][cidx];
                    let lift = open * 80.0;
                    let bottom = fy - lift;
                    let top = y0 + 4.0;
                    let (iron, hi) = if t == Tile::Locked { (rgb(120, 86, 30), rgb(220, 170, 70)) } else { (rgb(52, 54, 62), rgb(150, 156, 170)) };
                    prect(x0 + 2.0, top - 2.0, 28.0, 4.0, shade(iron, 0.8));
                    if bottom > top + 4.0 {
                        for k in 0..4 {
                            let bx = x0 + 4.0 + k as f32 * 7.0;
                            prect(bx, top, 3.0, bottom - top, iron);
                            prect(bx, top, 1.0, bottom - top, hi);
                            prect(bx, bottom - 3.0, 3.0, 3.0, hi);
                        }
                        let mut yy = bottom - 8.0;
                        while yy > top + 6.0 {
                            prect(x0 + 2.0, yy, 28.0, 3.0, iron);
                            prect(x0 + 2.0, yy, 28.0, 1.0, hi);
                            yy -= 18.0;
                        }
                        if t == Tile::Locked && open < 0.1 {
                            prect(x0 + 9.0, fy - 46.0, 14.0, 14.0, c::GOLD_DK);
                            prect(x0 + 10.0, fy - 45.0, 12.0, 12.0, c::GOLD);
                            prect(x0 + 15.0, fy - 42.0, 3.0, 5.0, c::INK);
                            prect(x0 + 14.0, fy - 43.0, 5.0, 2.0, c::INK);
                        }
                    }
                }
                Tile::Plate => {
                    let pressed = room.open[r][cidx] > 0.5;
                    let h = if pressed { 1.0 } else { 3.0 };
                    prect(x0 + 6.0, fy - h, 20.0, h, shade(m.top, 1.1));
                    prect(x0 + 6.0, fy - h, 20.0, 1.0, c::B_WHITE);
                }
                Tile::Loose => {
                    let lt = room.loose_t[r][cidx];
                    let j = if lt > 0.0 { ((lt * 70.0).sin() * 2.0).round() } else { 0.0 };
                    prect(x0 + 1.0, fy + j, 30.0, 5.0, m.top);
                    prect(x0 + 1.0, fy + 5.0 + j, 30.0, 8.0, m.face[1]);
                    prect(x0 + 1.0, fy + 12.0 + j, 30.0, 1.0, m.mortar);
                    prect(x0 + 14.0, fy + 1.0 + j, 1.0, 11.0, m.mortar);
                    prect(x0 + 15.0, fy + 3.0 + j, 1.0, 4.0, m.mortar);
                }
                Tile::Oven => {
                    let seed = cidx as f32;
                    glow(lx + 8.0, ly + 42.0, 40.0, rgb(255, 130, 40), 1.2 + 0.2 * (time * 6.0).sin());
                    for k in 0..3 {
                        flame(lx + 4.0 + k as f32 * 4.0, ly + 48.0, time, seed + k as f32 * 2.1, 5.0);
                    }
                }
                Tile::Door if exit_open => {
                    let a = 0.25 + 0.12 * (time * 3.0).sin();
                    glow(lx + 8.0, ly + 30.0, 40.0, rgb(255, 220, 120), 1.5);
                    prect_a(x0 - 12.0, fy - 64.0, 56.0, 64.0, rgb(255, 230, 150), a);
                }
                _ => {}
            }
        }
    }
    // animated sea glints on deck
    if room.theme.is_deck() {
        for k in 0..14 {
            let x = ((k as f32 * 37.0 + time * 9.0 * (1.0 + (k % 3) as f32)) % 256.0 + 256.0) % 256.0;
            let y = 2.0 * 56.0 + 22.0 + (k % 4) as f32 * 3.0;
            draw_rectangle(x, y, 4.0 + (k % 3) as f32 * 2.0, 0.5, cola(c::B_WHITE, 0.6));
        }
    }
}

fn item_tex(a: &Assets, k: ItemKind, time: f32) -> &Texture2D {
    match k {
        ItemKind::Sword => &a.props.sword,
        ItemKind::Key => &a.props.key,
        ItemKind::Potion => &a.props.potion,
        ItemKind::LifePotion => &a.props.big_potion,
        ItemKind::Astrolabe => &a.props.astrolabe,
        ItemKind::Chart => &a.props.chart,
        ItemKind::Seal => &a.props.seal,
        ItemKind::Compass => &a.props.compass,
        ItemKind::Padrao => &a.props.padrao,
        ItemKind::Relic => &a.props.relic,
        ItemKind::Standard => &a.props.standard[((time * 10.0) as usize) % a.props.standard.len()],
        ItemKind::Banner => &a.props.banner[((time * 10.0) as usize) % a.props.banner.len()],
    }
}

fn draw_items(g: &Game, room: usize, a: &Assets, time: f32) {
    for it in g.level.items.iter().filter(|i| !i.taken && i.room == room) {
        let cx = it.col as f32 * 16.0 + 8.0;
        let fy = floor_y(it.row);
        let tex = item_tex(a, it.kind, time);
        let (w, h) = (tex.width() / 2.0, tex.height() / 2.0);
        let flag = matches!(it.kind, ItemKind::Banner | ItemKind::Standard | ItemKind::Padrao);
        let special = !matches!(it.kind, ItemKind::Potion | ItemKind::LifePotion | ItemKind::Banner);
        let bob = if flag { 0.0 } else { ((time * 3.0 + cx).sin() * 1.0).min(0.0) };
        if special {
            glow(cx, fy - h / 2.0, 14.0, rgb(255, 230, 140), 0.8 + 0.3 * (time * 4.0).sin());
        }
        draw_ellipse(cx, fy - 0.5, w * 0.45, 1.2, 0.0, cola(c::BLACK, 0.35));
        draw_phys(tex, cx - w / 2.0, fy - h + bob, false, WHITE);
        if matches!(it.kind, ItemKind::Potion | ItemKind::LifePotion) {
            let k = (time * 2.0 + cx) % 1.0;
            draw_circle(cx + (time * 5.0).sin(), fy - h - 2.0 - k * 4.0, 0.6, cola(c::B_WHITE, 1.0 - k));
        }
    }
}

pub fn frame_index(a: &Actor) -> usize {
    match a.st {
        St::Idle | St::Exit => F_IDLE,
        St::Run => F_RUN + ((a.anim * 11.0) as usize % 4),
        St::Step => F_RUN + ((a.anim * 5.0) as usize % 4),
        St::Jump => F_JUMP,
        St::Fall => F_FALL,
        St::Climb => {
            if a.t < 0.3 {
                F_CLIMB
            } else if a.t < 0.6 {
                F_CLIMB + 1
            } else {
                F_CLIMB + 2
            }
        }
        St::Crouch => F_CROUCH,
        St::Guard => {
            if a.moving && ((a.anim * 6.0) as usize) % 2 == 1 {
                F_STEP
            } else {
                F_GUARD
            }
        }
        St::Attack => {
            if a.t < 0.1 {
                F_ATK
            } else if a.t < 0.24 {
                F_ATK + 1
            } else {
                F_ATK + 2
            }
        }
        St::Block => F_BLOCK,
        St::Hurt => F_HURT,
        St::Dead => F_DEAD,
    }
}

pub fn draw_actor(a: &Actor, frames: &CharFrames, idx: usize, tint: Color) {
    draw_actor_scaled(a, frames, idx, tint, 1.0);
}

pub fn draw_actor_scaled(a: &Actor, frames: &CharFrames, idx: usize, tint: Color, s: f32) {
    let tex = &frames.tex[idx];
    let flip = a.facing < 0.0;
    if a.grounded() || a.st == St::Dead {
        draw_ellipse(a.x, a.y - 0.3, 9.0 * s, 1.6 * s, 0.0, cola(c::BLACK, 0.35));
    }
    let hx = if flip { (FS as f32 - 1.0 - HIPX) / 2.0 } else { HIPX / 2.0 };
    if s == 1.0 {
        draw_phys(tex, a.x - hx, a.y - FS as f32 / 2.0, flip, tint);
    } else {
        let size = FS as f32 / 2.0 * s;
        draw_texture_ex(tex, (a.x - hx * s).round(), (a.y - size).round(), tint, DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            flip_x: flip,
            ..Default::default()
        });
    }
}

/// Everything inside the room view (logical 256x168).
pub fn draw_world(g: &Game, a: &Assets, cache: &mut RoomCache) {
    let room = g.p.room;
    let t = g.time;
    let tex = cache.get(g, room);
    draw_phys(&tex, 0.0, 0.0, false, WHITE);
    draw_dynamic_tiles(g, room, t);
    draw_items(g, room, a, t);

    let faction = g.level.faction;
    for e in g.enemies.iter().filter(|e| e.room == room) {
        let frames = a.enemy(faction, e.kind.unwrap_or(EnemyKind::Guard));
        let mut idx = frame_index(e);
        if e.st == St::Idle {
            idx = F_GUARD;
        }
        let tint = if e.st == St::Hurt && ((e.t * 30.0) as i32) % 2 == 0 { Color::new(1.0, 0.55, 0.55, 1.0) } else { WHITE };
        let tint = if e.st == St::Dead { Color::new(0.75, 0.75, 0.8, (1.6 - e.t * 0.4).clamp(0.45, 1.0)) } else { tint };
        let s = if e.kind == Some(EnemyKind::Boss) { g.level.boss_scale } else { 1.0 };
        draw_actor_scaled(e, frames, idx, tint, s);
    }
    for (i, al) in g.allies.iter().enumerate().filter(|(_, al)| al.room == room) {
        let frames = match g.ally_kinds[i] {
            AllyKind::Templar => &a.templar,
            AllyKind::Padeira => &a.padeira,
            AllyKind::Crusader => &a.crusader,
        };
        let idx = if al.st == St::Idle { F_IDLE } else { frame_index(al) };
        draw_actor(al, frames, idx, WHITE);
    }

    if g.p.st != St::Exit || g.end_t < 1.0 {
        let frames = if g.has_sword { &a.afonso_armed } else { &a.afonso };
        let mut idx = frame_index(&g.p);
        if g.p.st == St::Exit {
            idx = F_VICTORY;
        }
        if !g.has_sword && matches!(idx, F_GUARD | F_ATK..=F_BLOCK | F_STEP) {
            idx = F_IDLE;
        }
        let mut tint = if g.p.st == St::Hurt && ((g.p.t * 30.0) as i32) % 2 == 0 { Color::new(1.0, 0.5, 0.5, 1.0) } else { WHITE };
        if g.p.st == St::Exit {
            tint.a = (1.0 - g.end_t).clamp(0.0, 1.0);
        }
        draw_actor(&g.p, frames, idx, tint);
    }

    let m = paint::mat(g.level.rooms[room].theme);
    for d in g.debris.iter().filter(|d| d.room == room) {
        draw_rectangle(d.x - 7.0, d.y - 2.0, 14.0, 2.5, col(m.top));
        draw_rectangle(d.x - 7.0, d.y + 0.5, 14.0, 3.0, col(m.face[1]));
    }
    for s in g.sparks.iter().filter(|s| s.room == room) {
        let a = (s.life * 4.0).min(1.0);
        let cc = if s.hot { mix(rgb(255, 200, 60), c::B_WHITE, a) } else { rgb(200, 190, 170) };
        draw_rectangle(s.x, s.y, 1.0, 1.0, cola(cc, a));
    }
}

pub fn draw_weather(g: &Game) {
    if !g.level.storm {
        return;
    }
    let th = g.level.rooms[g.p.room].theme;
    if th == Theme::StormDeck {
        let t = g.time;
        let slant = 0.35 + g.wind * 0.25;
        for k in 0..140 {
            let speed = 260.0 + (k % 7) as f32 * 30.0;
            let x0 = (k as f32 * 53.3) % 300.0 - 20.0;
            let y = (k as f32 * 37.7 + t * speed) % 190.0 - 10.0;
            let x = (x0 + y * slant + t * 30.0 * g.wind) % 290.0 - 10.0;
            draw_line(x, y, x + 6.0 * slant, y + 6.0, 0.5, cola(rgb(180, 200, 220), 0.45));
        }
    } else {
        // water dripping through the planks of the hold
        for k in 0..12 {
            let x = (k as f32 * 41.0 + 13.0) % 256.0;
            let y = (g.time * 90.0 + k as f32 * 31.0) % 168.0;
            draw_rectangle(x, y, 0.5, 2.0, cola(rgb(140, 180, 220), 0.6));
        }
    }
    if g.lightning > 0.0 {
        let a = g.lightning * if th == Theme::StormDeck { 0.75 } else { 0.25 };
        draw_rectangle(0.0, 0.0, 256.0, 168.0, cola(rgb(220, 230, 255), a));
        if th == Theme::StormDeck && g.lightning > 0.7 {
            let mut x = 60.0 + (g.next_bolt_x() % 140.0);
            let mut y = 0.0;
            while y < 90.0 {
                let nx = x + macroquad::rand::gen_range(-8.0, 8.0);
                let ny = y + macroquad::rand::gen_range(6.0, 14.0);
                draw_line(x, y, nx, ny, 1.0, col(c::B_WHITE));
                x = nx;
                y = ny;
            }
        }
    }
}

pub fn draw_flash(g: &Game) {
    if g.flash > 0.0 {
        draw_rectangle(0.0, 0.0, 256.0, 168.0, cola(g.flash_col, g.flash * 0.9));
    }
}

pub fn draw_hud(g: &Game, a: &Assets) {
    let y0 = ROOM_H;
    for i in 0..24 {
        let k = i as f32 / 24.0;
        draw_rectangle(0.0, y0 + i as f32, 256.0, 1.0, col(mix(rgb(40, 30, 26), rgb(14, 10, 12), k)));
    }
    draw_rectangle(0.0, y0, 256.0, 1.0, col(c::GOLD_DK));
    draw_rectangle(0.0, y0 + 1.0, 256.0, 0.5, col(c::GOLD));
    for i in 0..g.p.max_hp {
        let t = if i < g.p.hp { &a.props.shield_full } else { &a.props.shield_empty };
        draw_phys(t, 2.0 + i as f32 * 9.0, y0 + 2.5, false, WHITE);
    }
    let mut right = 254.0;
    if let Some(fi) = g.foe {
        let e = &g.enemies[fi];
        for i in 0..e.max_hp {
            let t = if i < e.hp { &a.props.foe_full } else { &a.props.foe_empty };
            draw_phys(t, 246.0 - i as f32 * 9.0, y0 + 2.5, false, WHITE);
        }
        right = 244.0 - e.max_hp as f32 * 9.0 + 8.0;
    }
    let left = 4.0 + g.p.max_hp as f32 * 9.0;
    let (line, colr) = if g.msg_t > 0.0 { (g.msg.as_str(), c::B_YELLOW) } else { (g.level.rooms[g.p.room].name, rgb(150, 220, 230)) };
    let max_chars = ((right - left) / 6.0) as usize;
    let s: String = line.chars().take(max_chars).collect();
    let w = text_w(&s, 1.0);
    txt(&s, (left + (right - left - w) / 2.0).floor(), y0 + 4.5, 1.0, colr);

    let secs = g.time as i32;
    txt(&format!("{:02}:{:02}", secs / 60, secs % 60), 225.0, y0 + 14.5, 1.0, rgb(140, 230, 140));
    let obj: String = g.objective().chars().take(35).collect();
    txt(">", 3.0, y0 + 14.5, 1.0, c::GOLD);
    txt(&obj, 10.0, y0 + 14.5, 1.0, rgb(230, 226, 214));
}

pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color::new(0.04, 0.03, 0.05, 0.88));
    draw_rectangle_lines(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 1.0, col(c::GOLD_DK));
    draw_rectangle_lines(x, y, w, h, 0.5, col(c::GOLD));
}

pub fn draw_tasks(g: &Game) {
    panel(16.0, 26.0, 224.0, 120.0);
    txt_c(&format!("MISSION {} - {}", g.mission + 1, g.level.title), 34.0, 1.0, c::B_YELLOW);
    txt_c(g.level.subtitle, 45.0, 1.0, rgb(150, 220, 230));
    for (i, t) in g.tasks().iter().enumerate() {
        let y = 60.0 + i as f32 * 13.0;
        draw_rectangle_lines(24.0, y - 1.0, 8.0, 8.0, 1.0, col(c::GOLD));
        if t.done {
            draw_line(25.5, y + 3.0, 27.5, y + 5.5, 1.2, col(c::B_GREEN));
            draw_line(27.5, y + 5.5, 31.0, y + 0.5, 1.2, col(c::B_GREEN));
        }
        txt(t.text, 38.0, y, 1.0, if t.done { rgb(120, 200, 120) } else { c::B_WHITE });
    }
    txt_c("TAB: BACK TO THE GAME", 134.0, 1.0, rgb(150, 220, 230));
}
