//! Pre-renders the static part of a room (walls, floors, decorations, sky) at 2x detail.
//! Animated things (flames, gates, loose floors, actors) are drawn live on top.
use crate::level::{Level, Theme, Tile};
use crate::pix::{c, hash, mix, noise, rgb, shade, vnoise, PixBuf, Rgb};

pub const CW: i32 = 32; // cell width (physical px)
pub const CH: i32 = 112; // cell height
pub const SLAB: i32 = 96; // slab top offset inside a cell
pub const RW: i32 = 512;
pub const RH: i32 = 336;

pub struct Mat {
    pub stone: [Rgb; 4],
    pub mortar: Rgb,
    pub back: [Rgb; 3],
    pub back_mortar: Rgb,
    pub top: Rgb,
    pub face: [Rgb; 2],
    pub block: (i32, i32),
}

pub fn mat(t: Theme) -> Mat {
    match t {
        Theme::Dungeon => Mat {
            stone: [rgb(44, 50, 72), rgb(58, 66, 94), rgb(74, 84, 118), rgb(98, 110, 150)],
            mortar: rgb(16, 16, 26),
            back: [rgb(22, 24, 38), rgb(28, 31, 48), rgb(34, 38, 58)],
            back_mortar: rgb(12, 12, 20),
            top: rgb(132, 148, 190),
            face: [rgb(60, 68, 98), rgb(78, 88, 124)],
            block: (16, 10),
        },
        Theme::Hall => Mat {
            stone: [rgb(104, 72, 44), rgb(132, 94, 58), rgb(158, 116, 74), rgb(188, 144, 98)],
            mortar: rgb(44, 28, 16),
            back: [rgb(54, 36, 28), rgb(64, 44, 34), rgb(74, 52, 40)],
            back_mortar: rgb(30, 18, 12),
            top: rgb(222, 184, 124),
            face: [rgb(140, 100, 62), rgb(164, 120, 76)],
            block: (20, 12),
        },
        Theme::Rampart => Mat {
            stone: [rgb(84, 84, 92), rgb(108, 108, 116), rgb(134, 134, 142), rgb(164, 164, 170)],
            mortar: rgb(36, 36, 42),
            back: [rgb(70, 70, 78), rgb(80, 80, 88), rgb(90, 90, 98)],
            back_mortar: rgb(40, 40, 46),
            top: rgb(198, 198, 206),
            face: [rgb(112, 112, 120), rgb(134, 134, 142)],
            block: (16, 12),
        },
        Theme::Keep => Mat {
            stone: [rgb(82, 70, 74), rgb(104, 90, 94), rgb(128, 112, 114), rgb(156, 138, 138)],
            mortar: rgb(34, 26, 30),
            back: [rgb(42, 28, 38), rgb(52, 34, 46), rgb(60, 40, 54)],
            back_mortar: rgb(24, 14, 20),
            top: rgb(212, 192, 182),
            face: [rgb(110, 94, 98), rgb(132, 114, 116)],
            block: (20, 12),
        },
        Theme::CityWall => Mat {
            stone: [rgb(150, 126, 92), rgb(176, 150, 110), rgb(198, 174, 132), rgb(224, 202, 160)],
            mortar: rgb(92, 72, 50),
            back: [rgb(122, 100, 74), rgb(138, 114, 84), rgb(152, 128, 96)],
            back_mortar: rgb(82, 64, 46),
            top: rgb(242, 224, 184),
            face: [rgb(170, 144, 106), rgb(192, 166, 124)],
            block: (24, 14),
        },
        Theme::Moorish => Mat {
            stone: [rgb(196, 186, 166), rgb(210, 200, 180), rgb(222, 214, 196), rgb(238, 232, 216)],
            mortar: rgb(168, 156, 136),
            back: [rgb(160, 146, 124), rgb(170, 156, 134), rgb(180, 166, 144)],
            back_mortar: rgb(146, 132, 112),
            top: rgb(226, 150, 100),
            face: [rgb(170, 88, 58), rgb(192, 106, 70)],
            block: (32, 16),
        },
        Theme::ShipHold => Mat {
            stone: [rgb(66, 40, 22), rgb(84, 52, 28), rgb(102, 64, 34), rgb(126, 82, 46)],
            mortar: rgb(26, 15, 8),
            back: [rgb(42, 26, 15), rgb(50, 31, 18), rgb(58, 36, 21)],
            back_mortar: rgb(22, 13, 7),
            top: rgb(170, 120, 72),
            face: [rgb(96, 60, 32), rgb(114, 72, 40)],
            block: (96, 8),
        },
        Theme::Convent => Mat {
            stone: [rgb(170, 160, 140), rgb(188, 178, 158), rgb(204, 196, 176), rgb(222, 216, 198)],
            mortar: rgb(120, 110, 94),
            back: [rgb(130, 118, 100), rgb(142, 130, 110), rgb(152, 140, 120)],
            back_mortar: rgb(110, 98, 82),
            top: rgb(236, 228, 210),
            face: [rgb(176, 166, 146), rgb(196, 186, 166)],
            block: (24, 14),
        },
        Theme::Battlefield => Mat {
            stone: [rgb(96, 74, 50), rgb(116, 90, 60), rgb(134, 106, 72), rgb(156, 126, 88)],
            mortar: rgb(60, 44, 30),
            back: [rgb(96, 74, 50), rgb(116, 90, 60), rgb(134, 106, 72)],
            back_mortar: rgb(60, 44, 30),
            top: rgb(96, 164, 62),
            face: [rgb(110, 82, 52), rgb(128, 96, 62)],
            block: (20, 10),
        },
        Theme::Sintra => Mat {
            stone: [rgb(92, 98, 92), rgb(112, 118, 108), rgb(134, 140, 128), rgb(160, 164, 150)],
            mortar: rgb(48, 56, 46),
            back: [rgb(92, 98, 92), rgb(112, 118, 108), rgb(134, 140, 128)],
            back_mortar: rgb(48, 56, 46),
            top: rgb(116, 150, 78),
            face: [rgb(108, 112, 102), rgb(128, 132, 120)],
            block: (20, 12),
        },
        Theme::Bakery | Theme::Village => Mat {
            stone: [rgb(214, 210, 200), rgb(226, 222, 212), rgb(236, 232, 224), rgb(246, 244, 238)],
            mortar: rgb(196, 192, 182),
            back: [rgb(200, 194, 182), rgb(210, 204, 192), rgb(218, 212, 200)],
            back_mortar: rgb(190, 184, 172),
            top: if t == Theme::Bakery { rgb(214, 144, 100) } else { rgb(176, 172, 164) },
            face: if t == Theme::Bakery { [rgb(160, 84, 56), rgb(180, 98, 66)] } else { [rgb(118, 114, 108), rgb(140, 136, 128)] },
            block: (32, 16),
        },
        Theme::ShipDeck | Theme::StormDeck => Mat {
            stone: [rgb(96, 62, 34), rgb(116, 76, 42), rgb(136, 92, 52), rgb(160, 112, 66)],
            mortar: rgb(40, 24, 12),
            back: [rgb(60, 40, 24), rgb(70, 46, 28), rgb(80, 54, 32)],
            back_mortar: rgb(30, 18, 10),
            top: rgb(196, 150, 96),
            face: [rgb(120, 78, 42), rgb(140, 94, 52)],
            block: (48, 8),
        },
    }
}

