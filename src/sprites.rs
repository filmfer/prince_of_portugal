//! Procedurally generated, shaded pixel sprites (all original art), built at 2x detail.
use crate::level::{EnemyKind, Faction};
use crate::pix::{c, mix, rgb, shade, PixBuf, Rgb, TRANSP};
use macroquad::prelude::*;

/// Frame size in physical pixels (drawn as 48x48 logical).
pub const FS: i32 = 96;
/// Hip x in physical pixels, and the bottom row (feet).
pub const HIPX: f32 = 46.0;
pub const BASE: f32 = 95.0;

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
pub const F_STEP: usize = 18;
pub const F_VICTORY: usize = 19;

const OUTLINE: Rgb = rgb(18, 12, 22);

#[derive(Clone, Copy)]
pub enum Head {
    Helm,
    Crown,
    Turban(Rgb),
    Bandana(Rgb),
    Bald,
    Scarf(Rgb),
    Kettle,
    GreatHelm(Option<Rgb>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Weapon {
    Sword,
    Shovel,
}

#[derive(Clone, Copy)]
pub enum Sleeve {
    Mail,
    Cloth(Rgb),
    Bare,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub skin: Rgb,
    pub hair: Rgb,
    pub beard: bool,
    pub head: Head,
    pub tunic: Rgb,
    pub trim: Option<Rgb>,
    pub cross: Option<Rgb>,
    pub stripes: Option<Rgb>,
    pub sleeve: Sleeve,
    pub legs: Rgb,
    pub legs_mail: bool,
    pub boots: Rgb,
    pub cape: Option<Rgb>,
    pub belt: Rgb,
    pub scabbard: bool,
    pub earring: bool,
    pub dress: bool,
    pub apron: Option<Rgb>,
    pub weapon: Weapon,
}

/// Angles in degrees from "straight down", positive = forward (facing right).
#[derive(Clone, Copy)]
pub struct Pose {
    pub lean: f32,
    pub legs: [(f32, f32); 2],
    pub arms: [(f32, f32); 2],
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

fn mail(x: i32, y: i32) -> Rgb {
    let ring = (x + (y / 2) % 2) % 2 == 0;
    if y % 3 == 0 {
        c::STEEL_DK
    } else if ring {
        c::STEEL
    } else {
        shade(c::STEEL, 0.78)
    }
}

pub fn render_figure(look: &Look, p: &Pose) -> PixBuf {
    let mut b = PixBuf::new(FS, FS, TRANSP);
    let (thigh, shin) = (17.0, 16.0);
    let ext = |(a, k): (f32, f32)| thigh * dir(a).1 + shin * dir(a - k).1;
    let e = ext(p.legs[0]).max(ext(p.legs[1])).max(6.0);
    let lift = p.lift * 2.0;
    let hip = (HIPX, BASE - 2.0 - e - lift);
    let (ls, lc) = (p.lean.to_radians().sin(), p.lean.to_radians().cos());
    let neck = (hip.0 + 24.0 * ls, hip.1 - 24.0 * lc);
    let head = (neck.0 + 7.0 * ls, neck.1 - 7.0 * lc);
    let shoulder = (neck.0 - 1.0 * ls, neck.1 + 3.0);

    let sleeve_mat = |dark: bool| -> Box<dyn Fn(i32, i32) -> Rgb> {
        let f = if dark { 0.72 } else { 1.0 };
        match look.sleeve {
            Sleeve::Mail => Box::new(move |x, y| shade(mail(x, y), f)),
            Sleeve::Cloth(cc) => Box::new(move |_, _| shade(cc, f)),
            Sleeve::Bare => {
                let s = look.skin;
                Box::new(move |_, _| shade(s, f))
            }
        }
    };

    let draw_leg = |b: &mut PixBuf, (a, k): (f32, f32), dark: bool| {
        let f = if dark { 0.7 } else { 1.0 };
        let d1 = dir(a);
        let knee = (hip.0 + thigh * d1.0, hip.1 + thigh * d1.1);
        let d2 = dir(a - k);
        let foot = (knee.0 + shin * d2.0, knee.1 + shin * d2.1);
        let legs = look.legs;
        let lm = look.legs_mail;
        let leg_mat = move |x: i32, y: i32| if lm { shade(mail(x, y), f) } else { shade(legs, f) };
        b.line_with(hip.0, hip.1, knee.0, knee.1, 6.0, &leg_mat);
        let mid = (knee.0 + (foot.0 - knee.0) * 0.45, knee.1 + (foot.1 - knee.1) * 0.45);
        b.line_with(knee.0, knee.1, mid.0, mid.1, 5.0, &leg_mat);
        let boot = shade(look.boots, f);
        b.line(mid.0, mid.1, foot.0, foot.1, 5.0, boot);
        b.line(foot.0 - 2.0, foot.1, foot.0 + 5.0, foot.1, 3.0, boot);
        b.set(foot.0.round() as i32 + 5, foot.1.round() as i32, shade(boot, 0.7));
    };
    let draw_arm = |b: &mut PixBuf, (a, el): (f32, f32), dark: bool| -> (f32, f32) {
        let d1 = dir(a);
        let elbow = (shoulder.0 + 12.0 * d1.0, shoulder.1 + 12.0 * d1.1);
        let d2 = dir(a + el);
        let hand = (elbow.0 + 11.0 * d2.0, elbow.1 + 11.0 * d2.1);
        let m = sleeve_mat(dark);
        b.line_with(shoulder.0, shoulder.1, elbow.0, elbow.1, 5.0, &*m);
        b.line_with(elbow.0, elbow.1, hand.0, hand.1, 4.0, &*m);
        b.circle(hand.0, hand.1, 2.0, shade(look.skin, if dark { 0.75 } else { 1.0 }));
        hand
    };

    // ---- cape behind everything
    if let Some(cc) = look.cape {
        let top = (neck.0 - 3.0, neck.1 + 2.0);
        let mut k = 0.0;
        while k <= 12.0 {
            let tail = (hip.0 - 16.0 + k - lift * 0.3, BASE - 8.0 - lift);
            b.line_with(top.0, top.1, tail.0, tail.1, 3.0, &|x, _| {
                if (x % 5) == 0 { shade(cc, 0.75) } else { cc }
            });
            k += 2.0;
        }
    }

    draw_arm(&mut b, p.arms[0], true);
    draw_leg(&mut b, p.legs[0], true);
    draw_leg(&mut b, p.legs[1], false);

    // ---- torso (surcoat over mail)
    let stripes = look.stripes;
    let tunic = look.tunic;
    let torso_mat = move |_x: i32, y: i32| match stripes {
        Some(s) if (y / 3) % 2 == 0 => s,
        _ => tunic,
    };
    b.line_with(hip.0, hip.1, neck.0, neck.1, 11.0, &torso_mat);
    // skirt, flared
    let hx = hip.0.round() as i32;
    let hy = hip.1.round() as i32;
    for row in 0..11 {
        let half = 6 + row / 3;
        let y = hy - 2 + row;
        let fold = |x: i32| if (x - hx).rem_euclid(4) == 0 { shade(tunic, 0.82) } else { torso_mat(x, y) };
        for x in hx - half..=hx + half {
            let col = if row >= 9 { look.trim.unwrap_or(fold(x)) } else { fold(x) };
            b.set(x, y, col);
        }
    }
    if look.dress {
        let bottom = (BASE - 3.0 - lift) as i32;
        let rows = (bottom - hy).max(4);
        for row in 0..rows {
            let half = 7 + row * 6 / rows;
            let y = hy + row;
            for x in hx - half..=hx + half {
                let fold = (x - hx + row / 6).rem_euclid(5) == 0;
                let mut cc = if fold { shade(tunic, 0.8) } else { tunic };
                if let Some(ap) = look.apron {
                    if x >= hx - 1 && x <= hx + half - 1 && row < rows - 3 {
                        cc = if fold { shade(ap, 0.88) } else { ap };
                    }
                }
                if row >= rows - 2 {
                    cc = look.trim.unwrap_or(cc);
                }
                b.set(x, y, cc);
            }
        }
        if let Some(ap) = look.apron {
            b.rect(hx - 1, (neck.1 + 5.0) as i32, 6, hy - (neck.1 + 5.0) as i32, ap);
        }
    }
    if let Some(cr) = look.cross {
        let cx = (hip.0 + neck.0) / 2.0;
        b.line(neck.0 + 1.0 * ls, neck.1 + 4.0, hip.0, hip.1 + 6.0, 2.5, cr);
        let cy = neck.1 + 9.0;
        let sx = cx + 8.0 * ls;
        b.line(sx - 5.0, cy, sx + 5.0, cy, 2.5, cr);
    }
    if let Some(t) = look.trim {
        b.line(neck.0 - 4.0, neck.1 + 1.0, neck.0 + 4.0, neck.1 + 1.0, 2.0, t);
    }
    // belt + buckle
    b.line(hip.0 - 6.0, hip.1 - 2.0, hip.0 + 6.0, hip.1 - 2.0, 2.0, look.belt);
    b.rect(hx + 2, hy - 3, 2, 2, c::GOLD);
    if look.scabbard && p.sword.is_none() {
        b.line(hip.0 - 2.0, hip.1, hip.0 - 13.0, hip.1 + 15.0, 3.0, c::LEATHER);
        b.line(hip.0 - 12.0, hip.1 + 14.0, hip.0 - 14.0, hip.1 + 16.0, 3.0, c::GOLD);
        b.line(hip.0 + 0.0, hip.1 - 3.0, hip.0 + 2.0, hip.1 - 6.0, 2.0, c::GOLD);
    }

    // ---- head
    let (hxi, hyi) = (head.0.round() as i32, head.1.round() as i32);
    let (hxf, hyf) = (hxi as f32, hyi as f32);
    b.circle(hxf, hyf, 5.5, look.skin);
    b.rect(hxi - 2, hyi + 4, 4, 3, shade(look.skin, 0.85)); // neck
    b.set(hxi + 6, hyi, shade(look.skin, 0.8)); // nose
    b.set(hxi + 6, hyi + 1, shade(look.skin, 0.8));
    b.set(hxi - 1, hyi, shade(look.skin, 0.75)); // ear
    b.set(hxi - 1, hyi + 1, shade(look.skin, 0.75));
    b.set(hxi + 2, hyi - 1, c::B_WHITE); // eye
    b.set(hxi + 3, hyi - 1, c::INK);
    b.rect(hxi + 1, hyi - 3, 3, 1, shade(look.hair, 0.9)); // brow
    b.set(hxi + 4, hyi + 3, shade(look.skin, 0.6)); // mouth
    if look.beard {
        for yy in 1..=7 {
            for xx in -3..=5 {
                let inside = (xx * xx + yy * yy) as f32 <= 36.0 || (yy >= 5 && (0..=4).contains(&xx));
                if inside && yy >= 2 && !(xx == 4 && yy == 3) {
                    b.set(hxi + xx, hyi + yy, if (xx + yy) % 3 == 0 { shade(look.hair, 0.8) } else { look.hair });
                }
            }
        }
        b.set(hxi + 4, hyi + 3, shade(look.skin, 0.6));
    }
    match look.head {
        Head::Helm => {
            for yy in -9..=-1 {
                for xx in -6i32..=6 {
                    let r = (xx * xx + yy * yy) as f32;
                    let cone = yy <= -5 && (xx.abs() as f32) <= (9 + yy) as f32 * 1.2;
                    if (r <= 38.0 && yy <= -1) || cone {
                        let lit = xx < 0 && yy < -4;
                        b.set(hxi + xx, hyi + yy, if lit { c::STEEL_HI } else if xx > 3 { c::STEEL_DK } else { c::STEEL });
                    }
                }
            }
            b.rect(hxi - 6, hyi - 1, 13, 1, c::STEEL_DK); // rim
            b.rect(hxi + 5, hyi - 1, 2, 5, c::STEEL); // nasal guard
            b.rect_with(hxi - 7, hyi - 1, 5, 9, mail); // aventail
        }
        Head::Crown => {
            for yy in -6..=-2 {
                for xx in -6..=5 {
                    if (xx * xx + yy * yy) as f32 <= 36.0 {
                        b.set(hxi + xx, hyi + yy, look.hair);
                    }
                }
            }
            b.rect(hxi - 6, hyi - 6, 12, 3, c::GOLD);
            for k in [-6, -1, 4] {
                b.rect(hxi + k, hyi - 9, 2, 3, c::GOLD);
                b.set(hxi + k, hyi - 10, c::B_YELLOW);
            }
            b.set(hxi - 1, hyi - 5, c::B_RED);
            b.rect(hxi - 7, hyi - 3, 2, 8, look.hair);
        }
        Head::Turban(tc) => {
            b.ellipse(hxf - 1.0, hyf - 4.5, 7.5, 5.0, tc);
            for k in 0..4 {
                let y = hyi - 8 + k * 2;
                b.line((hxi - 7) as f32, y as f32 + 1.0, (hxi + 5) as f32, y as f32 - 1.0, 1.0, shade(tc, 0.75));
            }
            b.rect(hxi - 8, hyi - 2, 3, 6, shade(tc, 0.85));
            b.set(hxi + 1, hyi - 10, c::GOLD);
        }
        Head::Bandana(bc) => {
            for yy in -6..=-2 {
                for xx in -6..=6 {
                    if (xx * xx + yy * yy) as f32 <= 38.0 {
                        b.set(hxi + xx, hyi + yy, if (xx + yy) % 4 == 0 { c::B_WHITE } else { bc });
                    }
                }
            }
            b.line((hxi - 6) as f32, (hyi - 2) as f32, (hxi - 10) as f32, (hyi + 5) as f32, 2.0, bc);
            b.line((hxi - 6) as f32, (hyi - 2) as f32, (hxi - 8) as f32, (hyi + 6) as f32, 2.0, shade(bc, 0.7));
        }
        Head::Scarf(sc) => {
            for yy in -7..=1 {
                for xx in -7..=5 {
                    if (xx * xx + yy * yy) as f32 <= 44.0 && !(xx >= 1 && yy >= -2) {
                        b.set(hxi + xx, hyi + yy, if (xx - yy) % 4 == 0 { shade(sc, 0.8) } else { sc });
                    }
                }
            }
            b.rect(hxi - 8, hyi - 2, 4, 9, sc);
            b.rect(hxi + 1, hyi - 5, 4, 1, look.hair);
        }
        Head::Kettle => {
            for yy in -8..=-3 {
                for xx in -5..=5 {
                    if (xx * xx + (yy + 3) * (yy + 3)) as f32 <= 28.0 {
                        b.set(hxi + xx, hyi + yy, if xx < -1 { c::STEEL_HI } else { c::STEEL });
                    }
                }
            }
            b.rect(hxi - 9, hyi - 3, 18, 2, c::STEEL_DK);
            b.rect(hxi - 9, hyi - 3, 18, 1, c::STEEL);
        }
        Head::GreatHelm(plume) => {
            for yy in -8..=6 {
                for xx in -6i32..=6 {
                    let round = yy < -6 && xx.abs() > 4;
                    if !round {
                        b.set(hxi + xx, hyi + yy, if xx < -2 { c::STEEL_HI } else if xx > 3 { c::STEEL_DK } else { c::STEEL });
                    }
                }
            }
            b.rect(hxi - 1, hyi - 2, 8, 2, c::INK);
            b.rect(hxi + 4, hyi, 1, 6, c::STEEL_DK);
            b.set(hxi + 2, hyi + 3, c::INK);
            b.set(hxi + 5, hyi + 3, c::INK);
            if let Some(pc) = plume {
                b.ellipse(hxf - 2.0, hyf - 11.0, 5.0, 3.0, pc);
                b.line(hxf - 3.0, hyf - 11.0, hxf - 11.0, hyf - 6.0, 2.0, shade(pc, 0.8));
            }
        }
        Head::Bald => {
            b.set(hxi - 2, hyi - 4, mix(look.skin, c::B_WHITE, 0.5));
            b.set(hxi - 1, hyi - 5, mix(look.skin, c::B_WHITE, 0.5));
            b.rect(hxi - 5, hyi - 1, 2, 4, look.hair);
        }
    }
    if look.earring {
        b.set(hxi - 1, hyi + 3, c::GOLD);
        b.set(hxi - 1, hyi + 4, c::B_YELLOW);
    }

    // ---- front arm + sword
    let hand = draw_arm(&mut b, p.arms[1], false);
    if let (Some(sa), Weapon::Shovel) = (p.sword, look.weapon) {
        let d = dir(sa);
        let (px, py) = (-d.1, d.0);
        let tail = (hand.0 - 8.0 * d.0, hand.1 - 8.0 * d.1);
        let tip = (hand.0 + 26.0 * d.0, hand.1 + 26.0 * d.1);
        b.line(tail.0, tail.1, tip.0, tip.1, 2.0, rgb(150, 104, 60));
        for k in 0..11 {
            let c0 = (tip.0 + k as f32 * d.0, tip.1 + k as f32 * d.1);
            let half = if k > 8 { 3.0 } else { 4.0 };
            b.line(c0.0 - half * px, c0.1 - half * py, c0.0 + half * px, c0.1 + half * py, 1.0, rgb(196, 156, 104));
        }
        b.circle(hand.0, hand.1, 2.0, look.skin);
    } else if let Some(sa) = p.sword {
        let d = dir(sa);
        let (px, py) = (-d.1, d.0);
        let base = (hand.0 + 3.0 * d.0, hand.1 + 3.0 * d.1);
        let tip = (hand.0 + 30.0 * d.0, hand.1 + 30.0 * d.1);
        b.line(base.0, base.1, tip.0, tip.1, 2.5, c::STEEL);
        b.line(base.0 + px * 0.6, base.1 + py * 0.6, tip.0, tip.1, 1.0, c::STEEL_HI);
        let g = (hand.0 + 2.5 * d.0, hand.1 + 2.5 * d.1);
        b.line(g.0 - 5.0 * px, g.1 - 5.0 * py, g.0 + 5.0 * px, g.1 + 5.0 * py, 2.0, c::GOLD);
        b.line(hand.0, hand.1, hand.0 - 3.0 * d.0, hand.1 - 3.0 * d.1, 2.0, c::LEATHER);
        b.circle(hand.0 - 4.0 * d.0, hand.1 - 4.0 * d.1, 1.5, c::GOLD);
        b.circle(hand.0, hand.1, 2.0, look.skin);
    }

    b.light(1.16, 0.74);
    b.outline(OUTLINE);
    b
}

pub fn poses() -> Vec<Pose> {
    let g_legs = [(-22.0, 12.0), (28.0, 24.0)];
    vec![
        pose(0.0, [(-4.0, 0.0), (5.0, 2.0)], [(-6.0, 8.0), (8.0, 12.0)], None),
        pose(10.0, [(-38.0, 12.0), (32.0, 45.0)], [(35.0, 40.0), (-35.0, 30.0)], None),
        pose(10.0, [(-12.0, 70.0), (16.0, 6.0)], [(12.0, 30.0), (-12.0, 30.0)], None),
        pose(10.0, [(32.0, 45.0), (-38.0, 12.0)], [(-35.0, 30.0), (35.0, 40.0)], None),
        pose(10.0, [(16.0, 6.0), (-12.0, 70.0)], [(-12.0, 30.0), (12.0, 30.0)], None),
        Pose { lift: 4.0, ..pose(12.0, [(-45.0, 20.0), (55.0, 80.0)], [(-35.0, 20.0), (130.0, 20.0)], None) },
        pose(0.0, [(8.0, 40.0), (30.0, 55.0)], [(150.0, 0.0), (168.0, 0.0)], None),
        pose(0.0, [(-2.0, 0.0), (6.0, 12.0)], [(178.0, 0.0), (178.0, 0.0)], None),
        pose(28.0, [(30.0, 60.0), (45.0, 75.0)], [(120.0, 70.0), (120.0, 70.0)], None),
        pose(22.0, [(80.0, 150.0), (60.0, 150.0)], [(30.0, 20.0), (40.0, 20.0)], None),
        pose(16.0, [(60.0, 125.0), (72.0, 135.0)], [(20.0, 30.0), (30.0, 30.0)], None),
        pose(0.0, g_legs, [(-30.0, 60.0), (60.0, 45.0)], Some(125.0)),
        pose(-6.0, g_legs, [(-40.0, 40.0), (150.0, 30.0)], Some(200.0)),
        pose(12.0, [(-35.0, 8.0), (45.0, 30.0)], [(-50.0, 20.0), (82.0, 0.0)], Some(90.0)),
        pose(4.0, g_legs, [(-35.0, 50.0), (65.0, 25.0)], Some(105.0)),
        pose(-6.0, g_legs, [(-30.0, 60.0), (120.0, 25.0)], Some(172.0)),
        pose(-22.0, [(-12.0, 10.0), (12.0, 15.0)], [(-45.0, 10.0), (-25.0, 25.0)], None),
        pose(0.0, [(-3.0, 0.0), (3.0, 0.0)], [(-10.0, 0.0), (10.0, 0.0)], None),
        pose(2.0, [(-12.0, 20.0), (18.0, 12.0)], [(-30.0, 60.0), (62.0, 45.0)], Some(122.0)),
        pose(0.0, [(-8.0, 0.0), (8.0, 0.0)], [(-10.0, 10.0), (172.0, 0.0)], Some(178.0)),
    ]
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

// ---------------------------------------------------------------------------
// Looks
// ---------------------------------------------------------------------------

pub fn look_afonso(armed: bool) -> Look {
    Look {
        skin: c::SKIN,
        hair: rgb(112, 64, 30),
        beard: true,
        head: Head::Helm,
        tunic: rgb(242, 240, 232),
        trim: None,
        cross: Some(c::AZUL),
        stripes: None,
        sleeve: Sleeve::Mail,
        legs: c::STEEL,
        legs_mail: true,
        boots: c::LEATHER,
        cape: Some(rgb(36, 62, 150)),
        belt: c::BROWN_DK,
        scabbard: armed,
        earring: false,
        dress: false,
        apron: None,
        weapon: Weapon::Sword,
    }
}

fn base_soldier() -> Look {
    Look {
        skin: c::SKIN,
        hair: rgb(80, 50, 30),
        beard: true,
        head: Head::Helm,
        tunic: c::CRIMSON,
        trim: Some(c::GOLD),
        cross: None,
        stripes: None,
        sleeve: Sleeve::Mail,
        legs: rgb(96, 50, 36),
        legs_mail: false,
        boots: c::BROWN,
        cape: None,
        belt: c::BROWN_DK,
        scabbard: false,
        earring: false,
        dress: false,
        apron: None,
        weapon: Weapon::Sword,
    }
}

/// A Knight Templar: white mantle with the red cross.
pub fn look_templar() -> Look {
    Look {
        tunic: rgb(244, 242, 234),
        trim: None,
        cross: Some(rgb(200, 20, 30)),
        cape: Some(rgb(230, 228, 220)),
        hair: rgb(90, 80, 70),
        legs_mail: true,
        ..base_soldier()
    }
}

/// A crusader from the northern fleet: white surcoat, red cross, kettle helmet.
pub fn look_crusader() -> Look {
    Look {
        head: Head::Kettle,
        tunic: rgb(240, 238, 228),
        trim: None,
        cross: Some(rgb(200, 24, 30)),
        hair: rgb(170, 120, 60),
        legs: rgb(80, 70, 60),
        ..base_soldier()
    }
}

/// Brites de Almeida, the baker of Aljubarrota, with her bread shovel.
pub fn look_padeira() -> Look {
    Look {
        skin: c::SKIN,
        hair: rgb(96, 56, 30),
        beard: false,
        head: Head::Scarf(rgb(200, 40, 40)),
        tunic: rgb(70, 60, 90),
        trim: Some(rgb(200, 40, 40)),
        sleeve: Sleeve::Cloth(rgb(240, 236, 224)),
        legs: rgb(70, 60, 90),
        boots: c::BROWN_DK,
        dress: true,
        apron: Some(rgb(244, 240, 230)),
        weapon: Weapon::Shovel,
        ..base_soldier()
    }
}

pub fn enemy_look(f: Faction, k: EnemyKind) -> Look {
    let b = base_soldier();
    match (f, k) {
        (Faction::Galicia, EnemyKind::Guard) => b,
        (Faction::Galicia, EnemyKind::Captain) => {
            Look { tunic: rgb(40, 110, 60), cape: Some(rgb(28, 76, 40)), hair: rgb(150, 90, 40), ..b }
        }
        (Faction::Galicia, EnemyKind::Boss) => Look {
            head: Head::Crown,
            tunic: c::PURPLE,
            cape: Some(c::CRIMSON),
            hair: rgb(60, 38, 26),
            legs_mail: true,
            ..b
        },
        (Faction::Lisbon, EnemyKind::Guard) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(rgb(236, 230, 214)),
            tunic: c::TEAL,
            trim: Some(rgb(220, 200, 140)),
            legs: rgb(214, 204, 176),
            hair: rgb(40, 30, 24),
            ..b
        },
        (Faction::Lisbon, EnemyKind::Captain) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(rgb(210, 170, 70)),
            tunic: c::NAVY,
            cape: Some(rgb(120, 30, 40)),
            legs: rgb(60, 50, 80),
            hair: rgb(40, 30, 24),
            ..b
        },
        (Faction::Lisbon, EnemyKind::Boss) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(c::B_WHITE),
            tunic: c::CRIMSON,
            cape: Some(rgb(20, 96, 64)),
            legs: rgb(200, 190, 160),
            legs_mail: true,
            hair: rgb(30, 24, 20),
            ..b
        },
        (Faction::Mutineers, EnemyKind::Guard) => Look {
            head: Head::Bandana(c::B_RED),
            tunic: rgb(236, 232, 220),
            stripes: Some(c::NAVY),
            trim: None,
            sleeve: Sleeve::Bare,
            legs: rgb(70, 70, 100),
            boots: c::BROWN_DK,
            hair: rgb(140, 90, 40),
            ..b
        },
        (Faction::Mutineers, EnemyKind::Captain) => Look {
            head: Head::Bandana(rgb(40, 40, 44)),
            tunic: c::LEATHER,
            trim: Some(c::GOLD_DK),
            sleeve: Sleeve::Cloth(rgb(210, 200, 176)),
            legs: rgb(50, 50, 70),
            earring: true,
            ..b
        },
        (Faction::Mutineers, EnemyKind::Boss) => Look {
            head: Head::Bald,
            hair: rgb(30, 26, 24),
            tunic: rgb(96, 62, 34),
            trim: Some(c::GOLD),
            sleeve: Sleeve::Bare,
            legs: rgb(40, 40, 60),
            cape: Some(rgb(44, 34, 34)),
            earring: true,
            ..b
        },
        (Faction::Ceuta, EnemyKind::Guard) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(rgb(60, 90, 170)),
            tunic: rgb(232, 226, 210),
            trim: Some(rgb(60, 90, 170)),
            sleeve: Sleeve::Cloth(rgb(232, 226, 210)),
            legs: rgb(232, 226, 210),
            boots: c::LEATHER,
            hair: rgb(30, 24, 20),
            ..b
        },
        (Faction::Ceuta, EnemyKind::Captain) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(c::B_WHITE),
            tunic: rgb(140, 30, 40),
            hair: rgb(30, 24, 20),
            ..b
        },
        (Faction::Almohad, EnemyKind::Guard) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(rgb(44, 40, 46)),
            tunic: rgb(36, 50, 110),
            trim: Some(rgb(230, 226, 214)),
            legs: rgb(220, 214, 196),
            hair: rgb(30, 24, 20),
            ..b
        },
        (Faction::Almohad, EnemyKind::Captain) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(c::B_WHITE),
            tunic: rgb(28, 26, 32),
            trim: Some(c::GOLD),
            cape: Some(rgb(120, 20, 30)),
            hair: rgb(30, 24, 20),
            ..b
        },
        (Faction::Almohad, EnemyKind::Boss) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(c::GOLD),
            tunic: rgb(24, 22, 28),
            trim: Some(c::GOLD),
            cape: Some(rgb(20, 30, 90)),
            legs_mail: true,
            hair: rgb(200, 200, 200),
            ..b
        },
        (Faction::Castile, EnemyKind::Guard) => Look {
            head: Head::Kettle,
            tunic: c::CRIMSON,
            trim: Some(c::GOLD),
            legs: rgb(120, 40, 40),
            ..b
        },
        (Faction::Castile, EnemyKind::Captain) => Look {
            head: Head::GreatHelm(None),
            tunic: rgb(214, 170, 40),
            trim: Some(c::CRIMSON),
            legs_mail: true,
            ..b
        },
        (Faction::Castile, EnemyKind::Boss) => Look {
            head: Head::GreatHelm(Some(c::B_RED)),
            tunic: c::CRIMSON,
            trim: Some(c::GOLD),
            cross: Some(c::GOLD),
            cape: Some(c::PURPLE),
            legs_mail: true,
            ..b
        },
        (Faction::Phantoms, EnemyKind::Guard) => Look {
            skin: rgb(150, 200, 190),
            head: Head::Bandana(rgb(40, 80, 90)),
            tunic: rgb(70, 100, 110),
            stripes: Some(rgb(40, 62, 72)),
            trim: None,
            sleeve: Sleeve::Bare,
            legs: rgb(40, 56, 66),
            boots: rgb(30, 40, 46),
            hair: rgb(60, 110, 90),
            ..b
        },
        (Faction::Phantoms, EnemyKind::Captain) => Look {
            skin: rgb(150, 200, 190),
            head: Head::Bald,
            hair: rgb(50, 120, 80),
            tunic: rgb(40, 64, 56),
            trim: Some(rgb(120, 160, 140)),
            sleeve: Sleeve::Bare,
            cape: Some(rgb(20, 50, 60)),
            legs: rgb(30, 50, 56),
            ..b
        },
        (Faction::Phantoms, EnemyKind::Boss) => Look {
            skin: rgb(112, 132, 122),
            head: Head::Bald,
            hair: rgb(36, 60, 50),
            tunic: rgb(48, 70, 80),
            trim: Some(rgb(150, 190, 180)),
            sleeve: Sleeve::Bare,
            cape: Some(rgb(18, 40, 50)),
            legs: rgb(60, 80, 90),
            boots: rgb(40, 56, 60),
            ..b
        },
        (Faction::Ceuta, EnemyKind::Boss) => Look {
            skin: c::SKIN_OLIVE,
            head: Head::Turban(c::GOLD),
            tunic: rgb(246, 240, 228),
            trim: Some(c::GOLD),
            cape: Some(rgb(20, 110, 70)),
            legs: rgb(230, 220, 200),
            legs_mail: true,
            hair: rgb(220, 220, 220),
            ..b
        },
    }
}

