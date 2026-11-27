//! Tiles, rooms and the level "Castelo de Guimarães, 1128".
//!
//! Each room is 16 columns x 3 rows. A cell is 16 px wide and 56 px tall;
//! the floor slab sits at the bottom 8 px of each cell.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Empty,
    Floor,
    Wall,
    Spikes,
    Loose,
    Gate,
    Locked,
    Plate,
    Door,
    Torch,
    Window,
    Pillar,
}

impl Tile {
    fn from_char(ch: char) -> Tile {
        match ch {
            ' ' => Tile::Empty,
            '_' => Tile::Floor,
            '#' => Tile::Wall,
            '^' => Tile::Spikes,
            '~' => Tile::Loose,
            '|' => Tile::Gate,
            'L' => Tile::Locked,
            'p' => Tile::Plate,
            'D' => Tile::Door,
            't' => Tile::Torch,
            'w' => Tile::Window,
            'P' => Tile::Pillar,
            other => panic!("unknown tile char {other:?}"),
        }
    }
    pub fn is_floor(self) -> bool {
        self != Tile::Empty
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Dungeon,
    Hall,
    Rampart,
    Keep,
}

#[derive(Clone)]
pub struct Room {
    pub name: &'static str,
    pub theme: Theme,
    pub gx: i32,
    pub gy: i32,
    pub tiles: [[Tile; 16]; 3],
    /// Gate opening 0 = closed .. 1 = open; for plates: 1 = pressed.
    pub open: [[f32; 16]; 3],
    pub open_target: [[f32; 16]; 3],
    /// Loose floor timers (0 = untouched).
    pub loose_t: [[f32; 16]; 3],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemKind {
    Sword,
    Key,
    Potion,
    LifePotion,
    Banner,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub room: usize,
    pub col: i32,
    pub row: i32,
    pub kind: ItemKind,
    pub taken: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Guard,
    Captain,
    Count,
}

#[derive(Clone, Debug)]
pub struct Spawn {
    pub room: usize,
    pub col: i32,
    pub row: i32,
    pub kind: EnemyKind,
}

#[derive(Clone, Debug)]
pub struct PlateLink {
    pub room: usize,
    pub col: i32,
    pub row: i32,
    pub gate_room: usize,
    pub gate_col: i32,
    pub gate_row: i32,
}

#[derive(Clone)]
pub struct Level {
    #[allow(dead_code)]
    pub title: &'static str,
    pub rooms: Vec<Room>,
    pub items: Vec<Item>,
    pub spawns: Vec<Spawn>,
    pub links: Vec<PlateLink>,
    pub start: (usize, i32, i32),
}

fn room(name: &'static str, theme: Theme, gx: i32, gy: i32, rows: [&str; 3]) -> Room {
    let mut tiles = [[Tile::Empty; 16]; 3];
    for (r, s) in rows.iter().enumerate() {
        let chars: Vec<char> = s.chars().collect();
        assert_eq!(chars.len(), 16, "room {name} row {r} must be 16 chars: {s:?}");
        for (cidx, ch) in chars.iter().enumerate() {
            tiles[r][cidx] = Tile::from_char(*ch);
        }
    }
    Room {
        name,
        theme,
        gx,
        gy,
        tiles,
        open: [[0.0; 16]; 3],
        open_target: [[0.0; 16]; 3],
        loose_t: [[0.0; 16]; 3],
    }
}

impl Level {
    pub fn room_at(&self, gx: i32, gy: i32) -> Option<usize> {
        self.rooms.iter().position(|r| r.gx == gx && r.gy == gy)
    }

    pub fn neighbor(&self, room: usize, dx: i32, dy: i32) -> Option<usize> {
        let r = &self.rooms[room];
        self.room_at(r.gx + dx, r.gy + dy)
    }

    /// Resolve a (possibly out-of-range) cell into (room, col, row).
    pub fn resolve(&self, room: usize, col: i32, row: i32) -> Option<(usize, i32, i32)> {
        let (mut rm, mut c, mut r) = (room, col, row);
        if c < 0 {
            rm = self.neighbor(rm, -1, 0)?;
            c += 16;
        } else if c > 15 {
            rm = self.neighbor(rm, 1, 0)?;
            c -= 16;
        }
        if r < 0 {
            rm = self.neighbor(rm, 0, -1)?;
            r += 3;
        } else if r > 2 {
            rm = self.neighbor(rm, 0, 1)?;
            r -= 3;
        }
        if !(0..16).contains(&c) || !(0..3).contains(&r) {
            return None;
        }
        Some((rm, c, r))
    }

    /// Tile lookup; outside the map everything is solid wall.
    pub fn tile(&self, room: usize, col: i32, row: i32) -> Tile {
        match self.resolve(room, col, row) {
            Some((rm, c, r)) => self.rooms[rm].tiles[r as usize][c as usize],
            None => Tile::Wall,
        }
    }

    pub fn is_floor(&self, room: usize, col: i32, row: i32) -> bool {
        self.tile(room, col, row).is_floor()
    }