/// Masonry / planking aligned to a global grid, with bevels and grain noise.
pub fn masonry(x: i32, y: i32, tones: &[Rgb], mortar: Rgb, bw: i32, bh: i32, seed: i32) -> Rgb {
    let row = y.div_euclid(bh);
    let off = if bh <= 8 { (hash(row, seed) % bw as u32) as i32 } else if row % 2 == 0 { 0 } else { bw / 2 };
    let colb = (x + off).div_euclid(bw);
    let lx = (x + off).rem_euclid(bw);
    let ly = y.rem_euclid(bh);
    if lx == 0 || ly == 0 {
        return mortar;
    }
    let tone = tones[(hash(colb + seed, row) % tones.len() as u32) as usize];
    let mut f = 0.94 + noise(x * 3 + seed, y * 7) * 0.12;
    if ly == 1 || lx == 1 {
        f *= 1.12;
    } else if ly == bh - 1 || lx == bw - 1 {
        f *= 0.82;
    }
    shade(tone, f)
}

fn blend(pb: &mut PixBuf, x: i32, y: i32, cc: Rgb, a: f32) {
    let p = pb.get(x, y);
    if p != 0 {
        pb.put(x, y, mix(p, cc, a));
    }
}

fn sky(t: Theme, ri: usize, x: i32, y: i32) -> Rgb {
    let k = y as f32 / RH as f32;
    match t {
        Theme::Rampart => {
            let base = mix(rgb(6, 8, 30), rgb(44, 38, 92), k);
            let h = hash(x + ri as i32 * 1000, y);
            if h % 900 == 0 {
                c::B_WHITE
            } else if h % 400 == 0 {
                rgb(170, 176, 220)
            } else {
                base
            }
        }
        Theme::CityWall => mix(rgb(40, 44, 110), rgb(242, 150, 92), (k * 2.6).min(1.0)),
        Theme::StormDeck => {
            let base = mix(rgb(26, 30, 42), rgb(70, 76, 92), k);
            let n = vnoise(x as f32 / 40.0, y as f32 / 18.0, ri as i32) * 0.65 + vnoise(x as f32 / 13.0, y as f32 / 7.0, 7) * 0.35;
            shade(base, 0.7 + n * 0.6)
        }
        Theme::Village => mix(rgb(70, 130, 210), rgb(190, 220, 245), (k * 2.6).min(1.0)),
        Theme::Sintra => {
            let base = mix(rgb(118, 136, 150), rgb(206, 212, 206), k);
            let n = vnoise(x as f32 / 60.0 + ri as f32 * 3.0, y as f32 / 20.0, 5);
            mix(base, rgb(236, 238, 232), n * 0.25)
        }
        _ => mix(rgb(84, 146, 222), rgb(206, 230, 248), k),
    }
}