// ---------------------------------------------------------------------------
// Items and props (2x detail)
// ---------------------------------------------------------------------------

fn finish(mut b: PixBuf) -> PixBuf {
    b.light(1.15, 0.78);
    b.outline(OUTLINE);
    b
}

pub fn item_sword() -> PixBuf {
    let mut b = PixBuf::new(36, 10, TRANSP);
    b.rect(10, 4, 24, 3, c::STEEL);
    b.rect(11, 4, 22, 1, c::STEEL_HI);
    b.rect(33, 5, 2, 1, c::STEEL);
    b.rect(8, 1, 2, 9, c::GOLD);
    b.rect(3, 4, 5, 3, c::LEATHER);
    b.circle(2.0, 5.0, 1.6, c::GOLD);
    finish(b)
}

pub fn item_key() -> PixBuf {
    let mut b = PixBuf::new(22, 10, TRANSP);
    b.circle(5.0, 5.0, 4.0, c::GOLD);
    b.circle(5.0, 5.0, 1.6, TRANSP);
    b.rect(4, 4, 3, 3, TRANSP);
    b.rect(9, 4, 12, 2, c::GOLD);
    b.rect(16, 6, 2, 3, c::GOLD);
    b.rect(19, 6, 2, 2, c::GOLD);
    let mut o = PixBuf::new(22, 10, TRANSP);
    for y in 0..10 {
        for x in 0..22 {
            let p = b.get(x, y);
            if p != TRANSP && !((x - 5).pow(2) + (y - 5).pow(2) <= 3) {
                o.put(x, y, p);
            }
        }
    }
    finish(o)
}

