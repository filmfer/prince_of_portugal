//! Title picture of the castle of Guimarães, and the world map of the voyages.
use crate::paint::masonry;
use crate::pix::{c, hash, mix, noise, rgb, shade, PixBuf, Rgb};
use crate::sprites::{look_afonso, poses, render_figure, F_VICTORY};

const GRANITE: [Rgb; 4] = [rgb(96, 96, 108), rgb(118, 118, 130), rgb(140, 140, 150), rgb(166, 166, 174)];

fn tower(b: &mut PixBuf, x: i32, w: i32, top: i32, bottom: i32, lit: f32) {
    for y in top..bottom {
        for xx in x..x + w {
            let u = (xx - x) as f32 / w as f32;
            // moonlight from the right
            let f = lit * (0.7 + 0.45 * u);
            let p = masonry(xx, y, &GRANITE, rgb(50, 50, 60), 12, 7, 11);
            b.put(xx, y, shade(p, f));
        }
    }
    // crenellations
    let mut xx = x;
    while xx < x + w {
        for y in top - 8..top {
            for k in 0..6 {
                if xx + k < x + w {
                    let p = masonry(xx + k, y, &GRANITE, rgb(50, 50, 60), 12, 7, 11);
                    b.put(xx + k, y, shade(p, lit * 1.05));
                }
            }
        }
        xx += 10;
    }
}

fn window(b: &mut PixBuf, x: i32, y: i32, lit: bool) {
    let colr = if lit { rgb(255, 200, 90) } else { rgb(16, 14, 24) };
    b.rect(x, y + 2, 4, 9, colr);
    b.rect(x + 1, y, 2, 2, colr);
    if lit {
        for r in 2..9 {
            for yy in -r..=r {
                for xx in -r..=r {
                    if xx * xx + yy * yy <= r * r {
                        let p = b.get(x + 2 + xx, y + 6 + yy);
                        if p != 0 {
                            b.put(x + 2 + xx, y + 6 + yy, mix(p, rgb(255, 190, 90), 0.03));
                        }
                    }
                }
            }
        }
    }
}

