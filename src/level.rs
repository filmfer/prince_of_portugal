//! Tiles, rooms, missions.
//!
//! Each room is 16 columns x 3 rows. A cell is 16 logical px wide and 56 tall;
//! the floor slab sits at the bottom 8 px of each cell.
//!
//! Room legend: ' ' empty   '_' floor   '#' wall      '^' spikes   '~' loose floor
//!              '|' gate    'L' locked  'p' plate     'D' exit     't' torch/lantern
//!              'w' window  'P' pillar/post/mast/cross 'b' barrels   'o' oven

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
    Barrel,
    Oven,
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
            'b' => Tile::Barrel,
            'o' => Tile::Oven,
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
    CityWall,
    Moorish,
    ShipHold,
    ShipDeck,
    StormDeck,
    Convent,
    Battlefield,
    Bakery,
    Village,
    Sintra,
}

impl Theme {
    pub fn is_ship(self) -> bool {
        matches!(self, Theme::ShipHold | Theme::ShipDeck | Theme::StormDeck)
    }
    pub fn is_deck(self) -> bool {
        matches!(self, Theme::ShipDeck | Theme::StormDeck)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Faction {
    Galicia,
    Lisbon,
    Mutineers,
    Ceuta,
    Almohad,
    Castile,
    Phantoms,
}

pub const FACTIONS: [Faction; 7] =
    [Faction::Galicia, Faction::Lisbon, Faction::Mutineers, Faction::Ceuta, Faction::Almohad, Faction::Castile, Faction::Phantoms];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllyKind {
    Templar,
    Padeira,
    Crusader,
}

/// A friendly character who fights the enemies of their room.
#[derive(Clone, Debug)]
pub struct AllySpawn {
    pub room: usize,
    pub col: i32,
    pub row: i32,
    pub kind: AllyKind,
    pub greet: &'static str,
    pub thanks: &'static str,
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
    /// Bumped whenever tiles change, so cached room pictures get repainted.
    pub version: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ItemKind {
    Sword,
    Key,
    Potion,
    LifePotion,
    Banner,
    Astrolabe,
    Chart,
    Seal,
    Compass,
    Padrao,
    Relic,
    Standard,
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
    Boss,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Req {
    Item(ItemKind),
    Boss,
    /// Every enemy that starts in this room must be defeated.
    ClearRoom(usize),
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub struct TaskDef {
    pub text: &'static str,
    pub req: Req,
}

#[derive(Clone)]
pub struct Level {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub briefing: &'static str,
    pub intro: &'static str,
    pub victory: [&'static str; 2],
    pub boss_name: &'static str,
    pub faction: Faction,
    pub rooms: Vec<Room>,
    pub items: Vec<Item>,
    pub spawns: Vec<Spawn>,
    pub links: Vec<PlateLink>,
    pub start: (usize, i32, i32),
    pub start_sword: bool,
    pub tasks: Vec<TaskDef>,
    pub allies: Vec<AllySpawn>,
    /// Drawing scale of the boss (the giant Adamastor is bigger).
    pub boss_scale: f32,
    /// Storm at sea: rain, lightning and wind gusts on deck.
    pub storm: bool,
}

pub fn room(name: &'static str, theme: Theme, gx: i32, gy: i32, rows: [&str; 3]) -> Room {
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
        version: 0,
    }
}

pub fn item(room: usize, col: i32, row: i32, kind: ItemKind) -> Item {
    Item { room, col, row, kind, taken: false }
}
pub fn spawn(room: usize, col: i32, row: i32, kind: EnemyKind) -> Spawn {
    Spawn { room, col, row, kind }
}
pub fn task(text: &'static str, req: Req) -> TaskDef {
    TaskDef { text, req }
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

/// Missions in chronological order.
pub const MISSION_COUNT: usize = 8;

pub fn mission(n: usize) -> Level {
    match n {
        0 => crate::missions::guimaraes(),
        1 => crate::missions::lisboa(),
        2 => crate::missions::tomar(),
        3 => crate::missions::aljubarrota(),
        4 => crate::missions::ceuta(),
        5 => crate::missions::caravela(),
        6 => crate::missions::cabo(),
        _ => crate::missions::lisboa_sintra(),
    }
}