pub fn item_potion(liquid: Rgb, big: bool) -> PixBuf {
    let (w, h) = if big { (16, 20) } else { (12, 16) };
    let mut b = PixBuf::new(w, h, TRANSP);
    let cx = w as f32 / 2.0 - 0.5;
    let r = if big { 6.5 } else { 4.5 };
    let cy = h as f32 - r - 1.0;
    b.circle(cx, cy, r, rgb(200, 220, 240));
    b.circle(cx, cy + 1.0, r - 1.0, liquid);
    b.rect((cx - 1.5) as i32, 2, 4, (cy - r) as i32, rgb(200, 220, 240));
    b.rect((cx - 2.0) as i32, 0, 5, 3, c::BROWN);
    b.set((cx - r * 0.5) as i32, (cy - r * 0.4) as i32, c::B_WHITE);
    b.set((cx - r * 0.5) as i32, (cy - r * 0.4) as i32 + 1, c::B_WHITE);
    finish(b)
}

/// Afonso's banner: white field with a blue cross, on a pole.
pub fn item_banner(phase: f32) -> PixBuf {
    let mut b = PixBuf::new(34, 62, TRANSP);
    b.rect(2, 4, 3, 58, c::BROWN);
    b.rect(2, 4, 1, 58, c::LEATHER);
    b.circle(3.5, 3.0, 2.5, c::GOLD);
    for x in 0..26 {
        let off = ((x as f32 * 0.35 + phase).sin() * 2.5).round() as i32;
        let lit = ((x as f32 * 0.35 + phase).cos() * 0.18) + 1.0;
        for y in 0..20 {
            let base = if (11..=14).contains(&x) || (8..=11).contains(&y) { c::AZUL } else { rgb(244, 244, 236) };
            b.set(5 + x, 6 + y + off, shade(base, lit));
        }
    }
    finish(b)
}