pub fn paint_room(level: &Level, ri: usize) -> PixBuf {
    let room = &level.rooms[ri];
    let th = room.theme;
    let m = mat(th);
    let mut pb = PixBuf::new(RW, RH, c::BLACK);
    let tile = |col: i32, row: i32| -> Tile {
        if !(0..16).contains(&col) || !(0..3).contains(&row) {
            level.tile(ri, col, row)
        } else {
            room.tiles[row as usize][col as usize]
        }
    };

    // ---- 1. background
    let seed = ri as i32 * 17;
    for y in 0..RH {
        for x in 0..RW {
            let row = y / CH;
            let open_air = matches!(th, Theme::Rampart | Theme::ShipDeck | Theme::StormDeck | Theme::Battlefield | Theme::Sintra)
                || (matches!(th, Theme::CityWall | Theme::Village) && row == 0);
            let p = if open_air {
                sky(th, ri, x, y)
            } else {
                let base = match th {
                    Theme::Moorish | Theme::Bakery | Theme::Village => {
                        let n = noise(x * 5 + seed, y * 3);
                        shade(m.back[1], 0.96 + n * 0.08)
                    }
                    _ => masonry(x, y, &m.back, m.back_mortar, m.block.0, m.block.1, seed),
                };
                // darker towards the ceiling of each storey
                let ly = (y % CH) as f32 / CH as f32;
                shade(base, 0.72 + 0.28 * ly)
            };
            pb.put(x, y, p);
        }
    }
    paint_sky_details(&mut pb, th, ri);
    paint_back_details(&mut pb, level, ri, &m);

    // ---- 2. shadows cast by floors and walls onto the back wall
    for r in 0..3 {
        for col in 0..16 {
            let t = tile(col, r);
            let (x0, y0) = (col * CW, r * CH);
            if t.is_floor() && t != Tile::Wall && t != Tile::Loose && r < 2 {
                for k in 0..12 {
                    let f = 0.55 + 0.45 * (k as f32 / 12.0);
                    for x in x0..x0 + CW {
                        let p = pb.get(x, y0 + CH + k);
                        pb.put(x, y0 + CH + k, shade(p, f));
                    }
                }
            }
            if t == Tile::Wall {
                for (d, side) in [(-1, x0 - 1), (1, x0 + CW)] {
                    if tile(col + d, r) != Tile::Wall {
                        for k in 0..8 {
                            let f = 0.6 + 0.4 * (k as f32 / 8.0);
                            let x = side + d * k;
                            for y in y0..y0 + CH {
                                let p = pb.get(x, y);
                                pb.put(x, y, shade(p, f));
                            }
                        }
                    }
                }
            }
        }
    }

    if th.is_deck() {
        for r in 0..3 {
            for col in 0..16 {
                if tile(col, r) == Tile::Pillar {
                    paint_mast(&mut pb, col * CW, r * CH + SLAB);
                }
            }
        }
    }

    // ---- 3. tiles
    for r in 0..3 {
        for col in 0..16 {
            let t = tile(col, r);
            let (x0, y0) = (col * CW, r * CH);
            match t {
                Tile::Empty | Tile::Loose => {}
                Tile::Wall => {
                    paint_wall(&mut pb, &m, x0, y0, seed, tile(col - 1, r) != Tile::Wall, tile(col + 1, r) != Tile::Wall, tile(col, r - 1) != Tile::Wall);
                    if th == Theme::Sintra {
                        for y in y0..y0 + CH {
                            for x in x0..x0 + CW {
                                let v = vnoise(x as f32 / 9.0, y as f32 / 9.0, 21);
                                if v > 0.62 {
                                    blend(&mut pb, x, y, rgb(84, 124, 58), (v - 0.62) * 2.2);
                                }
                            }
                        }
                    }
                }
                _ if th == Theme::Battlefield && r < 2 => {
                    for px in [x0 + 4, x0 + CW - 8] {
                        pb.rect_with(px, y0 + CH, 4, (2 * CH + SLAB) - (y0 + CH), |x, y| shade(rgb(110, 76, 40), 0.85 + noise(x, y) * 0.2));
                        pb.rect(px, y0 + CH, 1, (2 * CH + SLAB) - (y0 + CH), rgb(150, 110, 64));
                    }
                    pb.line((x0 + 6) as f32, (y0 + CH) as f32, (x0 + CW - 6) as f32, (y0 + CH + 40) as f32, 2.0, rgb(96, 64, 34));
                    let wood = Mat { top: rgb(186, 140, 86), face: [rgb(120, 80, 44), rgb(140, 96, 52)], ..mat(Theme::ShipDeck) };
                    let lcap = !tile(col - 1, r).is_floor();
                    let rcap = !tile(col + 1, r).is_floor();
                    paint_slab(&mut pb, Theme::ShipDeck, &wood, x0, y0 + SLAB, lcap, rcap);
                }
                _ => {
                    paint_decor(&mut pb, th, t, x0, y0, col, r);
                    let lcap = !tile(col - 1, r).is_floor() || tile(col - 1, r) == Tile::Loose;
                    let rcap = !tile(col + 1, r).is_floor() || tile(col + 1, r) == Tile::Loose;
                    paint_slab(&mut pb, th, &m, x0, y0 + SLAB, lcap, rcap);
                    if t == Tile::Spikes {
                        if matches!(th, Theme::Battlefield | Theme::Sintra) {
                            paint_stakes(&mut pb, x0, y0 + SLAB);
                        } else {
                            paint_spikes(&mut pb, x0, y0 + SLAB);
                        }
                    }
                    if t == Tile::Door {
                        paint_door(&mut pb, &m, x0, y0 + SLAB);
                    }
                }
            }
        }
    }

    // ---- 4. vignette for interiors
    if matches!(th, Theme::Dungeon | Theme::Keep | Theme::ShipHold) {
        for y in 0..RH {
            for x in 0..RW {
                let dx = (x as f32 / RW as f32 - 0.5) * 2.0;
                let dy = (y as f32 / RH as f32 - 0.5) * 2.0;
                let f = 1.0 - 0.28 * (dx * dx + dy * dy * 0.6);
                let p = pb.get(x, y);
                pb.put(x, y, shade(p, f));
            }
        }
    }
    pb
}