/// The 512x384 title picture.
pub fn splash_picture() -> PixBuf {
    let (w, h) = (512, 384);
    let mut b = PixBuf::new(w, h, c::BLACK);
    // night sky
    for y in 0..h {
        let k = y as f32 / 300.0;
        let base = mix(rgb(6, 8, 28), rgb(74, 52, 112), k.min(1.0));
        for x in 0..w {
            let hh = hash(x, y);
            let p = if hh % 1100 == 0 && y < 280 {
                c::B_WHITE
            } else if hh % 500 == 0 && y < 280 {
                rgb(160, 170, 220)
            } else {
                base
            };
            b.put(x, y, p);
        }
    }
    // moon with halo
    let (mx, my) = (430.0, 112.0);
    for r in (20..60).rev() {
        let a = 0.03 * (1.0 - (r - 20) as f32 / 40.0);
        for yy in -r..=r {
            for xx in -r..=r {
                if xx * xx + yy * yy <= r * r {
                    let (px, py) = (mx as i32 + xx, my as i32 + yy);
                    let p = b.get(px, py);
                    if p != 0 {
                        b.put(px, py, mix(p, rgb(250, 240, 190), a));
                    }
                }
            }
        }
    }
    b.circle(mx, my, 18.0, rgb(252, 244, 200));
    b.circle(mx - 5.0, my - 4.0, 4.0, rgb(230, 222, 180));
    b.circle(mx + 6.0, my + 6.0, 3.0, rgb(232, 224, 184));
    // distant mountains (two layers)
    for x in 0..w {
        let far = 250 + ((x as f32 * 0.013).sin() * 22.0 + (x as f32 * 0.041).sin() * 8.0) as i32;
        for y in far..h {
            b.put(x, y, mix(rgb(40, 34, 74), rgb(30, 26, 54), (y - far) as f32 / 60.0));
        }
        let near = 278 + ((x as f32 * 0.021 + 1.0).sin() * 14.0) as i32;
        for y in near..h {
            b.put(x, y, rgb(22, 22, 40));
        }
    }
    // the hill of the castle
    for x in 0..w {
        let top = 300 + ((x as f32 * 0.012).sin() * 10.0) as i32 - if (150..400).contains(&x) { 10 } else { 0 };
        for y in top..h {
            let k = (y - top) as f32 / 90.0;
            let mut p = mix(rgb(54, 110, 50), rgb(18, 44, 24), k);
            if hash(x, y) % 9 == 0 {
                p = shade(p, 1.25);
            }
            b.put(x, y, p);
        }
        b.put(x, top, rgb(110, 170, 90));
    }
    // castle: curtain wall, towers and the keep (Torre de Menagem)
    tower(&mut b, 150, 250, 238, 296, 0.85);
    tower(&mut b, 136, 34, 204, 298, 0.95);
    tower(&mut b, 200, 26, 214, 296, 0.9);
    tower(&mut b, 302, 28, 210, 296, 0.95);
    tower(&mut b, 382, 34, 198, 298, 1.0);
    tower(&mut b, 240, 52, 132, 296, 1.05);
    for &(x, y, lit) in &[
        (150, 226, false),
        (209, 236, true),
        (312, 230, false),
        (396, 220, true),
        (258, 160, true),
        (272, 160, false),
        (264, 200, true),
        (264, 240, false),
    ] {
        window(&mut b, x, y, lit);
    }
    // gate
    b.circle(266.0, 276.0, 12.0, rgb(12, 10, 18));
    b.rect(254, 276, 25, 20, rgb(12, 10, 18));
    for k in 0..4 {
        b.rect(257 + k * 6, 268, 2, 28, rgb(80, 60, 30));
    }
    // banner of Afonso Henriques on the keep
    b.rect(286, 92, 2, 34, c::GOLD);
    b.circle(287.0, 91.0, 2.0, c::GOLD);
    for x in 0..30 {
        let off = ((x as f32 * 0.3).sin() * 2.5) as i32;
        let lit = 0.85 + 0.2 * (x as f32 * 0.3).cos();
        for y in 0..20 {
            let base = if (13..=16).contains(&x) || (8..=11).contains(&y) { c::AZUL } else { rgb(244, 244, 236) };
            b.put(289 + x, 94 + y + off, shade(base, lit));
        }
    }
    // Afonso with his sword raised
    let fig = render_figure(&look_afonso(true), &poses()[F_VICTORY]);
    b.blit(&fig, 20, 210);

    // titles
    b.text_centered("PRINCE OF PORTUGAL", 22, 4, c::GOLD);
    b.text_centered("O PRÍNCIPE DE PORTUGAL", 66, 2, rgb(150, 220, 240));
    b.text_centered("AFONSO HENRIQUES", 318, 2, c::B_WHITE);
    b.text_centered("GUIMARÃES - 1128", 340, 2, c::GOLD);
    b
}

// ---------------------------------------------------------------------------
// World map
// ---------------------------------------------------------------------------

/// Stylised Atlantic / Indian ocean map, 32x18 cells of 16 px (smoothed when painted).
pub const WORLD: [&str; 18] = [
    "######..........##.#############",
    "#######.........#..#############",
    "#######.........#.##############",
    "######.........################.",
    "#####..........###.#############",
    "####...........###...###########",
    "###............######.####.#####",
    "###...........#########..####...",
    "##.#..........##########..###...",
    "..##..........##########...#....",
    "...###.........#########........",
    "....####.........#######........",
    "....#####.........######........",
    "....######........#####.........",
    "....#####.........#####.##......",
    ".....###..........####..#.......",
    ".....##...........###...........",
    ".....#............##............",
];

pub struct Mission {
    pub name: &'static str,
    pub cell: (i32, i32),
    pub playable: Option<usize>,
}