pub fn item_astrolabe() -> PixBuf {
    let mut b = PixBuf::new(20, 22, TRANSP);
    b.circle(10.0, 12.0, 8.5, c::GOLD);
    b.circle(10.0, 12.0, 6.5, c::GOLD_DK);
    b.circle(10.0, 12.0, 5.5, TRANSP);
    let mut o = PixBuf::new(20, 22, TRANSP);
    for y in 0..22 {
        for x in 0..20 {
            let d = ((x - 10i32).pow(2) + (y - 12i32).pow(2)) as f32;
            let p = b.get(x, y);
            if p != TRANSP && d > 30.0 {
                o.put(x, y, p);
            }
        }
    }
    o.line(10.0, 5.0, 10.0, 19.0, 1.0, c::GOLD);
    o.line(3.0, 12.0, 17.0, 12.0, 1.0, c::GOLD);
    o.line(4.0, 17.0, 16.0, 7.0, 2.0, c::B_YELLOW);
    o.circle(10.0, 2.0, 1.8, c::GOLD);
    finish(o)
}

pub fn item_chart() -> PixBuf {
    let mut b = PixBuf::new(26, 14, TRANSP);
    b.rect(2, 2, 22, 10, c::PARCHMENT);
    b.rect(0, 1, 4, 12, shade(c::PARCHMENT, 0.85));
    b.rect(22, 1, 4, 12, shade(c::PARCHMENT, 0.85));
    b.line(6.0, 5.0, 12.0, 8.0, 1.0, rgb(120, 90, 60));
    b.line(12.0, 8.0, 19.0, 4.0, 1.0, rgb(120, 90, 60));
    b.set(15, 9, c::B_RED);
    b.rect(12, 1, 2, 12, c::CRIMSON);
    finish(b)
}