fn paint_sky_details(pb: &mut PixBuf, th: Theme, ri: usize) {
    match th {
        Theme::Rampart => {
            if ri % 2 == 0 {
                let (mx, my) = (400.0, 46.0);
                for r in (16..40).rev() {
                    let a = 0.05 * (1.0 - (r - 16) as f32 / 24.0);
                    for y in -r..=r {
                        for x in -r..=r {
                            if x * x + y * y <= r * r {
                                blend(pb, mx as i32 + x, my as i32 + y, rgb(240, 230, 170), a);
                            }
                        }
                    }
                }
                pb.circle(mx, my, 13.0, rgb(250, 240, 190));
                pb.circle(mx + 6.0, my - 4.0, 12.0, rgb(14, 14, 42));
            }
            // distant hills
            for x in 0..RW {
                let h = 300 + ((x as f32 * 0.02 + ri as f32).sin() * 10.0) as i32;
                for y in h..RH {
                    pb.put(x, y, rgb(14, 18, 36));
                }
            }
        }
        Theme::CityWall => {
            // the sun and distant roofs above the walls
            pb.circle(120.0 + ri as f32 * 40.0 % 300.0, 96.0, 14.0, rgb(255, 214, 120));
            for x in 0..RW {
                let hseg = hash(x / 18 + ri as i32 * 7, 3) % 30;
                let top = 70 + hseg as i32;
                for y in top..CH {
                    pb.put(x, y, mix(rgb(70, 50, 70), rgb(110, 70, 70), (y - top) as f32 / 40.0));
                }
            }
        }
        Theme::Battlefield => {
            // rolling hills, tents and the two armies in the distance
            for x in 0..RW {
                let far = 200 + ((x as f32 * 0.011 + ri as f32).sin() * 18.0) as i32;
                for y in far..RH {
                    pb.put(x, y, mix(rgb(110, 150, 110), rgb(90, 130, 80), (y - far) as f32 / 80.0));
                }
                let near = 262 + ((x as f32 * 0.02 + ri as f32 * 2.0).sin() * 10.0) as i32;
                for y in near..RH {
                    let p = mix(rgb(80, 140, 56), rgb(52, 100, 40), (y - near) as f32 / 70.0);
                    pb.put(x, y, if hash(x, y) % 11 == 0 { shade(p, 1.2) } else { p });
                }
            }
            for k in 0..5 {
                let tx = (hash(k, ri as i32 + 3) % 480) as i32;
                let ty = 205 + ((tx as f32 * 0.011 + ri as f32).sin() * 18.0) as i32;
                for yy in 0..12 {
                    for xx in -yy..=yy {
                        let stripe = (xx + 20i32).rem_euclid(6) < 3;
                        pb.put(tx + xx, ty - 12 + yy, if stripe { rgb(236, 232, 220) } else { rgb(190, 40, 40) });
                    }
                }
            }
            // spears and banners: Castilian (red/gold) on the right, Portuguese (white/blue) on the left
            for k in 0..40 {
                let x = (k * 13 + ri as i32 * 7) % RW;
                let base = 210 + ((x as f32 * 0.011 + ri as f32).sin() * 18.0) as i32;
                pb.rect(x, base - 14, 1, 14, rgb(70, 60, 50));
                if k % 6 == 0 {
                    let (a, b) = if x > RW / 2 { (rgb(200, 30, 30), c::GOLD) } else { (rgb(240, 240, 232), c::AZUL) };
                    pb.rect(x + 1, base - 14, 5, 4, a);
                    pb.rect(x + 3, base - 14, 1, 4, b);
                }
            }
        }
        Theme::Sintra => {
            // misty ridges of the Serra de Sintra covered in pines, with granite boulders
            let layers = [(150, rgb(96, 116, 110), 0.008, 26.0), (200, rgb(64, 88, 72), 0.013, 20.0), (250, rgb(40, 66, 46), 0.02, 14.0)];
            for (li, (base, colr, fr, amp)) in layers.iter().enumerate() {
                for x in 0..RW {
                    let ridge = *base as f32 + (x as f32 * fr + ri as f32 * 1.7 + li as f32).sin() * amp + (x as f32 * fr * 3.1).sin() * amp * 0.3;
                    // pines on the ridge line
                    let tree = hash(x / 7 + li as i32 * 100, ri as i32) % 3 == 0;
                    let tx = (x % 7) as f32 - 3.0;
                    let peak = if tree { ridge - (10.0 - tx.abs() * 3.0).max(0.0) } else { ridge };
                    for y in peak.max(0.0) as i32..RH {
                        let n = noise(x / 3, y / 3) * 0.12;
                        pb.put(x, y, shade(*colr, 0.92 + n));
                    }
                }
                // mist above each layer
                for y in (*base as i32 - 30).max(0)..(*base as i32 + 10).min(RH) {
                    for x in 0..RW {
                        let a = 0.22 * vnoise(x as f32 / 50.0 + li as f32 * 9.0, y as f32 / 12.0, 3);
                        blend(pb, x, y, rgb(232, 236, 230), a);
                    }
                }
            }
            // boulders
            for k in 0..4 {
                let bx = (hash(k, ri as i32 + 40) % 480) as f32 + 16.0;
                let by = 300.0 + (hash(k, 7) % 20) as f32;
                let r = 14.0 + (hash(k, 9) % 12) as f32;
                pb.circle_with(bx, by, r, &|x, y| {
                    let lit = 0.7 + 0.5 * (((bx - x as f32) - (by - y as f32)) / r * 0.5 + 0.5).clamp(0.0, 1.0);
                    let moss = vnoise(x as f32 / 6.0, y as f32 / 6.0, 11) > 0.6;
                    shade(if moss { rgb(96, 126, 70) } else { rgb(130, 134, 126) }, lit)
                });
            }
        }
        Theme::Village => {
            // tiled roofs of the houses across the street
            for x in 0..RW {
                let house = x / 64;
                let peak = 60 + (hash(house, ri as i32) % 20) as i32;
                let u = (x % 64) as f32 / 64.0;
                let top = peak + ((u - 0.5).abs() * 40.0) as i32;
                for y in top..CH {
                    let row_tile = (y - top) / 4;
                    let p = if (x + row_tile * 3) % 7 == 0 { rgb(140, 60, 40) } else { rgb(186, 84, 52) };
                    pb.put(x, y, shade(p, 0.9 + noise(x, y) * 0.15));
                }
                if x % 64 == 40 {
                    pb.rect(x, peak - 6, 6, 14, rgb(230, 226, 216));
                }
            }
        }
        Theme::ShipDeck | Theme::StormDeck => {
            let storm = th == Theme::StormDeck;
            // clouds
            for k in 0..6 {
                let cx = (hash(k, ri as i32) % 512) as f32;
                let cy = 30.0 + (hash(k, 9) % 80) as f32;
                for j in 0..5 {
                    let ox = cx + j as f32 * 9.0 - 18.0;
                    let r = 9.0 + (hash(k, j) % 7) as f32;
                    for y in -(r as i32)..=r as i32 {
                        for x in -(r as i32)..=r as i32 {
                            if (x * x + y * y) as f32 <= r * r {
                                let cc = if storm { rgb(40, 44, 56) } else { c::B_WHITE };
                                blend(pb, ox as i32 + x, cy as i32 + y, cc, 0.75);
                            }
                        }
                    }
                }
            }
            // the sea, seen over the bulwark of the main deck
            let horizon = 2 * CH + 40;
            for y in horizon..RH {
                for x in 0..RW {
                    let k = (y - horizon) as f32 / (RH - horizon) as f32;
                    let mut p = if storm { mix(rgb(40, 60, 70), rgb(14, 24, 34), k) } else { mix(rgb(40, 110, 170), rgb(16, 56, 110), k) };
                    if hash(x / 6, y) % if storm { 9 } else { 23 } == 0 {
                        p = mix(p, c::B_WHITE, 0.5);
                    }
                    pb.put(x, y, p);
                }
            }
            // bulwark (ship side) below the deck line
            for y in 2 * CH + 70..RH {
                for x in 0..RW {
                    let p = masonry(x, y, &[rgb(84, 52, 28), rgb(98, 62, 34), rgb(112, 72, 40)], rgb(40, 24, 12), 64, 7, 3);
                    pb.put(x, y, p);
                }
            }
            for x in (0..RW).step_by(32) {
                pb.rect(x + 14, 2 * CH + 66, 4, 30, rgb(70, 44, 24));
            }
            pb.rect(0, 2 * CH + 64, RW, 4, rgb(150, 104, 60));
        }
        _ => {}
    }
}

