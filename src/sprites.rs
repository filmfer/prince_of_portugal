//! Procedurally generated pixel sprites (all original art, built from poses at start-up).
use crate::pix::{c, PixBuf, TRANSP};
use macroquad::prelude::*;

pub const FS: i32 = 48; // frame size (square)
pub const HIPX: f32 = 23.0;
pub const BASE: f32 = 47.0;

// Frame indices
pub const F_IDLE: usize = 0;
pub const F_RUN: usize = 1; // 1..=4
pub const F_JUMP: usize = 5;
pub const F_FALL: usize = 6;
pub const F_CLIMB: usize = 7; // 7..=9
pub const F_CROUCH: usize = 10;
pub const F_GUARD: usize = 11;
pub const F_ATK: usize = 12; // 12..=14
pub const F_BLOCK: usize = 15;
pub const F_HURT: usize = 16;
pub const F_DEAD: usize = 17;
pub const F_STEP: usize = 18; // guard shuffle
pub const F_VICTORY: usize = 19;

#[derive(Clone, Copy)]
pub struct Look {
    pub skin: u8,
    pub beard: u8,
    pub helm: u8,
    pub tunic: u8,
    pub cross: Option<u8>,
    pub mail: u8,
    pub legs: u8,
    pub boots: u8,
    pub crown: bool,
    pub cape: Option<u8>,
    pub scabbard: bool,
}

/// Angles are degrees measured from "straight down", positive = forward (facing right).
#[derive(Clone, Copy)]
pub struct Pose {
    pub lean: f32,
    pub legs: [(f32, f32); 2], // (thigh angle, knee bend) back, front
    pub arms: [(f32, f32); 2], // (upper arm angle, elbow bend) back, front
    pub sword: Option<f32>,
    pub lift: f32,
}

const fn pose(lean: f32, legs: [(f32, f32); 2], arms: [(f32, f32); 2], sword: Option<f32>) -> Pose {
    Pose { lean, legs, arms, sword, lift: 0.0 }
}

fn dir(a: f32) -> (f32, f32) {
    let r = a.to_radians();
    (r.sin(), r.cos())
}

fn dim(col: u8) -> u8 {
    if col >= 8 { col - 8 } else { col }
}