pub fn item_seal() -> PixBuf {
    let mut b = PixBuf::new(18, 22, TRANSP);
    b.line(7.0, 12.0, 4.0, 21.0, 3.0, c::CRIMSON);
    b.line(10.0, 12.0, 13.0, 21.0, 3.0, c::CRIMSON);
    b.circle(9.0, 8.0, 7.5, c::GOLD);
    b.circle(9.0, 8.0, 5.0, c::GOLD_DK);
    b.circle(9.0, 8.0, 3.5, c::GOLD);
    b.set(9, 8, c::B_YELLOW);
    finish(b)
}

pub fn item_compass() -> PixBuf {
    let mut b = PixBuf::new(18, 18, TRANSP);
    b.circle(9.0, 9.0, 8.0, c::BROWN);
    b.circle(9.0, 9.0, 6.5, c::GOLD);
    b.circle(9.0, 9.0, 5.0, rgb(240, 236, 220));
    b.line(9.0, 9.0, 9.0, 4.0, 1.0, c::B_RED);
    b.line(9.0, 9.0, 9.0, 14.0, 1.0, c::INK);
    b.set(9, 9, c::GOLD);
    finish(b)
}

/// The stone padrão: a pillar topped by a cube and a cross.
pub fn item_padrao() -> PixBuf {
    let mut b = PixBuf::new(14, 28, TRANSP);
    let stone = rgb(200, 196, 186);
    b.rect(5, 10, 5, 16, stone);
    b.rect(3, 6, 9, 6, stone);
    b.rect(6, 0, 3, 7, stone);
    b.rect(4, 2, 7, 2, stone);
    b.rect(2, 25, 11, 3, shade(stone, 0.8));
    b.rect(5, 8, 5, 2, c::AZUL);
    finish(b)
}