/// Decorations on the back wall of empty space (banners, chains, arches...).
fn paint_back_details(pb: &mut PixBuf, level: &Level, ri: usize, m: &Mat) {
    let room = &level.rooms[ri];
    let th = room.theme;
    for r in 0..3i32 {
        // Moorish azulejo dado along each storey
        if th == Theme::Moorish {
            let (y0, y1) = (r * CH + 66, r * CH + 92);
            for y in y0..y1 {
                for x in 0..RW {
                    let (u, v) = (x.rem_euclid(12), (y - y0).rem_euclid(12));
                    let edge = y == y0 || y == y1 - 1 || y == y0 + 1;
                    let p = if edge {
                        rgb(24, 50, 120)
                    } else if (u - v).abs() <= 0 || (u + v - 11).abs() <= 0 {
                        rgb(30, 70, 170)
                    } else if (u - 6).abs() + (v - 6).abs() <= 2 {
                        rgb(220, 170, 40)
                    } else if u == 0 || v == 0 {
                        rgb(60, 100, 180)
                    } else {
                        rgb(236, 232, 220)
                    };
                    pb.put(x, y, p);
                }
            }
        }
        // whitewashed walls with the traditional blue "barra" band
        let row_has_floor = (0..16).any(|cc| room.tiles[r as usize][cc].is_floor());
        if (th == Theme::Bakery || (th == Theme::Village && r > 0)) && row_has_floor {
            for y in r * CH + 78..r * CH + 96 {
                for x in 0..RW {
                    pb.put(x, y, if y == r * CH + 78 { rgb(20, 50, 130) } else { shade(rgb(40, 84, 170), 0.95 + noise(x, y) * 0.1) });
                }
            }
        }
        if th == Theme::Convent {
            for y in r * CH + 4..r * CH + 8 {
                for x in 0..RW {
                    pb.put(x, y, if (x / 4 + y) % 3 == 0 { c::GOLD_DK } else { rgb(170, 30, 36) });
                }
            }
        }
        for col in 0..16i32 {
            let t = room.tiles[r as usize][col as usize];
            if t == Tile::Wall {
                continue;
            }
            let (x0, y0) = (col * CW, r * CH);
            let h = hash(col + ri as i32 * 31, r);
            match th {
                Theme::Convent if h % 3 == 0 && t != Tile::Window => {
                    // Templar cross in a painted medallion
                    let (cx, cy) = (x0 as f32 + 16.0, y0 as f32 + 40.0);
                    pb.circle(cx, cy, 11.0, c::GOLD_DK);
                    pb.circle(cx, cy, 10.0, rgb(240, 236, 224));
                    for k in -7i32..=7 {
                        let w = if k.abs() > 4 { 3 } else { 1 };
                        pb.rect(cx as i32 - w, cy as i32 + k, w * 2 + 1, 1, rgb(190, 20, 30));
                        pb.rect(cx as i32 + k, cy as i32 - w, 1, w * 2 + 1, rgb(190, 20, 30));
                    }
                    continue;
                }
                Theme::Bakery if h % 2 == 0 => {
                    // shelf with loaves of bread
                    pb.rect(x0 + 2, y0 + 44, 28, 3, rgb(110, 70, 40));
                    for k in 0..3 {
                        let bx = x0 as f32 + 7.0 + k as f32 * 9.0;
                        pb.ellipse(bx, y0 as f32 + 40.0, 4.0, 3.0, rgb(196, 132, 64));
                        pb.set(bx as i32 - 1, y0 + 38, rgb(236, 190, 120));
                    }
                    continue;
                }
                Theme::Bakery if h % 5 == 1 && r == 2 => {
                    // flour sack
                    pb.ellipse(x0 as f32 + 16.0, (y0 + SLAB - 9) as f32, 9.0, 9.0, rgb(226, 214, 190));
                    pb.rect(x0 + 13, y0 + SLAB - 20, 6, 3, rgb(150, 120, 80));
                    continue;
                }
                Theme::Village if r > 0 && h % 3 == 0 && t != Tile::Window => {
                    paint_shutters(pb, x0 + 6, y0 + 30);
                    continue;
                }
                _ => {}
            }
            let (x0, y0) = (col * CW, r * CH);
            let h = hash(col + ri as i32 * 31, r);
            match th {
                Theme::Hall | Theme::Keep if h % 5 == 0 && t != Tile::Window => {
                    // hanging banner (Portuguese shield in the halls)
                    let cloth = if th == Theme::Hall { rgb(150, 24, 30) } else { rgb(100, 30, 110) };
                    pb.rect(x0 + 6, y0 + 10, 20, 2, c::GOLD_DK);
                    for y in 0..46 {
                        let w = if y > 38 { 20 - (y - 38) * 2 } else { 20 };
                        let off = (20 - w) / 2;
                        for x in 0..w {
                            let f = 0.85 + 0.25 * ((x as f32 / 20.0) * 3.14).sin();
                            pb.put(x0 + 6 + off + x, y0 + 12 + y, shade(cloth, f));
                        }
                    }
                    pb.rect(x0 + 7, y0 + 12, 1, 38, c::GOLD);
                    pb.rect(x0 + 24, y0 + 12, 1, 38, c::GOLD);
                    // small white shield with blue cross
                    pb.rect(x0 + 11, y0 + 20, 10, 10, rgb(240, 240, 230));
                    pb.rect(x0 + 13, y0 + 30, 6, 2, rgb(240, 240, 230));
                    pb.rect(x0 + 15, y0 + 20, 2, 12, c::AZUL);
                    pb.rect(x0 + 11, y0 + 24, 10, 2, c::AZUL);
                }
                Theme::Dungeon if h % 6 == 0 => {
                    // chains
                    for k in 0..9 {
                        let y = y0 + 6 + k * 5;
                        pb.rect(x0 + 15, y, 3, 4, rgb(70, 72, 84));
                        pb.set(x0 + 16, y + 1, rgb(20, 20, 26));
                        pb.set(x0 + 16, y + 2, rgb(20, 20, 26));
                    }
                    pb.circle(x0 as f32 + 16.5, y0 as f32 + 54.0, 3.0, rgb(70, 72, 84));
                }
                Theme::Dungeon if h % 6 == 3 => {
                    // moss
                    for k in 0..40 {
                        let x = x0 + (hash(k, col) % 32) as i32;
                        let y = y0 + 60 + (hash(col, k) % 30) as i32;
                        blend(pb, x, y, rgb(40, 110, 50), 0.55);
                    }
                }
                Theme::Moorish if h % 4 == 0 && t != Tile::Window => {
                    paint_arch(pb, x0 + 6, y0 + 14, 20, 46, rgb(40, 30, 50));
                }
                Theme::ShipHold if col % 5 == 2 => {
                    // structural rib
                    pb.rect_with(x0 + 10, y0, 12, CH, |x, y| shade(m.stone[1], 0.85 + 0.15 * ((x - x0 - 10) as f32 / 12.0) + noise(x, y) * 0.05));
                    pb.rect(x0 + 10, y0, 1, CH, shade(m.stone[3], 1.0));
                    for k in [20, 60, 90] {
                        pb.circle(x0 as f32 + 16.0, (y0 + k) as f32, 1.6, rgb(40, 40, 46));
                    }
                }
                Theme::ShipHold if h % 7 == 1 => {
                    // coil of rope hanging on a peg
                    pb.rect(x0 + 15, y0 + 20, 3, 4, rgb(60, 40, 20));
                    for k in 0..4 {
                        let rr = 9.0 - k as f32 * 1.5;
                        for a in 0..40 {
                            let ang = a as f32 / 40.0 * 6.283;
                            let (px, py) = (x0 as f32 + 16.0 + ang.cos() * rr, y0 as f32 + 36.0 + ang.sin() * rr * 1.2);
                            pb.set(px as i32, py as i32, if k % 2 == 0 { rgb(186, 156, 100) } else { rgb(150, 120, 72) });
                        }
                    }
                }
                Theme::CityWall if r == 0 && col % 2 == 0 => {
                    // merlons of the city wall standing against the sky
                    pb.rect_with(x0 + 4, CH - 18, 20, 18, |x, y| masonry(x, y, &m.stone, m.mortar, 10, 6, 5));
                }
                _ => {}
            }
        }
    }
    if th == Theme::CityWall {
        // wall walk line under the merlons
        pb.rect_with(0, CH - 4, RW, 4, |x, y| shade(m.stone[2], 0.9 + noise(x, y) * 0.1));
    }
}

