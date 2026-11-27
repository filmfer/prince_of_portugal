//! Drawing of rooms, actors, items and the status bar (virtual 256x192 screen).
use crate::game::*;
use crate::level::*;
use crate::pix::{c, hash, rect, txt, txt_c, zx};
use crate::sprites::*;
use macroquad::prelude::*;

pub struct Assets {
    pub afonso: CharFrames,
    pub afonso_armed: CharFrames,
    pub guard: CharFrames,
    pub captain: CharFrames,
    pub count: CharFrames,
    pub props: Props,
}

impl Assets {
    pub fn build() -> Self {
        Assets {
            afonso: CharFrames::build(&look_afonso(false)),
            afonso_armed: CharFrames::build(&look_afonso(true)),
            guard: CharFrames::build(&look_guard()),
            captain: CharFrames::build(&look_captain()),
            count: CharFrames::build(&look_count()),
            props: Props::build(),
        }
    }
}

struct Pal {
    bg: u8,
    brick: u8,
    top: u8,
    slab: u8,
}

fn pal(theme: Theme) -> Pal {
    match theme {
        Theme::Dungeon => Pal { bg: c::BLUE, brick: c::B_BLUE, top: c::B_CYAN, slab: c::BLUE },
        Theme::Hall => Pal { bg: c::RED, brick: c::YELLOW, top: c::B_YELLOW, slab: c::RED },
        Theme::Rampart => Pal { bg: c::BLACK, brick: c::WHITE, top: c::B_WHITE, slab: c::WHITE },
        Theme::Keep => Pal { bg: c::MAGENTA, brick: c::B_MAGENTA, top: c::B_YELLOW, slab: c::MAGENTA },
    }
}

/// A block of masonry with mortar lines.
fn bricks(x: f32, y: f32, w: f32, h: f32, col: u8) {
    rect(x, y, w, h, col);
    let mut row = 0;
    let mut yy = y;
    while yy < y + h {
        rect(x, yy, w, 1.0, c::BLACK);
        let off = if row % 2 == 0 { 0.0 } else { 4.0 };
        let mut xx = x + off;
        while xx < x + w {
            rect(xx, yy, 1.0, 6.0f32.min(y + h - yy), c::BLACK);
            xx += 8.0;
        }
        yy += 6.0;
        row += 1;
    }
}

fn draw_background(room: &Room, ri: usize, r: usize, cidx: usize, time: f32) {
    let p = pal(room.theme);
    let x = cidx as f32 * 16.0;
    let y = r as f32 * ROW_H;
    if room.theme == Theme::Rampart {
        // night sky with stars; merlons along the battlement line of the row below
        let h = hash(ri as i32 * 100 + cidx as i32, r as i32);
        if h % 3 == 0 {
            let sx = x + (h >> 4) as f32 % 16.0;
            let sy = y + (h >> 9) as f32 % 44.0;
            let tw = ((time * 2.0 + (h % 7) as f32).sin() > 0.7) as u8;
            rect(sx, sy, 1.0, 1.0, if tw == 1 { c::B_WHITE } else { c::WHITE });
        }
        if ri == 8 && r == 0 && cidx == 12 {
            // moon
            draw_circle(x + 8.0, y + 16.0, 7.0, zx(c::B_YELLOW));
            draw_circle(x + 11.0, y + 14.0, 6.0, zx(c::BLACK));
        }
        return;
    }
    // sparse back-wall stones
    let h = hash(ri as i32 * 37 + cidx as i32, r as i32 * 11);
    for k in 0..2 {
        let hh = h >> (k * 8);
        if hh % 3 != 0 {
            let bx = x + (hh % 12) as f32;
            let by = y + 4.0 + ((hh >> 4) % 36) as f32;
            rect(bx, by, 5.0, 1.0, p.bg);
            rect(bx, by + 3.0, 5.0, 1.0, p.bg);
            rect(bx, by, 1.0, 4.0, p.bg);
        }
    }
}

fn draw_slab(x: f32, fy: f32, p: &Pal) {
    rect(x, fy, 16.0, 8.0, p.slab);
    rect(x, fy, 16.0, 1.0, p.top);
    rect(x + 3.0, fy + 3.0, 1.0, 5.0, c::BLACK);
    rect(x + 11.0, fy + 4.0, 1.0, 4.0, c::BLACK);
    rect(x, fy + 7.0, 16.0, 1.0, c::BLACK);
}