pub fn item_relic() -> PixBuf {
    let mut b = PixBuf::new(20, 18, TRANSP);
    b.rect(2, 6, 16, 11, c::GOLD);
    b.rect(1, 4, 18, 3, c::GOLD_DK);
    b.rect(4, 1, 12, 4, c::GOLD);
    b.rect(9, 7, 2, 8, c::CRIMSON);
    b.rect(6, 10, 8, 2, c::CRIMSON);
    for x in [4, 15] {
        b.set(x, 12, c::B_CYAN);
    }
    b.set(10, 2, c::B_RED);
    finish(b)
}

/// The royal standard of Castile: a gold castle on red.
pub fn item_standard(phase: f32) -> PixBuf {
    let mut b = PixBuf::new(34, 62, TRANSP);
    b.rect(2, 4, 3, 58, c::BROWN);
    b.circle(3.5, 3.0, 2.5, c::GOLD);
    for x in 0..24 {
        let off = ((x as f32 * 0.35 + phase).sin() * 2.5).round() as i32;
        let lit = ((x as f32 * 0.35 + phase).cos() * 0.18) + 1.0;
        for y in 0..20 {
            let castle = ((7..=16).contains(&x) && (9..=16).contains(&y))
                || ((7..=9).contains(&x) || (11..=12).contains(&x) || (14..=16).contains(&x)) && (6..=8).contains(&y);
            let door = (11..=12).contains(&x) && (13..=16).contains(&y);
            let base = if castle && !door { c::GOLD } else { c::CRIMSON };
            b.set(5 + x, 6 + y + off, shade(base, lit));
        }
    }
    finish(b)
}