fn paint_arch(pb: &mut PixBuf, x: i32, y: i32, w: i32, h: i32, inner: Rgb) {
    let r = w as f32 / 2.0 + 2.0;
    let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + r);
    let frame = rgb(236, 228, 206);
    for yy in (y - 4)..(y + h) {
        for xx in (x - 3)..(x + w + 3) {
            let (dx, dy) = (xx as f32 - cx, yy as f32 - cy);
            let in_circle = dx * dx + dy * dy <= (r + 2.0) * (r + 2.0);
            let below = (yy as f32) > cy && xx >= x - 3 && xx < x + w + 3;
            if in_circle || below {
                pb.put(xx, yy, frame);
            }
        }
    }
    for yy in (y - 2)..(y + h) {
        for xx in x..(x + w) {
            let (dx, dy) = (xx as f32 - cx, yy as f32 - cy);
            let in_circle = dx * dx + dy * dy <= r * r;
            let below = (yy as f32) > cy;
            if in_circle || below {
                let k = (yy - y) as f32 / h as f32;
                pb.put(xx, yy, mix(shade(inner, 1.6), inner, k));
            }
        }
    }
}

fn paint_wall(pb: &mut PixBuf, m: &Mat, x0: i32, y0: i32, seed: i32, lopen: bool, ropen: bool, topen: bool) {
    let (bw, bh) = (m.block.0.max(16), m.block.1.max(10));
    for y in y0..y0 + CH {
        for x in x0..x0 + CW {
            let mut p = masonry(x, y, &m.stone, m.mortar, bw, bh, seed + 101);
            if lopen && x - x0 < 2 {
                p = shade(p, 1.25);
            }
            if ropen && x0 + CW - x <= 3 {
                p = shade(p, 0.6);
            }
            if topen && y - y0 < 3 {
                p = shade(p, 1.3);
            }
            pb.put(x, y, p);
        }
    }
}

fn paint_slab(pb: &mut PixBuf, th: Theme, m: &Mat, x0: i32, y: i32, lcap: bool, rcap: bool) {
    // top lip (seen slightly from above)
    for k in 0..5 {
        let f = 1.15 - k as f32 * 0.08;
        for x in x0..x0 + CW {
            let n = noise(x * 3, y + k) * 0.08;
            pb.put(x, y + k, shade(m.top, f - n));
        }
    }
    // front face
    for yy in y + 5..y + 16 {
        for x in x0..x0 + CW {
            let p = match th {
                Theme::Moorish => {
                    let grout = (x - x0) % 16 == 0 || yy == y + 5;
                    if grout { rgb(230, 214, 190) } else { shade(m.face[((x / 16) % 2) as usize], 0.95 + noise(x, yy) * 0.1) }
                }
                Theme::ShipHold | Theme::ShipDeck => {
                    let seam = (yy - y) % 5 == 0;
                    let nail = (x - x0) % 16 == 3 && (yy - y) % 5 == 2;
                    if nail {
                        rgb(40, 40, 46)
                    } else if seam {
                        m.mortar
                    } else {
                        shade(m.face[1], 0.9 + noise(x / 3, yy) * 0.2)
                    }
                }
                _ => masonry(x, yy - 5, &m.face, m.mortar, 16, 11, 7),
            };
            let depth = 1.0 - (yy - y - 5) as f32 * 0.03;
            pb.put(x, yy, shade(p, depth));
        }
    }
    pb.rect(x0, y + 15, CW, 1, shade(m.mortar, 0.7));
    if lcap {
        pb.rect(x0, y, 2, 16, shade(m.top, 0.55));
        pb.set(x0, y, 0);
    }
    if rcap {
        pb.rect(x0 + CW - 2, y, 2, 16, shade(m.top, 0.45));
        pb.set(x0 + CW - 1, y, 0);
    }
}

fn paint_stakes(pb: &mut PixBuf, x0: i32, y: i32) {
    for k in 0..3 {
        let sx = x0 + 4 + k * 10;
        for h in 0..22 {
            let lean = h / 4;
            let w = if h > 16 { 1 } else { 2 };
            for dx in -w..=w {
                let p = if dx < 0 { rgb(170, 120, 70) } else { rgb(120, 80, 44) };
                pb.set(sx + dx + lean, y - h, p);
            }
        }
    }
}