pub fn draw_room(level: &Level, ri: usize, time: f32) {
    let room = &level.rooms[ri];
    let p = pal(room.theme);
    for r in 0..3 {
        for cidx in 0..16 {
            draw_background(room, ri, r, cidx, time);
        }
    }
    for r in 0..3usize {
        for cidx in 0..16usize {
            let t = room.tiles[r][cidx];
            let x = cidx as f32 * 16.0;
            let y = r as f32 * ROW_H;
            let fy = floor_y(r as i32);
            match t {
                Tile::Empty => {}
                Tile::Wall => bricks(x, y, 16.0, ROW_H, p.brick),
                Tile::Window => {
                    rect(x + 4.0, y + 12.0, 8.0, 22.0, p.brick);
                    rect(x + 5.0, y + 14.0, 6.0, 19.0, c::BLACK);
                    draw_slab(x, fy, &p);
                }
                Tile::Pillar => {
                    rect(x + 4.0, y + 2.0, 8.0, 46.0, p.brick);
                    rect(x + 6.0, y + 2.0, 1.0, 46.0, p.top);
                    rect(x + 3.0, y + 2.0, 10.0, 3.0, p.top);
                    rect(x + 3.0, y + 44.0, 10.0, 4.0, p.top);
                    draw_slab(x, fy, &p);
                }
                Tile::Torch => {
                    rect(x + 7.0, y + 20.0, 2.0, 8.0, c::YELLOW);
                    rect(x + 5.0, y + 20.0, 6.0, 2.0, c::YELLOW);
                    let fl = ((time * 12.0 + cidx as f32 * 1.7).sin() * 1.5) as i32 as f32;
                    rect(x + 6.0, y + 13.0 + fl.abs(), 4.0, 7.0 - fl.abs(), c::B_RED);
                    rect(x + 7.0 + fl * 0.5, y + 11.0 + fl.abs(), 2.0, 6.0, c::B_YELLOW);
                    draw_slab(x, fy, &p);
                }
                Tile::Floor => draw_slab(x, fy, &p),
                Tile::Spikes => {
                    draw_slab(x, fy, &p);
                    for k in 0..3 {
                        let sx = x + 2.0 + k as f32 * 5.0;
                        rect(sx + 1.0, fy - 6.0, 1.0, 6.0, c::B_WHITE);
                        rect(sx, fy - 3.0, 3.0, 3.0, c::WHITE);
                    }
                }
                Tile::Loose => {
                    let lt = room.loose_t[r][cidx];
                    let j = if lt > 0.0 { ((lt * 60.0).sin() * 1.5).round() } else { 0.0 };
                    rect(x + 1.0, fy + j, 14.0, 6.0, p.slab);
                    rect(x + 1.0, fy + j, 14.0, 1.0, p.top);
                    rect(x + 7.0, fy + 1.0 + j, 1.0, 5.0, c::BLACK);
                }
                Tile::Plate => {
                    draw_slab(x, fy, &p);
                    let pressed = room.open[r][cidx] > 0.5;
                    let h = if pressed { 1.0 } else { 2.0 };
                    rect(x + 3.0, fy - h, 10.0, h, c::B_WHITE);
                }
                Tile::Gate | Tile::Locked => {
                    draw_slab(x, fy, &p);
                    let open = room.open[r][cidx];
                    let lift = open * 40.0;
                    let col = if t == Tile::Locked { c::B_YELLOW } else { c::B_CYAN };
                    let top = y + 2.0;
                    let bottom = fy - lift;
                    rect(x + 3.0, top, 10.0, 2.0, col);
                    if bottom > top + 2.0 {
                        for k in 0..3 {
                            rect(x + 4.0 + k as f32 * 4.0, top, 1.0, bottom - top, col);
                        }
                        let mut yy = bottom - 3.0;
                        while yy > top + 3.0 {
                            rect(x + 3.0, yy, 10.0, 1.0, col);
                            yy -= 9.0;
                        }
                        if t == Tile::Locked && open < 0.1 {
                            rect(x + 6.0, fy - 22.0, 5.0, 6.0, c::YELLOW);
                            rect(x + 8.0, fy - 20.0, 1.0, 2.0, c::BLACK);
                        }
                    }
                }
                Tile::Door => {
                    draw_slab(x, fy, &p);
                    // big arched castle gate spanning beyond the cell
                    let dx = x - 6.0;
                    let dy = fy - 40.0;
                    rect(dx - 2.0, dy - 2.0, 32.0, 42.0, p.top);
                    rect(dx, dy, 28.0, 40.0, c::BLACK);
                    draw_circle(dx + 14.0, dy + 2.0, 14.0, zx(p.top));
                    draw_circle(dx + 14.0, dy + 2.0, 12.0, zx(c::BLACK));
                    rect(dx, dy + 2.0, 28.0, 38.0, c::BLACK);
                    for k in 0..4 {
                        rect(dx + 2.0 + k as f32 * 7.0, dy - 6.0, 5.0, 46.0, c::RED);
                        rect(dx + 2.0 + k as f32 * 7.0, dy - 6.0, 1.0, 46.0, c::B_RED);
                    }
                    rect(dx, dy + 8.0, 28.0, 2.0, c::YELLOW);
                    rect(dx, dy + 30.0, 28.0, 2.0, c::YELLOW);
                    // clear above the arch
                    rect(dx - 2.0, dy - 14.0, 32.0, 8.0, c::BLACK);
                    draw_circle(dx + 14.0, dy + 2.0, 13.0, Color::new(0.0, 0.0, 0.0, 0.0));
                }
            }
        }
    }
}