/// Portuguese caravel: lateen sails with the cross of the Order of Christ.
pub fn caravel() -> PixBuf {
    let mut b = PixBuf::new(64, 52, TRANSP);
    // hull
    for y in 0..12 {
        let inset = y * y / 10;
        let x0 = 4 + inset + if y < 3 { 0 } else { 2 };
        let x1 = 60 - inset / 2;
        let col = if y % 3 == 2 { c::BROWN_DK } else if y < 4 { c::LEATHER } else { c::BROWN };
        b.rect(x0, 36 + y, x1 - x0, 1, col);
    }
    b.rect(2, 32, 10, 5, c::BROWN); // stern castle
    b.rect(2, 31, 10, 1, c::GOLD_DK);
    for k in 0..5 {
        b.rect(16 + k * 8, 39, 3, 2, c::BROWN_DK); // oar ports
    }
    // masts
    for (mx, top) in [(22, 4), (40, 10)] {
        b.rect(mx, top, 2, 37 - top, c::BROWN_DK);
    }
    // lateen sails (triangles)
    for (mx, top, w) in [(22, 6, 18), (40, 12, 14)] {
        let h = 34 - top;
        for y in 0..h {
            let span = (w as f32 * (1.0 - (y as f32 / h as f32 - 0.6).abs() * 1.4)).max(0.0) as i32;
            for x in 0..span {
                let px = mx + 2 + x - span / 3;
                let lit = 1.05 - x as f32 / span.max(1) as f32 * 0.25;
                b.set(px, top + y, shade(rgb(246, 240, 224), lit));
            }
        }
        let (cx, cy) = (mx + 2 + w / 4, top + h / 2);
        b.rect(cx - 1, cy - 5, 3, 10, c::B_RED);
        b.rect(cx - 4, cy - 1, 9, 3, c::B_RED);
        b.set(cx, cy, c::B_WHITE);
    }
    // pennant
    b.rect(24, 2, 7, 2, c::B_RED);
    finish(b)
}