fn paint_shutters(pb: &mut PixBuf, x: i32, y: i32) {
    pb.rect(x - 2, y - 2, 24, 30, rgb(240, 236, 228));
    pb.rect(x + 3, y + 2, 14, 22, rgb(40, 34, 40));
    pb.rect(x + 9, y + 2, 2, 22, rgb(200, 196, 186));
    for (sx, w) in [(x - 3, 6), (x + 17, 6)] {
        for yy in 0..24 {
            pb.rect(sx, y + yy, w, 1, if yy % 3 == 0 { rgb(30, 90, 50) } else { rgb(46, 120, 70) });
        }
    }
    pb.rect(x - 4, y + 24, 28, 3, rgb(196, 190, 176));
}

fn paint_spikes(pb: &mut PixBuf, x0: i32, y: i32) {
    pb.rect(x0 + 2, y - 2, CW - 4, 2, rgb(80, 80, 90));
    for k in 0..4 {
        let sx = x0 + 4 + k * 7;
        for h in 0..16 {
            let w = (3 - h / 6).max(0);
            for dx in -w..=w {
                let col = if dx < 0 { c::STEEL_HI } else if dx == 0 { c::STEEL } else { c::STEEL_DK };
                pb.set(sx + dx + 1, y - 2 - h, col);
            }
        }
        pb.set(sx + 1, y - 18, rgb(140, 30, 30));
    }
}

fn paint_door(pb: &mut PixBuf, m: &Mat, x0: i32, slab: i32) {
    let (dx, w, h) = (x0 - 22, 76, 84);
    let top = slab - h;
    let cx = dx as f32 + w as f32 / 2.0;
    // stone arch frame
    for y in top - 14..slab {
        for x in dx - 8..dx + w + 8 {
            let ddx = x as f32 - cx;
            let ddy = y as f32 - (top + 24) as f32;
            if y >= top + 24 || ddx * ddx + ddy * ddy <= (w as f32 / 2.0 + 8.0).powi(2) {
                pb.put(x, y, masonry(x, y, &m.stone, m.mortar, 12, 10, 77));
            }
        }
    }
    // wooden doors
    for y in top..slab {
        for x in dx..dx + w {
            let ddx = x as f32 - cx;
            let ddy = y as f32 - (top + 24) as f32;
            if y >= top + 24 || ddx * ddx + ddy * ddy <= (w as f32 / 2.0).powi(2) {
                let plank = (x - dx) % 9 == 0;
                let mut p = if plank { rgb(60, 30, 14) } else { shade(rgb(130, 74, 36), 0.9 + noise(x / 2, y) * 0.2) };
                if (x - dx - w / 2).abs() <= 1 {
                    p = rgb(40, 20, 10);
                }
                if [top + 30, slab - 20].iter().any(|&b| (y - b).abs() <= 2) {
                    p = if (x - dx) % 9 == 4 { c::STEEL_HI } else { rgb(54, 54, 62) };
                }
                pb.put(x, y, p);
            }
        }
    }
    for side in [-1.0, 1.0] {
        pb.circle(cx + side * 7.0, (slab - 40) as f32, 3.0, c::GOLD_DK);
        pb.circle(cx + side * 7.0, (slab - 40) as f32, 1.5, rgb(60, 30, 14));
    }
}

fn paint_mast(pb: &mut PixBuf, x0: i32, slab: i32) {
    let mx = x0 + 10;
    for y in 0..slab {
        for x in mx..mx + 12 {
            let f = 0.7 + 0.5 * (((x - mx) as f32 / 12.0) * 3.14).sin();
            pb.put(x, y, shade(rgb(120, 78, 40), f));
        }
    }
    for k in [40, 150, 260] {
        if k < slab {
            pb.rect(mx - 1, k, 14, 3, rgb(60, 60, 66));
        }
    }
    // yard + furled-out sail with the cross of the Order of Christ
    let yard_y = 18;
    pb.line(mx as f32 - 80.0, yard_y as f32 + 30.0, mx as f32 + 90.0, yard_y as f32 - 6.0, 3.0, rgb(90, 58, 30));
    for y in 0..150 {
        let t = y as f32 / 150.0;
        let left = mx as f32 - 70.0 + t * 40.0;
        let right = mx as f32 + 80.0 - t * 70.0 + (t * 3.0).sin() * 10.0;
        let ty = yard_y + 24 + y - (t * 20.0) as i32;
        for x in left as i32..right as i32 {
            let u = (x as f32 - left) / (right - left).max(1.0);
            let f = 0.86 + 0.18 * (u * 3.14).sin();
            pb.put(x, ty, shade(rgb(244, 236, 216), f));
        }
    }
    let (cx, cy) = (mx + 2, yard_y + 128);
    pb.rect(cx - 5, cy - 22, 11, 44, c::B_RED);
    pb.rect(cx - 20, cy - 5, 41, 11, c::B_RED);
    pb.rect(cx - 1, cy - 18, 3, 36, rgb(250, 240, 230));
    pb.rect(cx - 16, cy - 1, 33, 3, rgb(250, 240, 230));
    // rigging
    pb.line(mx as f32 + 6.0, 0.0, mx as f32 + 160.0, slab as f32, 1.0, rgb(60, 44, 30));
    pb.line(mx as f32 + 6.0, 0.0, mx as f32 - 150.0, slab as f32, 1.0, rgb(60, 44, 30));
}