pub fn draw_items(level: &Level, room: usize, a: &Assets, time: f32) {
    for it in level.items.iter().filter(|i| !i.taken && i.room == room) {
        let cx = it.col as f32 * 16.0 + 8.0;
        let fy = floor_y(it.row);
        let bob = ((time * 3.0).sin() * 1.0).round();
        let (tex, w, h) = match it.kind {
            ItemKind::Sword => (&a.props.sword, 16.0, 3.0),
            ItemKind::Key => (&a.props.key, 10.0, 3.0),
            ItemKind::Potion => (&a.props.potion, 4.0, 6.0),
            ItemKind::LifePotion => (&a.props.big_potion, 6.0, 7.0),
            ItemKind::Banner => {
                let f = ((time * 8.0) as usize) % a.props.banner.len();
                (&a.props.banner[f], 16.0, 30.0)
            }
        };
        let y = if it.kind == ItemKind::Banner { fy - h } else { fy - h - 1.0 + bob.min(0.0) };
        draw_texture(tex, (cx - w / 2.0).floor(), y.floor(), WHITE);
        if matches!(it.kind, ItemKind::Potion | ItemKind::LifePotion) && ((time * 4.0) as i32) % 2 == 0 {
            rect(cx, fy - h - 3.0, 1.0, 1.0, c::B_WHITE);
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
    let tex = &frames.tex[idx];
    let flip = a.facing < 0.0;
    let x = if flip { a.x - (FS as f32 - 1.0 - HIPX) } else { a.x - HIPX };
    let y = a.y - FS as f32;
    draw_texture_ex(tex, x.round(), y.round(), tint, DrawTextureParams { flip_x: flip, ..Default::default() });
}

fn shield(x: f32, y: f32, full: bool, field: u8, cross: u8) {
    if full {
        rect(x, y, 7.0, 6.0, field);
        rect(x + 1.0, y + 6.0, 5.0, 1.0, field);
        rect(x + 2.0, y + 7.0, 3.0, 1.0, field);
        rect(x + 3.0, y, 1.0, 7.0, cross);
        rect(x, y + 2.0, 7.0, 1.0, cross);
    } else {
        rect(x, y, 7.0, 1.0, field);
        rect(x, y, 1.0, 6.0, field);
        rect(x + 6.0, y, 1.0, 6.0, field);
        rect(x + 1.0, y + 6.0, 1.0, 1.0, field);
        rect(x + 5.0, y + 6.0, 1.0, 1.0, field);
        rect(x + 2.0, y + 7.0, 3.0, 1.0, field);
    }
}

pub fn draw_game(g: &Game, a: &Assets) {
    let room = g.p.room;
    draw_room(&g.level, room, g.time);
    draw_items(&g.level, room, a, g.time);

    for e in g.enemies.iter().filter(|e| e.room == room) {
        let frames = match e.kind {
            Some(EnemyKind::Count) => &a.count,
            Some(EnemyKind::Captain) => &a.captain,
            _ => &a.guard,
        };
        let mut idx = frame_index(e);
        if e.st == St::Idle {
            idx = F_GUARD;
        }
        let tint = if e.st == St::Hurt && ((e.t * 30.0) as i32) % 2 == 0 { zx(c::B_RED) } else { WHITE };
        draw_actor(e, frames, idx, tint);
    }

    if g.p.st != St::Exit || g.end_t < 0.6 {
        let frames = if g.has_sword { &a.afonso_armed } else { &a.afonso };
        let mut idx = frame_index(&g.p);
        if g.p.st == St::Exit {
            idx = F_VICTORY;
        }
        let tint = if g.p.st == St::Hurt && ((g.p.t * 30.0) as i32) % 2 == 0 { zx(c::B_RED) } else { WHITE };
        // Afonso has no sword drawn until he recovers it
        let idx = if !g.has_sword && matches!(idx, F_GUARD | F_ATK..=F_BLOCK | F_STEP) { F_IDLE } else { idx };
        draw_actor(&g.p, frames, idx, tint);
    }

    for d in g.debris.iter().filter(|d| d.room == room) {
        rect(d.x - 6.0, d.y - 2.0, 12.0, 4.0, c::WHITE);
        rect(d.x - 3.0, d.y - 4.0, 4.0, 2.0, c::WHITE);
    }

    draw_hud(g);
}

fn draw_hud(g: &Game) {
    rect(0.0, ROOM_H, 256.0, 24.0, c::BLACK);
    rect(0.0, ROOM_H, 256.0, 1.0, c::BLUE);
    for i in 0..g.p.max_hp {
        shield(2.0 + i as f32 * 9.0, ROOM_H + 3.0, i < g.p.hp, c::B_WHITE, c::B_BLUE);
    }
    if let Some(fi) = g.foe {
        let e = &g.enemies[fi];
        for i in 0..e.max_hp {
            let x = 247.0 - i as f32 * 9.0;
            shield(x, ROOM_H + 3.0, i < e.hp, c::B_RED, c::B_YELLOW);
        }
    }
    let line1 = if g.msg_t > 0.0 { g.msg.as_str() } else { g.level.rooms[g.p.room].name };
    let col = if g.msg_t > 0.0 { c::B_YELLOW } else { c::B_CYAN };
    // keep clear of the life shields on both sides
    let left = 4.0 + g.p.max_hp as f32 * 9.0;
    let right = if g.foe.is_some() { 252.0 - g.enemies[g.foe.unwrap()].max_hp as f32 * 9.0 } else { 252.0 };
    let max_chars = ((right - left) / 6.0) as usize;
    let s: String = line1.chars().take(max_chars).collect();
    let w = s.chars().count() as f32 * 6.0;
    txt(&s, (left + (right - left - w) / 2.0).floor(), ROOM_H + 4.0, 1.0, col);
    let secs = g.time as i32;
    let time = format!("{:02}:{:02}", secs / 60, secs % 60);
    txt(&format!("> {}", g.objective()), 2.0, ROOM_H + 14.0, 1.0, c::WHITE);
    txt(&time, 256.0 - 31.0, ROOM_H + 14.0, 1.0, c::B_GREEN);
}

pub fn draw_tasks(g: &Game) {
    rect(16.0, 30.0, 224.0, 110.0, c::BLACK);
    rect(16.0, 30.0, 224.0, 1.0, c::B_YELLOW);
    rect(16.0, 139.0, 224.0, 1.0, c::B_YELLOW);
    txt_c("MISSION 1 - GUIMARÃES 1128", 38.0, 1.0, c::B_YELLOW);
    for (i, t) in g.tasks().iter().enumerate() {
        let y = 56.0 + i as f32 * 14.0;
        txt(if t.done { "[X]" } else { "[ ]" }, 24.0, y, 1.0, if t.done { c::B_GREEN } else { c::WHITE });
        txt(t.text, 46.0, y, 1.0, if t.done { c::GREEN } else { c::B_WHITE });
    }
    txt_c("TAB: BACK TO THE GAME", 128.0, 1.0, c::B_CYAN);
}