pub fn render_figure(look: &Look, p: &Pose) -> PixBuf {
    let mut b = PixBuf::new(FS, FS, TRANSP);
    let ext = |(a, k): (f32, f32)| 8.0 * dir(a).1 + 8.0 * dir(a - k).1;
    let e = ext(p.legs[0]).max(ext(p.legs[1])).max(3.0);
    let hip = (HIPX, BASE - e - p.lift);
    let (ls, lc) = (p.lean.to_radians().sin(), p.lean.to_radians().cos());
    let neck = (hip.0 + 12.0 * ls, hip.1 - 12.0 * lc);
    let head = (neck.0 + 3.5 * ls, neck.1 - 3.5 * lc);
    let shoulder = (neck.0 - 0.5 * ls, neck.1 + 1.5);

    let draw_leg = |b: &mut PixBuf, (a, k): (f32, f32), col: u8, boot: u8| {
        let d1 = dir(a);
        let knee = (hip.0 + 8.0 * d1.0, hip.1 + 8.0 * d1.1);
        let d2 = dir(a - k);
        let foot = (knee.0 + 8.0 * d2.0, knee.1 + 8.0 * d2.1);
        b.line(hip.0, hip.1, knee.0, knee.1, 3, col);
        b.line(knee.0, knee.1, foot.0, foot.1, 2, col);
        b.line(foot.0 - 1.0, foot.1, foot.0 + 2.0, foot.1, 2, boot);
    };
    let draw_arm = |b: &mut PixBuf, (a, e): (f32, f32), col: u8| -> (f32, f32) {
        let d1 = dir(a);
        let elbow = (shoulder.0 + 6.0 * d1.0, shoulder.1 + 6.0 * d1.1);
        let d2 = dir(a + e);
        let hand = (elbow.0 + 6.0 * d2.0, elbow.1 + 6.0 * d2.1);
        b.line(shoulder.0, shoulder.1, elbow.0, elbow.1, 2, col);
        b.line(elbow.0, elbow.1, hand.0, hand.1, 2, col);
        b.set(hand.0.round() as i32, hand.1.round() as i32, look.skin);
        hand
    };

    // cape behind everything
    if let Some(cc) = look.cape {
        let tail = (hip.0 - 6.0, BASE - 4.0 - p.lift);
        b.line(neck.0 - 2.0, neck.1 + 1.0, tail.0, tail.1, 3, cc);
        b.line(neck.0 - 1.0, neck.1 + 2.0, tail.0 + 2.0, tail.1, 2, cc);
    }
    draw_arm(&mut b, p.arms[0], dim(look.mail));
    draw_leg(&mut b, p.legs[0], dim(look.legs), dim(look.boots));
    draw_leg(&mut b, p.legs[1], look.legs, look.boots);

    // torso + tunic skirt
    b.line(hip.0, hip.1, neck.0, neck.1, 5, look.tunic);
    b.rect(hip.0.round() as i32 - 3, hip.1.round() as i32 - 1, 7, 4, look.tunic);
    if let Some(cr) = look.cross {
        let cx = (hip.0 + neck.0) / 2.0;
        b.line(neck.0 + 0.5 * ls, neck.1 + 2.0, hip.0, hip.1 + 1.0, 1, cr);
        let cy = neck.1 + 4.0;
        b.line(cx - 2.0 + 4.0 * ls, cy, cx + 2.0 + 4.0 * ls, cy, 1, cr);
    }
    // belt
    b.line(hip.0 - 2.0, hip.1 - 1.0, hip.0 + 2.0, hip.1 - 1.0, 1, c::YELLOW);
    if look.scabbard && p.sword.is_none() {
        b.line(hip.0 - 1.0, hip.1, hip.0 - 6.0, hip.1 + 7.0, 1, c::YELLOW);
    }

    // head
    let hx = head.0.round() as i32;
    let hy = head.1.round() as i32;
    b.rect(hx - 2, hy - 2, 5, 5, look.skin);
    b.set(hx + 1, hy - 1, c::BLACK); // eye
    b.rect(hx - 1, hy + 2, 4, 2, look.beard); // beard
    b.set(hx - 2, hy + 1, look.beard);
    if look.crown {
        b.rect(hx - 2, hy - 3, 5, 1, c::B_YELLOW);
        b.set(hx - 2, hy - 4, c::B_YELLOW);
        b.set(hx, hy - 4, c::B_YELLOW);
        b.set(hx + 2, hy - 4, c::B_YELLOW);
        b.rect(hx - 3, hy - 2, 1, 3, look.beard); // hair
    } else {
        // conical nasal helmet
        b.rect(hx - 2, hy - 3, 5, 2, look.helm);
        b.rect(hx - 1, hy - 4, 3, 1, look.helm);
        b.set(hx, hy - 5, look.helm);
        b.rect(hx + 2, hy - 1, 1, 2, look.helm); // nasal guard
        b.rect(hx - 3, hy - 2, 1, 4, look.helm); // neck mail
    }

    // front arm + sword
    let hand = draw_arm(&mut b, p.arms[1], look.mail);
    if let Some(sa) = p.sword {
        let d = dir(sa);
        let tip = (hand.0 + 13.0 * d.0, hand.1 + 13.0 * d.1);
        b.line(hand.0 + 2.0 * d.0, hand.1 + 2.0 * d.1, tip.0, tip.1, 1, c::B_WHITE);
        // cross guard perpendicular to blade
        let (px, py) = (-d.1, d.0);
        let g = (hand.0 + 1.5 * d.0, hand.1 + 1.5 * d.1);
        b.line(g.0 - 2.0 * px, g.1 - 2.0 * py, g.0 + 2.0 * px, g.1 + 2.0 * py, 1, c::B_YELLOW);
        b.set(hand.0.round() as i32, hand.1.round() as i32, c::B_YELLOW);
    }
    b
}