    /// Does this cell block horizontal movement?
    pub fn blocks(&self, room: usize, col: i32, row: i32) -> bool {
        match self.resolve(room, col, row) {
            None => true,
            Some((rm, c, r)) => {
                let t = self.rooms[rm].tiles[r as usize][c as usize];
                match t {
                    Tile::Wall => true,
                    Tile::Gate | Tile::Locked => self.rooms[rm].open[r as usize][c as usize] < 0.75,
                    _ => false,
                }
            }
        }
    }

    pub fn set_open(&mut self, room: usize, col: i32, row: i32, v: f32) {
        self.rooms[room].open_target[row as usize][col as usize] = v;
    }

    pub fn update(&mut self, dt: f32) {
        for rm in self.rooms.iter_mut() {
            for r in 0..3 {
                for c in 0..16 {
                    let t = rm.open_target[r][c];
                    let o = &mut rm.open[r][c];
                    if *o < t {
                        *o = (*o + dt * 0.9).min(t);
                    } else if *o > t {
                        *o = (*o - dt * 3.0).max(t);
                    }
                }
            }
        }
    }
}

/// Mission 1: Castelo de Guimarães, 24 June 1128.
///
/// Map (gx, gy):
///   y0:  K0 Muralha Oeste | K1 Adarve       | K2 Torre de Menagem | K3 Porta do Castelo
///   y1:  H0 Torre Velha   | H1 Armaria      | H2 Capela           | H3 Grande Salão
///   y2:  D0 Masmorra      | D1 Corredor     | D2 Sala da Espada   | D3 Portão de Ferro
pub fn guimaraes() -> Level {
    use Theme::*;
    let rooms = vec![
        // ---- dungeon (gy = 2)
        room("MASMORRA", Dungeon, 0, 2, [
            "################",
            "#___t____  _____",
            "#__t___________#",
        ]),
        room("CORREDOR DAS GRADES", Dungeon, 1, 2, [
            "################",
            "___^____~___  __",
            "#_____t______P__",
        ]),
        room("SALA DA ESPADA", Dungeon, 2, 2, [
            "###### ____p ###",
            "__ _____________",
            "______t________#",
        ]),
        room("PORTÃO DE FERRO", Dungeon, 3, 2, [
            "########  ______",
            "____|___________",
            "################",
        ]),
        // ---- castle halls (gy = 1)
        room("TORRE VELHA", Hall, 0, 1, [
            "#______ ________",
            "#___t___________",
            "################",
        ]),
        room("ARMARIA", Hall, 1, 1, [
            "################",
            "___ ____~~______",
            "#___t___________",
        ]),
        room("CAPELA", Hall, 2, 1, [
            "################",
            "_____t______  ##",
            "____^^____~_____",
        ]),
        room("GRANDE SALÃO", Hall, 3, 1, [
            "################",
            "################",
            "_P___t___P___ __",
        ]),
        // ---- ramparts and keep (gy = 0)
        room("MURALHA OESTE", Rampart, 0, 0, [
            "                ",
            "#___ ___________",
            "#__ ____t_______",
        ]),
        room("ADARVE", Rampart, 1, 0, [
            "                ",
            "_____^^____L____",
            "_______t_______#",
        ]),
        room("TORRE DE MENAGEM", Keep, 2, 0, [
            "################",
            "_P____t____P____",
            "################",
        ]),
        room("PORTA DO CASTELO", Keep, 3, 0, [
            "################",
            "_____t______D___",
            "################",
        ]),
    ];

    let items = vec![
        Item { room: 0, col: 2, row: 1, kind: ItemKind::Potion, taken: false },
        Item { room: 2, col: 9, row: 0, kind: ItemKind::Sword, taken: false },
        Item { room: 5, col: 1, row: 2, kind: ItemKind::Key, taken: false },
        Item { room: 6, col: 1, row: 2, kind: ItemKind::Potion, taken: false },
        Item { room: 4, col: 13, row: 0, kind: ItemKind::LifePotion, taken: false },
        Item { room: 8, col: 2, row: 1, kind: ItemKind::Banner, taken: false },
        Item { room: 9, col: 13, row: 2, kind: ItemKind::Potion, taken: false },
    ];

    let spawns = vec![
        Spawn { room: 7, col: 5, row: 2, kind: EnemyKind::Guard },
        Spawn { room: 6, col: 8, row: 1, kind: EnemyKind::Guard },
        Spawn { room: 4, col: 10, row: 1, kind: EnemyKind::Captain },
        Spawn { room: 8, col: 12, row: 2, kind: EnemyKind::Guard },
        Spawn { room: 9, col: 10, row: 2, kind: EnemyKind::Guard },
        Spawn { room: 10, col: 11, row: 1, kind: EnemyKind::Count },
    ];

    let links = vec![PlateLink { room: 2, col: 11, row: 0, gate_room: 3, gate_col: 4, gate_row: 1 }];

    Level { title: "CASTELO DE GUIMARÃES - 1128", rooms, items, spawns, links, start: (0, 3, 2) }
}
