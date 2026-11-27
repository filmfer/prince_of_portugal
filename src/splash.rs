//! Splash ("loading screen") picture of the castle of Guimarães, and the world map.
use crate::pix::{c, hash, PixBuf};
use crate::sprites::{look_afonso, poses, render_figure, F_VICTORY};

fn battlements(b: &mut PixBuf, x0: i32, x1: i32, y: i32, col: u8) {
    let mut x = x0;
    while x < x1 {
        b.rect(x, y - 4, 4, 4, col);
        x += 7;
    }
}

fn tower(b: &mut PixBuf, x: i32, w: i32, top: i32, bottom: i32, col: u8) {
    b.rect(x, top, w, bottom - top, col);
    // mortar
    let mut y = top + 3;
    let mut row = 0;
    while y < bottom {
        b.rect(x, y, w, 1, c::BLACK);
        let off = if row % 2 == 0 { 2 } else { 5 };
        let mut xx = x + off;
        while xx < x + w {
            b.rect(xx, y - 3, 1, 3, c::BLACK);
            xx += 7;
        }
        y += 4;
        row += 1;
    }
    battlements(b, x, x + w, top, col);
}

/// The 256x192 title picture.
pub fn splash_picture() -> PixBuf {
    let mut b = PixBuf::new(256, 192, c::BLACK);
    // stars
    for i in 0..90 {
        let h = hash(i, 7);
        let x = (h % 256) as i32;
        let y = 36 + ((h >> 8) % 90) as i32;
        b.set(x, y, if i % 4 == 0 { c::B_WHITE } else { c::WHITE });
    }
    // crescent moon
    b.circle(222.0, 52.0, 10.0, c::B_YELLOW);
    b.circle(227.0, 48.0, 9.0, c::BLACK);

    // hill
    for x in 0..256 {
        let top = 150 + ((x as f32 * 0.035).sin() * 5.0) as i32 - if (70..190).contains(&x) { 4 } else { 0 };
        b.rect(x, top, 1, 192 - top, c::GREEN);
        b.set(x, top, c::B_GREEN);
        if hash(x, 3) % 5 == 0 {
            b.set(x, top + 2 + (hash(x, 9) % 20) as i32, c::B_GREEN);
        }
    }

    // castle walls and towers (Guimarães: a keep inside a ring of square towers)
    let wall = c::WHITE;
    tower(&mut b, 70, 120, 120, 148, wall);
    tower(&mut b, 60, 16, 102, 148, wall);
    tower(&mut b, 98, 14, 108, 148, wall);
    tower(&mut b, 150, 14, 106, 148, wall);
    tower(&mut b, 186, 16, 100, 148, wall);
    // keep (Torre de Menagem)
    tower(&mut b, 117, 26, 70, 148, c::B_WHITE);
    // slit windows
    for &(x, y) in &[(67, 112), (104, 118), (156, 116), (193, 110), (129, 82), (129, 100), (122, 92), (136, 92)] {
        b.rect(x, y, 1, 5, c::BLACK);
    }
    // gate
    b.circle(130.0, 136.0, 6.0, c::BLACK);
    b.rect(124, 136, 13, 12, c::BLACK);
    for k in 0..3 {
        b.rect(126 + k * 4, 131, 1, 17, c::YELLOW);
    }
    // banner of Afonso Henriques on the keep: white with a blue cross
    b.rect(140, 48, 1, 18, c::B_YELLOW);
    b.rect(141, 49, 15, 11, c::B_WHITE);
    b.rect(147, 49, 2, 11, c::B_BLUE);
    b.rect(141, 53, 15, 2, c::B_BLUE);

    // Afonso with his sword raised
    let fig = render_figure(&look_afonso(true), &poses()[F_VICTORY]);
    b.blit(&fig, 6, 106);

    // title
    b.text_centered("PRINCE OF PORTUGAL", 7, 2, c::RED);
    b.text_centered("PRINCE OF PORTUGAL", 6, 2, c::B_YELLOW);
    b.text_centered("O PRÍNCIPE DE PORTUGAL", 25, 1, c::B_CYAN);
    b.text_centered("AFONSO HENRIQUES", 160, 1, c::B_WHITE);
    b.text_centered("GUIMARÃES - 1128", 171, 1, c::B_YELLOW);
    b
}

// ---------------------------------------------------------------------------
// World map for the voyages of the caravel
// ---------------------------------------------------------------------------

/// Stylised Atlantic / Indian ocean map, 32x18 cells of 8 px.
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
    pub available: bool,
}

pub fn missions() -> Vec<Mission> {
    vec![
        Mission { name: "1 GUIMARÃES 1128 - THE FIRST CASTLE", cell: (14, 4), available: true },
        Mission { name: "2 LISBOA 1147 - THE GREAT SIEGE", cell: (13, 5), available: false },
        Mission { name: "3 ABOARD THE CARAVEL - MUTINY", cell: (11, 7), available: false },
        Mission { name: "4 CEUTA - THE AFRICAN FORTRESS", cell: (15, 5), available: false },
        Mission { name: "5 CAPE OF STORMS", cell: (19, 17), available: false },
        Mission { name: "6 CALICUT - THE SPICE PALACE", cell: (29, 9), available: false },
        Mission { name: "7 TERRA DE VERA CRUZ", cell: (9, 12), available: false },
    ]
}

pub fn world_map() -> PixBuf {
    let mut b = PixBuf::new(256, 144, c::BLUE);
    for (r, row) in WORLD.iter().enumerate() {
        for (cidx, ch) in row.chars().enumerate() {
            let (x, y) = (cidx as i32 * 8, r as i32 * 8);
            if ch == '#' {
                b.rect(x, y, 8, 8, c::GREEN);
                if hash(cidx as i32, r as i32) % 3 == 0 {
                    b.set(x + 3, y + 3, c::B_GREEN);
                }
            } else if hash(cidx as i32 * 5, r as i32) % 4 == 0 {
                // waves
                b.rect(x + 2, y + 4, 3, 1, c::B_BLUE);
            }
        }
    }
    b
}