pub fn poses() -> Vec<Pose> {
    let g_legs = [(-22.0, 12.0), (28.0, 24.0)];
    let mut v = vec![
        // 0 idle
        pose(0.0, [(-4.0, 0.0), (5.0, 2.0)], [(-6.0, 8.0), (8.0, 12.0)], None),
        // 1..4 run
        pose(10.0, [(-38.0, 12.0), (32.0, 45.0)], [(35.0, 40.0), (-35.0, 30.0)], None),
        pose(10.0, [(-12.0, 70.0), (16.0, 6.0)], [(12.0, 30.0), (-12.0, 30.0)], None),
        pose(10.0, [(32.0, 45.0), (-38.0, 12.0)], [(-35.0, 30.0), (35.0, 40.0)], None),
        pose(10.0, [(16.0, 6.0), (-12.0, 70.0)], [(-12.0, 30.0), (12.0, 30.0)], None),
        // 5 jump
        Pose { lift: 4.0, ..pose(12.0, [(-45.0, 20.0), (55.0, 80.0)], [(-35.0, 20.0), (130.0, 20.0)], None) },
        // 6 fall
        pose(0.0, [(8.0, 40.0), (30.0, 55.0)], [(150.0, 0.0), (168.0, 0.0)], None),
        // 7..9 climb: hang, pull, kneel
        pose(0.0, [(-2.0, 0.0), (6.0, 12.0)], [(178.0, 0.0), (178.0, 0.0)], None),
        pose(28.0, [(30.0, 60.0), (45.0, 75.0)], [(120.0, 70.0), (120.0, 70.0)], None),
        pose(22.0, [(80.0, 150.0), (60.0, 150.0)], [(30.0, 20.0), (40.0, 20.0)], None),
        // 10 crouch
        pose(16.0, [(60.0, 125.0), (72.0, 135.0)], [(20.0, 30.0), (30.0, 30.0)], None),
        // 11 en garde
        pose(0.0, g_legs, [(-30.0, 60.0), (60.0, 45.0)], Some(125.0)),
        // 12..14 attack: wind-up, lunge, recover
        pose(-6.0, g_legs, [(-40.0, 40.0), (150.0, 30.0)], Some(200.0)),
        pose(12.0, [(-35.0, 8.0), (45.0, 30.0)], [(-50.0, 20.0), (82.0, 0.0)], Some(90.0)),
        pose(4.0, g_legs, [(-35.0, 50.0), (65.0, 25.0)], Some(105.0)),
        // 15 block
        pose(-6.0, g_legs, [(-30.0, 60.0), (120.0, 25.0)], Some(172.0)),
        // 16 hurt
        pose(-22.0, [(-12.0, 10.0), (12.0, 15.0)], [(-45.0, 10.0), (-25.0, 25.0)], None),
        // 17 dead (rotated later)
        pose(0.0, [(-3.0, 0.0), (3.0, 0.0)], [(-10.0, 0.0), (10.0, 0.0)], None),
        // 18 en garde shuffle
        pose(2.0, [(-12.0, 20.0), (18.0, 12.0)], [(-30.0, 60.0), (62.0, 45.0)], Some(122.0)),
        // 19 victory: sword raised
        pose(0.0, [(-8.0, 0.0), (8.0, 0.0)], [(-10.0, 10.0), (172.0, 0.0)], Some(178.0)),
    ];
    v.shrink_to_fit();
    v
}

pub struct CharFrames {
    pub tex: Vec<Texture2D>,
}

impl CharFrames {
    pub fn build(look: &Look) -> Self {
        let tex = poses()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let pb = render_figure(look, p);
                if i == F_DEAD {
                    pb.rotate_ccw_grounded().to_texture()
                } else {
                    pb.to_texture()
                }
            })
            .collect();
        CharFrames { tex }
    }
}

pub fn look_afonso(armed: bool) -> Look {
    Look {
        skin: c::B_WHITE,
        beard: c::YELLOW,
        helm: c::WHITE,
        tunic: c::B_WHITE,
        cross: Some(c::B_BLUE),
        mail: c::WHITE,
        legs: c::B_BLUE,
        boots: c::RED,
        crown: false,
        cape: Some(c::BLUE),
        scabbard: armed,
    }
}

pub fn look_guard() -> Look {
    Look {
        skin: c::B_WHITE,
        beard: c::RED,
        helm: c::WHITE,
        tunic: c::B_RED,
        cross: None,
        mail: c::WHITE,
        legs: c::RED,
        boots: c::YELLOW,
        crown: false,
        cape: None,
        scabbard: false,
    }
}

pub fn look_captain() -> Look {
    Look { tunic: c::B_GREEN, legs: c::GREEN, cape: Some(c::GREEN), cross: Some(c::B_YELLOW), ..look_guard() }
}