pub fn missions() -> Vec<Mission> {
    vec![
        Mission { name: "GUIMARÃES 1128 - THE FIRST CASTLE", cell: (15, 4), playable: Some(0) },
        Mission { name: "LISBOA 1147 - THE GREAT SIEGE", cell: (15, 5), playable: Some(1) },
        Mission { name: "TOMAR 1190 - THE TEMPLARS", cell: (16, 4), playable: Some(2) },
        Mission { name: "ALJUBARROTA 1385 - THE ROYAL BATTLE", cell: (17, 4), playable: Some(3) },
        Mission { name: "CEUTA 1415 - THE AFRICAN FORTRESS", cell: (16, 6), playable: Some(4) },
        Mission { name: "THE CARAVEL - MUTINY ON BOARD", cell: (11, 8), playable: Some(5) },
        Mission { name: "CABO DAS TORMENTAS 1488 - ADAMASTOR", cell: (19, 17), playable: Some(6) },
        Mission { name: "FINAL: LISBOA E CASTELO DOS MOUROS", cell: (16, 5), playable: Some(7) },
    ]
}

fn land_value(x: f32, y: f32) -> f32 {
    let cell = |cx: i32, cy: i32| -> f32 {
        let cx = cx.clamp(0, 31) as usize;
        let cy = cy.clamp(0, 17) as usize;
        if WORLD[cy].as_bytes()[cx] == b'#' { 1.0 } else { 0.0 }
    };
    let gx = x / 16.0 - 0.5;
    let gy = y / 16.0 - 0.5;
    let (x0, y0) = (gx.floor() as i32, gy.floor() as i32);
    let (fx, fy) = (gx - x0 as f32, gy - y0 as f32);
    let sm = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (sm(fx), sm(fy));
    let a = cell(x0, y0) * (1.0 - fx) + cell(x0 + 1, y0) * fx;
    let b = cell(x0, y0 + 1) * (1.0 - fx) + cell(x0 + 1, y0 + 1) * fx;
    a * (1.0 - fy) + b * fy + (noise(x as i32 / 3, y as i32 / 3) - 0.5) * 0.18
}

pub fn world_map() -> PixBuf {
    let (w, h) = (512, 288);
    let mut b = PixBuf::new(w, h, c::BLACK);
    for y in 0..h {
        for x in 0..w {
            let v = land_value(x as f32, y as f32);
            let p = if v < 0.5 {
                let deep = mix(rgb(18, 46, 104), rgb(46, 104, 164), (v / 0.5).powf(2.0));
                if hash(x / 5, y) % 41 == 0 { mix(deep, c::B_WHITE, 0.35) } else { deep }
            } else if v < 0.54 {
                rgb(222, 204, 150)
            } else {
                let dx = (x as f32 - 330.0) / 110.0;
                let dy = (y as f32 - 112.0) / 34.0;
                let d = (1.0 - (dx * dx + dy * dy)) * 1.6 + (noise(x / 6, y / 6) - 0.5) * 0.8;
                let base = mix(rgb(74, 132, 62), rgb(204, 170, 104), d.clamp(0.0, 1.0));
                shade(base, 0.85 + noise(x / 2, y / 2) * 0.3 - (v - 0.54) * 0.2)
            };
            b.put(x, y, p);
        }
    }
    // meridians and parallels
    for x in (0..w).step_by(64) {
        for y in 0..h {
            let p = b.get(x, y);
            b.put(x, y, mix(p, rgb(240, 230, 200), 0.18));
        }
    }
    for y in (0..h).step_by(64) {
        for x in 0..w {
            let p = b.get(x, y);
            b.put(x, y, mix(p, rgb(240, 230, 200), 0.18));
        }
    }
    // compass rose in the South Atlantic
    let (cx, cy) = (220.0, 230.0);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let len = if k % 2 == 0 { 22.0 } else { 12.0 };
        b.line(cx, cy, cx + a.sin() * len, cy - a.cos() * len, 2.0, if k == 0 { c::B_RED } else { rgb(236, 220, 170) });
    }
    b.circle(cx, cy, 3.0, c::GOLD);
    b.text("N", cx as i32 - 2, cy as i32 - 34, 1, c::B_WHITE);
    b
}