/// Static decoration that sits on a floor cell.
fn paint_decor(pb: &mut PixBuf, th: Theme, t: Tile, x0: i32, y0: i32, col: i32, row: i32) {
    let fy = y0 + SLAB;
    match t {
        Tile::Torch => {
            if th.is_ship() {
                // lantern frame (the flame is animated)
                pb.rect(x0 + 15, y0 + 22, 2, 8, rgb(50, 50, 56));
                pb.rect(x0 + 10, y0 + 30, 12, 2, c::GOLD_DK);
                pb.rect(x0 + 10, y0 + 32, 12, 16, rgb(60, 44, 24));
                pb.rect(x0 + 12, y0 + 33, 8, 13, rgb(255, 210, 120));
                pb.rect(x0 + 9, y0 + 48, 14, 2, c::GOLD_DK);
            } else {
                pb.rect(x0 + 14, y0 + 40, 4, 18, rgb(60, 44, 28));
                pb.rect(x0 + 10, y0 + 38, 12, 3, rgb(70, 70, 80));
                pb.rect(x0 + 12, y0 + 30, 8, 9, rgb(56, 56, 64));
            }
        }
        Tile::Window => match th {
            Theme::ShipHold | Theme::ShipDeck => {
                let (cx, cy) = (x0 as f32 + 16.0, y0 as f32 + 44.0);
                pb.circle(cx, cy, 11.0, c::GOLD_DK);
                pb.circle(cx, cy, 9.0, c::GOLD);
                for yy in -8..=8 {
                    for xx in -8..=8 {
                        if xx * xx + yy * yy <= 56 {
                            let p = if yy < 1 { mix(rgb(120, 180, 230), rgb(200, 230, 250), (yy + 8) as f32 / 9.0) } else { rgb(30, 90, 150) };
                            pb.put(cx as i32 + xx, cy as i32 + yy, p);
                        }
                    }
                }
                pb.set(cx as i32 - 4, cy as i32 - 4, c::B_WHITE);
            }
            Theme::Moorish => paint_arch(pb, x0 + 5, y0 + 18, 22, 48, rgb(30, 40, 90)),
            Theme::Bakery | Theme::Village => paint_shutters(pb, x0 + 6, y0 + 26),
            Theme::Dungeon => {
                pb.rect(x0 + 8, y0 + 16, 16, 18, rgb(20, 20, 26));
                pb.rect(x0 + 10, y0 + 18, 12, 14, rgb(22, 30, 70));
                for k in 0..3 {
                    pb.rect(x0 + 11 + k * 4, y0 + 18, 2, 14, rgb(80, 80, 92));
                }
            }
            _ => {
                pb.rect(x0 + 6, y0 + 20, 20, 52, shade(rgb(150, 140, 130), 0.9));
                pb.rect(x0 + 9, y0 + 26, 14, 44, rgb(14, 16, 44));
                pb.circle(x0 as f32 + 16.0, y0 as f32 + 27.0, 7.0, rgb(14, 16, 44));
                pb.rect(x0 + 15, y0 + 22, 2, 48, rgb(90, 84, 80));
                pb.set(x0 + 12, y0 + 34, c::B_WHITE);
            }
        },
        Tile::Pillar if th == Theme::Battlefield => {
            // a lance planted in the ground with a Portuguese pennant
            pb.rect(x0 + 15, y0 + 6, 3, SLAB - 6, rgb(110, 76, 40));
            pb.rect(x0 + 15, y0 + 2, 3, 5, c::STEEL);
            for y in 0..14 {
                let w = 18 - y;
                pb.rect(x0 + 18, y0 + 10 + y, w, 1, if y < 7 { rgb(240, 240, 232) } else { c::AZUL });
            }
        }
        Tile::Pillar if th == Theme::Village => {
            // stone wayside cross (cruzeiro)
            let stone = rgb(190, 186, 176);
            pb.rect(x0 + 8, fy - 8, 16, 8, shade(stone, 0.85));
            pb.rect(x0 + 13, y0 + 20, 6, SLAB - 28, stone);
            pb.rect(x0 + 6, y0 + 30, 20, 5, stone);
            pb.rect(x0 + 13, y0 + 20, 2, SLAB - 28, shade(stone, 1.15));
        }
        Tile::Oven => {
            // brick bread oven with a dark mouth (the fire is animated)
            let (ox, ow, oh) = (x0 - 10, 52, 58);
            let cx = ox as f32 + ow as f32 / 2.0;
            for y in fy - oh..fy {
                for x in ox..ox + ow {
                    let dx = (x as f32 - cx) / (ow as f32 / 2.0);
                    let dy = (fy - y) as f32 / oh as f32;
                    if dx * dx + (dy * 0.9).powi(4) * 1.4 <= 1.0 || dy < 0.45 {
                        pb.put(x, y, masonry(x, y, &[rgb(150, 70, 44), rgb(170, 84, 52), rgb(130, 60, 40)], rgb(80, 40, 30), 10, 6, 9));
                    }
                }
            }
            for y in fy - 26..fy {
                for x in ox + 16..ox + ow - 16 {
                    let dx = (x as f32 - cx) / 10.0;
                    let dy = (fy - 14 - y) as f32 / 12.0;
                    if y > fy - 14 || dx * dx + dy * dy <= 1.0 {
                        pb.put(x, y, rgb(26, 12, 8));
                    }
                }
            }
            pb.rect(ox + 12, fy - 4, ow - 24, 4, rgb(90, 50, 30));
        }
        Tile::Pillar if !th.is_deck() => {
            let (w, base) = match th {
                Theme::Moorish => (10, rgb(238, 234, 222)),
                Theme::ShipHold => (12, rgb(110, 70, 38)),
                _ => (16, mat(th).stone[2]),
            };
            let px = x0 + (CW - w) / 2;
            for y in y0..fy {
                for x in px..px + w {
                    let u = (x - px) as f32 / w as f32;
                    let f = 0.62 + 0.55 * (u * 3.14).sin() - if u > 0.7 { 0.1 } else { 0.0 };
                    pb.put(x, y, shade(base, f + noise(x, y) * 0.05));
                }
            }
            let cap = if th == Theme::Moorish { c::GOLD } else { shade(base, 1.15) };
            pb.rect(px - 3, y0, w + 6, 6, cap);
            pb.rect(px - 3, fy - 6, w + 6, 6, shade(base, 0.9));
            if th == Theme::ShipHold {
                pb.circle((px + w / 2) as f32, (y0 + 40) as f32, 1.5, rgb(40, 40, 46));
            }
        }
        Tile::Barrel => {
            let (bx, bw, bh) = (x0 + 4, 24, 28);
            for y in fy - bh..fy {
                let bulge = (((y - (fy - bh)) as f32 / bh as f32) * 3.14).sin();
                let w = bw - 4 + (bulge * 4.0) as i32;
                let off = (bw - w) / 2;
                for x in 0..w {
                    let u = x as f32 / w as f32;
                    let stave = x % 5 == 0;
                    let mut p = shade(rgb(140, 90, 46), 0.6 + 0.6 * (u * 3.14).sin());
                    if stave {
                        p = shade(p, 0.8);
                    }
                    let ly = y - (fy - bh);
                    if ly == 5 || ly == 6 || ly == bh - 7 || ly == bh - 6 {
                        p = shade(rgb(80, 80, 90), 0.7 + 0.5 * (u * 3.14).sin());
                    }
                    pb.put(bx + off + x, y, p);
                }
            }
            pb.ellipse(bx as f32 + 12.0, (fy - bh) as f32, 10.0, 2.5, rgb(170, 120, 70));
            let _ = (col, row);
        }
        _ => {}
    }
}