pub fn look_count() -> Look {
    Look {
        skin: c::B_WHITE,
        beard: c::B_RED,
        helm: c::B_YELLOW,
        tunic: c::B_MAGENTA,
        cross: Some(c::B_YELLOW),
        mail: c::B_WHITE,
        legs: c::MAGENTA,
        boots: c::B_YELLOW,
        crown: true,
        cape: Some(c::RED),
        scabbard: false,
    }
}

// ---------------------------------------------------------------------------
// Items and props
// ---------------------------------------------------------------------------

fn from_ascii(rows: &[&str], map: impl Fn(char) -> u8) -> PixBuf {
    let h = rows.len() as i32;
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
    let mut b = PixBuf::new(w, h, TRANSP);
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.chars().enumerate() {
            b.set(x as i32, y as i32, map(ch));
        }
    }
    b
}

fn pal(ch: char) -> u8 {
    match ch {
        'W' => c::B_WHITE,
        'w' => c::WHITE,
        'Y' => c::B_YELLOW,
        'y' => c::YELLOW,
        'R' => c::B_RED,
        'r' => c::RED,
        'B' => c::B_BLUE,
        'b' => c::BLUE,
        'G' => c::B_GREEN,
        'g' => c::GREEN,
        'C' => c::B_CYAN,
        'M' => c::B_MAGENTA,
        'K' => c::BLACK,
        _ => TRANSP,
    }
}

pub fn item_sword() -> PixBuf {
    from_ascii(&["   Y            ", "  YYWWWWWWWWWWW ", "   Y            "], pal)
}

pub fn item_key() -> PixBuf {
    from_ascii(&[" YYY      ", "Y   YYYYYY", " YYY   Y Y"], pal)
}

pub fn item_potion(liquid: char) -> PixBuf {
    let l = liquid;
    let rows: Vec<String> = [" WW ", " ww ", "W..W", "WLLW", "WLLW", " WW "]
        .iter()
        .map(|r| r.replace('L', &l.to_string()))
        .collect();
    let refs: Vec<&str> = rows.iter().map(|s| s.as_str()).collect();
    from_ascii(&refs, pal)
}

pub fn item_big_potion() -> PixBuf {
    from_ascii(&["  WW  ", "  ww  ", " W..W ", "WGGGGW", "WGGGGW", "WGGGGW", " WWWW "], pal)
}

/// Afonso's banner: white field with a blue cross, on a pole.
pub fn item_banner(wave: i32) -> PixBuf {
    let mut b = PixBuf::new(16, 30, TRANSP);
    b.rect(1, 0, 1, 30, c::YELLOW);
    b.set(1, 0, c::B_YELLOW);
    for x in 0..12 {
        let off = (((x + wave) as f32 * 0.7).sin() * 1.2).round() as i32;
        for y in 0..10 {
            let col = if x == 5 || x == 6 || y == 4 || y == 5 { c::B_BLUE } else { c::B_WHITE };
            b.set(2 + x, 2 + y + off, col);
        }
    }
    b
}

/// Portuguese caravel with lateen sails bearing the cross of the Order of Christ.
pub fn caravel() -> PixBuf {
    from_ascii(
        &[
            "        R                ",
            "        y    W           ",
            "       Wy    WW          ",
            "      WWy    WWW         ",
            "     WWRy   WWRWW        ",
            "    WWRRRy  WRRRW        ",
            "   WWWWRWy WWWRWWW       ",
            "  WWWWWRWy WWWWWWWW      ",
            " WWWWWWWWy WWWWWWWWW     ",
            "         y    y          ",
            "rr       y    y      rr  ",
            " yyyyyyyyyyyyyyyyyyyyyy  ",
            "  yYyYyYyYyYyYyYyYyYyy   ",
            "   yyyyyyyyyyyyyyyyyy    ",
        ],
        pal,
    )
}

pub struct Props {
    pub sword: Texture2D,
    pub key: Texture2D,
    pub potion: Texture2D,
    pub big_potion: Texture2D,
    pub banner: Vec<Texture2D>,
    pub caravel: Texture2D,
}

impl Props {
    pub fn build() -> Self {
        Props {
            sword: item_sword().to_texture(),
            key: item_key().to_texture(),
            potion: item_potion('R').to_texture(),
            big_potion: item_big_potion().to_texture(),
            banner: (0..8).map(|w| item_banner(w).to_texture()).collect(),
            caravel: caravel().to_texture(),
        }
    }
}