/// HUD shield (heater shape).
pub fn shield(field: Rgb, cross: Rgb, full: bool) -> PixBuf {
    let mut b = PixBuf::new(16, 18, TRANSP);
    for y in 0..18 {
        let half = if y < 9 { 7 } else { 7 - (y - 9) * 7 / 9 };
        for x in 8 - half..8 + half {
            let edge = x == 8 - half || x == 8 + half - 1 || y == 0 || y == 17;
            let col = if !full {
                if edge { shade(field, 0.5) } else { TRANSP }
            } else if (7..=8).contains(&x) || (5..=6).contains(&y) {
                cross
            } else {
                field
            };
            b.set(x, y, col);
        }
    }
    if full {
        b.light(1.2, 0.7);
    }
    b.outline(OUTLINE);
    b
}

pub struct Props {
    pub sword: Texture2D,
    pub key: Texture2D,
    pub potion: Texture2D,
    pub big_potion: Texture2D,
    pub astrolabe: Texture2D,
    pub chart: Texture2D,
    pub seal: Texture2D,
    pub compass: Texture2D,
    pub padrao: Texture2D,
    pub relic: Texture2D,
    pub standard: Vec<Texture2D>,
    pub banner: Vec<Texture2D>,
    pub caravel: Texture2D,
    pub shield_full: Texture2D,
    pub shield_empty: Texture2D,
    pub foe_full: Texture2D,
    pub foe_empty: Texture2D,
}

impl Props {
    pub fn build() -> Self {
        Props {
            sword: item_sword().to_texture(),
            key: item_key().to_texture(),
            potion: item_potion(rgb(220, 30, 40), false).to_texture(),
            big_potion: item_potion(rgb(40, 200, 80), true).to_texture(),
            astrolabe: item_astrolabe().to_texture(),
            chart: item_chart().to_texture(),
            seal: item_seal().to_texture(),
            compass: item_compass().to_texture(),
            padrao: item_padrao().to_texture(),
            relic: item_relic().to_texture(),
            standard: (0..12).map(|i| item_standard(i as f32 * 0.52).to_texture()).collect(),
            banner: (0..12).map(|i| item_banner(i as f32 * 0.52).to_texture()).collect(),
            caravel: caravel().to_texture(),
            shield_full: shield(rgb(244, 244, 236), c::AZUL, true).to_texture(),
            shield_empty: shield(rgb(244, 244, 236), c::AZUL, false).to_texture(),
            foe_full: shield(c::CRIMSON, c::GOLD, true).to_texture(),
            foe_empty: shield(c::CRIMSON, c::GOLD, false).to_texture(),
        }
    }
}
