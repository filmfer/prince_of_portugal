//! Gameplay: actors, physics, traps, combat and enemy AI.
use crate::level::*;
use crate::sound::Sfx;
use macroquad::rand::gen_range;

pub const ROW_H: f32 = 56.0;
pub const FLOOR_OFF: f32 = 48.0;
pub const ROOM_H: f32 = 168.0;
pub const ROOM_W: f32 = 256.0;
pub const GRAV: f32 = 520.0;

pub fn floor_y(r: i32) -> f32 {
    r as f32 * ROW_H + FLOOR_OFF
}
pub fn row_of(y: f32) -> i32 {
    (((y - 1.0) / ROW_H).floor() as i32).clamp(0, 2)
}
pub fn col_of(x: f32) -> i32 {
    (x / 16.0).floor() as i32
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum St {
    Idle,
    Run,
    Step,
    Jump,
    Fall,
    Climb,
    Crouch,
    Guard,
    Attack,
    Block,
    Hurt,
    Dead,
    Exit,
}

#[derive(Clone, Debug)]
pub struct Actor {
    pub room: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub st: St,
    pub t: f32,
    pub anim: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub fall: f32,
    pub hit_done: bool,
    pub moving: bool,
    pub kind: Option<EnemyKind>,
    pub cooldown: f32,
    pub skill: f32,
    // climb parameters (in the starting room's coordinates)
    pub cl_from: (f32, f32),
    pub cl_edge: f32,
    pub cl_to: (f32, f32),
    pub cl_room: usize,
    pub cl_row: i32,
}

impl Actor {
    pub fn new(room: usize, col: i32, row: i32, hp: i32) -> Self {
        Actor {
            room,
            x: col as f32 * 16.0 + 8.0,
            y: floor_y(row),
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            st: St::Idle,
            t: 0.0,
            anim: 0.0,
            hp,
            max_hp: hp,
            fall: 0.0,
            hit_done: false,
            moving: false,
            kind: None,
            cooldown: 1.0,
            skill: 0.0,
            cl_from: (0.0, 0.0),
            cl_edge: 0.0,
            cl_to: (0.0, 0.0),
            cl_room: room,
            cl_row: row,
        }
    }
    pub fn set(&mut self, st: St) {
        if self.st != st {
            self.st = st;
            self.t = 0.0;
        }
    }
    pub fn row(&self) -> i32 {
        row_of(self.y - 2.0)
    }
    pub fn alive(&self) -> bool {
        self.st != St::Dead
    }
    pub fn grounded(&self) -> bool {
        matches!(self.st, St::Idle | St::Run | St::Step | St::Crouch | St::Guard | St::Attack | St::Block | St::Hurt)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    #[allow(dead_code)]
    pub up: bool,
    pub up_pressed: bool,
    pub down: bool,
    pub careful: bool,
    pub attack: bool,
    pub block: bool,
}

pub struct Debris {
    pub room: usize,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Won,
    Lost,
}

pub struct Task {
    pub text: &'static str,
    pub done: bool,
}

pub struct Game {
    pub level: Level,
    pub p: Actor,
    pub enemies: Vec<Actor>,
    pub has_sword: bool,
    pub has_key: bool,
    pub has_banner: bool,
    pub trava_dead: bool,
    pub msg: String,
    pub msg_t: f32,
    pub time: f32,
    pub debris: Vec<Debris>,
    pub flash: f32,
    pub flash_col: u8,
    pub outcome: Option<Outcome>,
    pub end_t: f32,
    pub death_reason: &'static str,
    pub events: Vec<Sfx>,
    pub foe: Option<usize>,
}

impl Game {
    pub fn new() -> Self {
        let level = guimaraes();
        let (sr, sc, srow) = level.start;
        let mut p = Actor::new(sr, sc, srow, 3);
        p.facing = 1.0;
        let enemies = level
            .spawns
            .iter()
            .map(|s| {
                let (hp, skill, cd) = match s.kind {
                    EnemyKind::Guard => (3, 0.30, 1.2),
                    EnemyKind::Captain => (4, 0.50, 1.0),
                    EnemyKind::Count => (6, 0.62, 0.8),
                };
                let mut e = Actor::new(s.room, s.col, s.row, hp);
                e.kind = Some(s.kind);
                e.skill = skill;
                e.cooldown = cd;
                e.facing = -1.0;
                e
            })
            .collect();
        let mut g = Game {
            level,
            p,
            enemies,
            has_sword: false,
            has_key: false,
            has_banner: false,
            trava_dead: false,
            msg: String::new(),
            msg_t: 0.0,
            time: 0.0,
            debris: Vec::new(),
            flash: 0.0,
            flash_col: 2,
            outcome: None,
            end_t: 0.0,
            death_reason: "",
            events: Vec::new(),
            foe: None,
        };
        g.say("FIND YOUR SWORD, AFONSO!");
        g
    }

    pub fn tasks(&self) -> Vec<Task> {
        vec![
            Task { text: "RECOVER YOUR SWORD", done: self.has_sword },
            Task { text: "FIND THE KEY OF THE KEEP", done: self.has_key },
            Task { text: "TAKE THE BANNER OF PORTUGAL", done: self.has_banner },
            Task { text: "DEFEAT COUNT FERNÃO PERES DE TRAVA", done: self.trava_dead },
            Task { text: "LEAVE BY THE CASTLE GATE", done: self.outcome == Some(Outcome::Won) },
        ]
    }

    pub fn objective(&self) -> &'static str {
        self.tasks().into_iter().find(|t| !t.done).map(|t| t.text).unwrap_or("A KINGDOM IS BORN!")
    }

    pub fn say(&mut self, s: &str) {
        self.msg = s.to_string();
        self.msg_t = 3.5;
    }

    fn sfx(&mut self, s: Sfx) {
        self.events.push(s);
    }

    fn flash(&mut self, col: u8) {
        self.flash = 0.25;
        self.flash_col = col;
    }

    fn kill_player(&mut self, reason: &'static str) {
        if self.p.st == St::Dead {
            return;
        }
        self.p.hp = 0;
        self.p.set(St::Dead);
        self.p.vx = 0.0;
        self.death_reason = reason;
        self.flash(2);
        self.sfx(Sfx::Die);
    }

    fn hurt_player(&mut self, dmg: i32, from_dir: f32) {
        if !self.p.alive() {
            return;
        }
        self.p.hp -= dmg;
        self.flash(2);
        if self.p.hp <= 0 {
            self.kill_player("SLAIN BY TRAVA'S MEN");
        } else {
            self.sfx(Sfx::Hurt);
            if self.p.grounded() {
                self.p.set(St::Hurt);
                self.p.vx = from_dir * 60.0;
            }
        }
    }

    // -----------------------------------------------------------------------

    pub fn update(&mut self, inp: &Input, dt: f32) {
        self.time += dt;
        self.msg_t -= dt;
        self.flash -= dt;
        self.level.update(dt);
        self.update_loose(dt);
        self.update_debris(dt);
        self.update_player(inp, dt);
        for i in 0..self.enemies.len() {
            self.update_enemy(i, dt);
        }
        if self.p.st == St::Dead || self.p.st == St::Exit {
            self.end_t += dt;
            if self.end_t > 2.5 && self.outcome.is_none() {
                self.outcome = Some(if self.p.st == St::Exit { Outcome::Won } else { Outcome::Lost });
            }
        }
    }

    fn update_loose(&mut self, dt: f32) {
        let mut fell = Vec::new();
        for (ri, rm) in self.level.rooms.iter_mut().enumerate() {
            for r in 0..3 {
                for c in 0..16 {
                    if rm.tiles[r][c] == Tile::Loose && rm.loose_t[r][c] > 0.0 {
                        rm.loose_t[r][c] += dt;
                        if rm.loose_t[r][c] > 0.45 {
                            rm.tiles[r][c] = Tile::Empty;
                            fell.push((ri, c, r));
                        }
                    }
                }
            }
        }
        for (ri, c, r) in fell {
            self.debris.push(Debris { room: ri, x: c as f32 * 16.0 + 8.0, y: floor_y(r as i32) + 4.0, vy: 0.0 });
            self.sfx(Sfx::Gate);
        }
    }

    fn update_debris(&mut self, dt: f32) {
        let mut crashed = 0;
        let level = &self.level;
        self.debris.retain_mut(|d| {
            let old = d.y;
            d.vy += GRAV * dt;
            d.y += d.vy * dt;
            for r in 0..3 {
                let fy = floor_y(r);
                if old < fy && d.y >= fy && level.is_floor(d.room, col_of(d.x), r) {
                    crashed += 1;
                    return false;
                }
            }
            if d.y > ROOM_H {
                match level.neighbor(d.room, 0, 1) {
                    Some(n) => {
                        d.room = n;
                        d.y -= ROOM_H;
                    }
                    None => return false,
                }
            }
            true
        });
        for _ in 0..crashed {
            self.sfx(Sfx::Crash);
        }
    }

    /// Nearest living enemy the player is engaged with (same room & floor, close).
    fn find_foe(&self) -> Option<usize> {
        let p = &self.p;
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive() && e.room == p.room && e.row() == p.row() && (e.x - p.x).abs() < 96.0)
            .min_by(|a, b| (a.1.x - p.x).abs().partial_cmp(&(b.1.x - p.x).abs()).unwrap())
            .map(|(i, _)| i)
    }

    /// Move horizontally, respecting walls/gates and changing rooms. Returns false if blocked.
    fn try_move(level: &Level, a: &mut Actor, dx: f32) -> bool {
        if dx == 0.0 {
            return true;
        }
        let nx = a.x + dx;
        let row = a.row();
        let lead = nx + 4.0 * dx.signum();
        if level.blocks(a.room, col_of(lead), row) {
            return false;
        }
        a.x = nx;
        if a.x < 0.0 {
            if let Some(n) = level.neighbor(a.room, -1, 0) {
                a.room = n;
                a.x += ROOM_W;
            } else {
                a.x = 0.0;
            }
        } else if a.x >= ROOM_W {
            if let Some(n) = level.neighbor(a.room, 1, 0) {
                a.room = n;
                a.x -= ROOM_W;
            } else {
                a.x = ROOM_W - 0.1;
            }
        }
        true
    }

    fn try_climb(level: &Level, a: &mut Actor) -> bool {
        let col = col_of(a.x);
        let row = a.row();
        let (troom, trow, yoff) = if row > 0 {
            (a.room, row - 1, 0.0)
        } else {
            match level.neighbor(a.room, 0, -1) {
                Some(r) => (r, 2, -ROOM_H),
                None => return false,
            }
        };
        if level.is_floor(troom, col, trow) {
            return false; // solid ceiling above
        }
        for d in [a.facing, -a.facing] {
            let nc = col + d as i32;
            if !(0..16).contains(&nc) {
                continue;
            }
            if level.is_floor(troom, nc, trow) && !level.blocks(troom, nc, trow) {
                a.facing = d;
                let edge = if d > 0.0 { nc as f32 * 16.0 } else { (nc + 1) as f32 * 16.0 };
                a.cl_from = (a.x, a.y);
                a.cl_edge = edge;
                a.cl_to = (nc as f32 * 16.0 + 8.0, floor_y(trow) + yoff);
                a.cl_room = troom;
                a.cl_row = trow;
                a.vx = 0.0;
                a.set(St::Climb);
                return true;
            }
        }
        false
    }

    fn update_player(&mut self, inp: &Input, dt: f32) {
        self.p.t += dt;
        self.p.anim += dt;
        self.foe = self.find_foe();
        let dirx = (inp.right as i32 - inp.left as i32) as f32;

        match self.p.st {
            St::Dead | St::Exit => return,
            St::Climb => {
                self.update_climb();
                return;
            }
            St::Jump | St::Fall => {
                self.update_air(dt);
                return;
            }
            St::Hurt => {
                let vx = self.p.vx * dt;
                Self::try_move(&self.level, &mut self.p, vx);
                self.p.vx *= 0.85;
                if self.p.t > 0.3 {
                    self.p.set(St::Guard);
                }
            }
            St::Attack => {
                if self.p.t >= 0.12 && !self.p.hit_done {
                    self.p.hit_done = true;
                    self.player_strike();
                }
                if self.p.t >= 0.36 {
                    self.p.set(if self.foe.is_some() { St::Guard } else { St::Idle });
                }
            }
            St::Crouch if self.p.t < 0.0 => {}
            _ => self.ground_input(inp, dirx, dt),
        }
        if self.p.grounded() {
            self.check_ground(inp);
        }
    }

    fn ground_input(&mut self, inp: &Input, dirx: f32, dt: f32) {
        let combat = self.has_sword && self.foe.is_some();
        if combat {
            let fx = self.enemies[self.foe.unwrap()].x;
            self.p.facing = if fx >= self.p.x { 1.0 } else { -1.0 };
            if inp.attack {
                self.p.set(St::Attack);
                self.p.hit_done = false;
                self.sfx(Sfx::Swing);
                // the foe may try to parry
                let i = self.foe.unwrap();
                let e = &mut self.enemies[i];
                if (e.x - self.p.x).abs() < 36.0 && matches!(e.st, St::Guard | St::Idle) && gen_range(0.0, 1.0) < e.skill {
                    e.set(St::Block);
                }
            } else if inp.block {
                self.p.set(St::Block);
            } else {
                self.p.moving = dirx != 0.0;
                if dirx != 0.0 {
                    let dx = dirx * 38.0 * dt;
                    // keep a small distance from the enemy
                    let ex = fx;
                    let towards = (ex - self.p.x).signum() == dirx.signum();
                    if !(towards && (ex - self.p.x).abs() < 14.0) {
                        Self::try_move(&self.level, &mut self.p, dx);
                    }
                }
                if self.p.st != St::Guard {
                    self.p.set(St::Guard);
                }
            }
            return;
        }

        if self.p.st == St::Guard || self.p.st == St::Block {
            self.p.set(St::Idle);
        }
        if self.p.st == St::Crouch && self.p.t < 0.25 {
            return;
        }
        if inp.attack && self.has_sword {
            self.p.set(St::Attack);
            self.p.hit_done = false;
            self.sfx(Sfx::Swing);
            return;
        }
        if inp.down {
            self.p.set(St::Crouch);
            return;
        }
        if inp.up_pressed {
            // door?
            let (col, row) = (col_of(self.p.x), self.p.row());
            if self.level.tile(self.p.room, col, row) == Tile::Door {
                if self.trava_dead && self.has_banner {
                    self.p.set(St::Exit);
                    self.sfx(Sfx::Victory);
                    self.say("THE GATE OPENS... PORTUGAL IS BORN!");
                } else if !self.trava_dead {
                    self.sfx(Sfx::Door);
                    self.say("THE GATE IS BARRED. COUNT TRAVA STILL RULES!");
                } else {
                    self.sfx(Sfx::Door);
                    self.say("YOU CANNOT LEAVE WITHOUT THE BANNER!");
                }
                return;
            }
            if Self::try_climb(&self.level, &mut self.p) {
                self.sfx(Sfx::Jump);
                return;
            }
            // jump: running jump if moving, otherwise a hop (forward if a direction is held)
            let running = self.p.st == St::Run;
            self.p.vy = -112.0;
            self.p.vx = if running {
                self.p.facing * 118.0
            } else if dirx != 0.0 {
                self.p.facing = dirx;
                dirx * 70.0
            } else {
                0.0
            };
            self.p.fall = 0.0;
            self.p.set(St::Jump);
            self.sfx(Sfx::Jump);
            return;
        }
        if dirx != 0.0 {
            self.p.facing = dirx;
            let careful = inp.careful;
            let speed = if careful { 26.0 } else { 74.0 };
            if !Self::try_move(&self.level, &mut self.p, dirx * speed * dt) {
                self.bump_into(dirx);
                self.p.set(St::Idle);
            } else {
                self.p.set(if careful { St::Step } else { St::Run });
            }
        } else {
            self.p.set(St::Idle);
        }
    }

    /// Player pushed against something solid: maybe a locked gate we can open.
    fn bump_into(&mut self, dirx: f32) {
        let col = col_of(self.p.x + 6.0 * dirx);
        let row = self.p.row();
        if let Some((rm, c, r)) = self.level.resolve(self.p.room, col, row) {
            let t = self.level.rooms[rm].tiles[r as usize][c as usize];
            if t == Tile::Locked && self.level.rooms[rm].open_target[r as usize][c as usize] < 1.0 {
                if self.has_key {
                    self.level.set_open(rm, c, r, 1.0);
                    self.sfx(Sfx::Gate);
                    self.say("THE KEY TURNS. THE KEEP IS OPEN!");
                } else if self.msg_t < 1.0 {
                    self.say("A LOCKED GATE. YOU NEED THE KEY OF THE KEEP.");
                }
            } else if t == Tile::Gate && self.level.rooms[rm].open_target[r as usize][c as usize] < 1.0 && self.msg_t < 1.0 {
                self.say("AN IRON GATE... A HIDDEN PLATE MUST OPEN IT.");
            }
        }
    }

    /// Effects of the floor under a grounded player.
    fn check_ground(&mut self, inp: &Input) {
        let col = col_of(self.p.x);
        let row = self.p.row();
        let room = self.p.room;
        if !self.level.is_floor(room, col, row) {
            // walked off an edge (or the floor collapsed)
            let carry = match self.p.st {
                St::Run => 60.0,
                St::Step => 20.0,
                _ => 0.0,
            };
            self.p.vx = self.p.facing * carry;
            self.p.vy = 0.0;
            self.p.fall = 0.0;
            self.p.set(St::Fall);
            return;
        }
        let tile = self.level.tile(room, col, row);
        match tile {
            Tile::Spikes => {
                if self.p.st == St::Run {
                    self.kill_player("IMPALED ON THE SPIKES");
                }
            }
            Tile::Loose => {
                let lt = &mut self.level.rooms[room].loose_t[row as usize][col as usize];
                if *lt == 0.0 {
                    *lt = 0.001;
                    self.sfx(Sfx::Blip);
                }
            }
            Tile::Plate => {
                if self.level.rooms[room].open_target[row as usize][col as usize] < 1.0 {
                    self.level.set_open(room, col, row, 1.0);
                    let links: Vec<_> = self
                        .level
                        .links
                        .iter()
                        .filter(|l| l.room == room && l.col == col && l.row == row)
                        .cloned()
                        .collect();
                    for l in links {
                        self.level.set_open(l.gate_room, l.gate_col, l.gate_row, 1.0);
                    }
                    self.sfx(Sfx::Gate);
                    self.say("CLICK! SOMEWHERE A GATE RISES...");
                }
            }
            _ => {}
        }
        let _ = inp;
        self.pickup();
    }

    fn pickup(&mut self) {
        let (room, col, row) = (self.p.room, col_of(self.p.x), self.p.row());
        let mut got = Vec::new();
        for it in self.level.items.iter_mut() {
            if !it.taken && it.room == room && it.col == col && it.row == row {
                it.taken = true;
                got.push(it.kind);
            }
        }
        for k in got {
            match k {
                ItemKind::Sword => {
                    self.has_sword = true;
                    self.sfx(Sfx::Pickup);
                    self.say("YOUR SWORD! SPACE: STRIKE   X: PARRY");
                }
                ItemKind::Key => {
                    self.has_key = true;
                    self.sfx(Sfx::Pickup);
                    self.say("THE KEY OF THE KEEP!");
                }
                ItemKind::Potion => {
                    self.p.hp = (self.p.hp + 1).min(self.p.max_hp);
                    self.sfx(Sfx::Potion);
                    self.flash(4);
                    self.say("A HEALING DRAUGHT FROM MINHO.");
                }
                ItemKind::LifePotion => {
                    self.p.max_hp += 1;
                    self.p.hp = self.p.max_hp;
                    self.sfx(Sfx::Potion);
                    self.flash(6);
                    self.say("ELIXIR OF THE MONKS: +1 LIFE!");
                }
                ItemKind::Banner => {
                    self.has_banner = true;
                    self.sfx(Sfx::Victory);
                    self.flash(7);
                    self.say("THE BANNER OF PORTUGAL IS YOURS!");
                }
            }
        }
    }

    fn update_climb(&mut self) {
        let p = &mut self.p;
        let t = p.t;
        let (x0, y0) = p.cl_from;
        let (x1, y1) = p.cl_to;
        let hang_x = p.cl_edge - p.facing * 5.0;
        let lerp = |a: f32, b: f32, k: f32| a + (b - a) * k.clamp(0.0, 1.0);
        if t < 0.3 {
            let k = t / 0.3;
            p.x = lerp(x0, hang_x, k);
            p.y = lerp(y0, y1 + 36.0, k);
        } else if t < 0.6 {
            let k = (t - 0.3) / 0.3;
            p.x = lerp(hang_x, p.cl_edge + p.facing * 2.0, k);
            p.y = lerp(y1 + 36.0, y1 + 6.0, k);
        } else if t < 0.78 {
            let k = (t - 0.6) / 0.18;
            p.x = lerp(p.cl_edge + p.facing * 2.0, x1, k);
            p.y = lerp(y1 + 6.0, y1, k);
        } else {
            p.room = p.cl_room;
            p.x = x1;
            p.y = floor_y(p.cl_row);
            p.set(St::Idle);
        }
    }

    fn update_air(&mut self, dt: f32) {
        self.p.vy += GRAV * dt;
        if self.p.vy > 0.0 && self.p.st == St::Jump && self.p.t > 0.25 {
            self.p.st = St::Fall;
        }
        let dy = self.p.vy * dt;
        if dy > 0.0 {
            self.p.fall += dy;
        }
        if self.p.vx != 0.0 {
            let dx = self.p.vx * dt;
            if !Self::try_move(&self.level, &mut self.p, dx) {
                self.p.vx = 0.0;
            }
        }
        let old = self.p.y;
        let new = old + dy;
        if self.p.vy > 0.0 {
            let col = col_of(self.p.x);
            for r in 0..3 {
                let fy = floor_y(r);
                if old <= fy && new >= fy && self.level.is_floor(self.p.room, col, r) && !(old == fy && self.p.fall < 1.0) {
                    self.p.y = fy;
                    self.land(col, r);
                    return;
                }
            }
        }
        self.p.y = new;
        if self.p.y > ROOM_H {
            match self.level.neighbor(self.p.room, 0, 1) {
                Some(n) => {
                    self.p.room = n;
                    self.p.y -= ROOM_H;
                }
                None => self.kill_player("LOST IN THE DARK ABYSS"),
            }
        }
    }

    fn land(&mut self, col: i32, row: i32) {
        let fall = self.p.fall;
        self.p.vx = 0.0;
        self.p.vy = 0.0;
        let tile = self.level.tile(self.p.room, col, row);
        if tile == Tile::Spikes {
            self.kill_player("IMPALED ON THE SPIKES");
            return;
        }
        if fall > 2.0 * ROW_H + 8.0 {
            self.sfx(Sfx::Thud);
            self.kill_player("A FATAL FALL");
        } else if fall > ROW_H + 8.0 {
            self.sfx(Sfx::Thud);
            self.p.set(St::Crouch);
            self.hurt_player(1, 0.0);
            if self.p.alive() {
                self.p.set(St::Crouch);
            }
        } else if fall > 24.0 {
            self.sfx(Sfx::Land);
            self.p.set(St::Crouch);
        } else {
            self.sfx(Sfx::Land);
            self.p.set(St::Idle);
        }
    }

    fn player_strike(&mut self) {
        let (px, prow, proom, pf) = (self.p.x, self.p.row(), self.p.room, self.p.facing);
        let mut events = Vec::new();
        let mut killed_count = false;
        for e in self.enemies.iter_mut() {
            if !e.alive() || e.room != proom || e.row() != prow {
                continue;
            }
            let dx = e.x - px;
            if dx.abs() > 30.0 || dx.signum() != pf {
                continue;
            }
            if e.st == St::Block {
                events.push(Sfx::Clash);
                e.x += pf * 4.0;
            } else {
                e.hp -= 1;
                e.set(St::Hurt);
                e.vx = pf * 50.0;
                events.push(Sfx::Hit);
                if e.hp <= 0 {
                    e.set(St::Dead);
                    events.push(Sfx::Die);
                    if e.kind == Some(EnemyKind::Count) {
                        killed_count = true;
                    }
                }
            }
            break;
        }
        for s in events {
            self.sfx(s);
        }
        if killed_count {
            self.trava_dead = true;
            self.flash(6);
            self.say("COUNT TRAVA IS DEFEATED! NOW TO THE GATE!");
        }
    }

    fn update_enemy(&mut self, i: usize, dt: f32) {
        let (px, prow, proom, palive, pst, pfacing) =
            (self.p.x, self.p.row(), self.p.room, self.p.alive() && self.p.st != St::Exit, self.p.st, self.p.facing);
        let level = &self.level;
        let e = &mut self.enemies[i];
        e.t += dt;
        e.anim += dt;
        if e.st == St::Dead {
            return;
        }
        let engaged = palive && e.room == proom && e.row() == prow && (px - e.x).abs() < 110.0;
        let dx = px - e.x;
        let dist = dx.abs();
        let mut strike = false;
        match e.st {
            St::Hurt => {
                let vx = e.vx * dt;
                let ahead = col_of(e.x + vx + 4.0 * vx.signum());
                if level.is_floor(e.room, ahead, e.row()) {
                    Self::try_move(level, e, vx);
                }
                e.vx *= 0.85;
                if e.t > 0.3 {
                    e.set(St::Guard);
                }
            }
            St::Block => {
                if e.t > 0.35 {
                    e.set(St::Guard);
                }
            }
            St::Attack => {
                if e.t >= 0.18 && !e.hit_done {
                    e.hit_done = true;
                    strike = engaged && dist < 30.0 && dx.signum() == e.facing;
                }
                if e.t >= 0.45 {
                    e.set(St::Guard);
                    let base = match e.kind {
                        Some(EnemyKind::Count) => 0.55,
                        Some(EnemyKind::Captain) => 0.75,
                        _ => 0.95,
                    };
                    e.cooldown = base + gen_range(0.0, 0.9);
                }
            }
            _ => {
                if engaged {
                    e.facing = if dx >= 0.0 { 1.0 } else { -1.0 };
                    e.st = St::Guard;
                    e.moving = false;
                    let mv = if dist > 24.0 {
                        e.facing * 34.0 * dt
                    } else if dist < 15.0 {
                        -e.facing * 24.0 * dt
                    } else {
                        0.0
                    };
                    if mv != 0.0 {
                        let ahead = col_of(e.x + mv + 6.0 * mv.signum());
                        if level.is_floor(e.room, ahead, e.row()) && !level.blocks(e.room, ahead, e.row()) {
                            let ox = e.x;
                            Self::try_move(level, e, mv);
                            if e.room != proom || ahead < 0 || ahead > 15 {
                                // enemies never leave their room
                                e.x = ox;
                                e.room = proom;
                            }
                            e.moving = true;
                        }
                    }
                    e.cooldown -= dt;
                    if e.cooldown <= 0.0 && dist < 32.0 {
                        e.set(St::Attack);
                        e.hit_done = false;
                    }
                } else {
                    e.set(St::Idle);
                }
            }
        }
        let efacing = e.facing;
        if strike {
            let blocking = pst == St::Block && pfacing == -efacing;
            if blocking {
                self.sfx(Sfx::Clash);
                self.p.x += efacing * 3.0;
            } else {
                self.sfx(Sfx::Hit);
                self.hurt_player(1, efacing);
            }
        } else if self.enemies[i].st == St::Attack && self.enemies[i].t < dt * 1.5 {
            self.sfx(Sfx::Swing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn step(g: &mut Game, inp: Input, secs: f32) {
        let n = (secs / DT) as usize;
        for i in 0..n {
            let mut k = inp;
            if i > 0 {
                k.up_pressed = false;
                k.attack = false;
            }
            g.update(&k, DT);
        }
    }
    fn idle(g: &mut Game, secs: f32) {
        step(g, Input::default(), secs);
    }
    fn right(careful: bool) -> Input {
        Input { right: true, careful, ..Default::default() }
    }
    fn left(careful: bool) -> Input {
        Input { left: true, careful, ..Default::default() }
    }
    fn up() -> Input {
        Input { up: true, up_pressed: true, ..Default::default() }
    }
    /// Walk until the player's centre reaches column `col` in room `room`.
    fn walk_to(g: &mut Game, room: usize, col: i32, careful: bool) {
        let target = col as f32 * 16.0 + 8.0;
        for _ in 0..2000 {
            if g.p.room == room && (g.p.x - target).abs() < 1.5 {
                break;
            }
            let go_right = g.p.room < room || (g.p.room == room && g.p.x < target);
            let inp = if go_right { right(careful) } else { left(careful) };
            g.update(&inp, DT);
            assert!(g.p.alive(), "died while walking: {}", g.death_reason);
        }
        idle(g, 0.1);
    }
    fn place(g: &mut Game, room: usize, col: i32, row: i32) {
        g.p.room = room;
        g.p.x = col as f32 * 16.0 + 8.0;
        g.p.y = floor_y(row);
        g.p.st = St::Idle;
    }

    #[test]
    fn climb_out_of_the_cell() {
        let mut g = Game::new();
        assert_eq!((g.p.room, g.p.row()), (0, 2));
        walk_to(&mut g, 0, 10, false);
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row(), col_of(g.p.x)), (0, 1, 11), "should stand on the upper ledge");
        assert!(g.p.alive());
    }

    #[test]
    fn spikes_kill_runners_but_not_careful_steps() {
        let mut g = Game::new();
        place(&mut g, 1, 1, 1);
        step(&mut g, right(false), 1.0);
        assert!(!g.p.alive(), "running onto spikes must kill");

        let mut g = Game::new();
        place(&mut g, 1, 1, 1);
        walk_to(&mut g, 1, 5, true);
        assert!(g.p.alive());
    }

    #[test]
    fn running_jump_clears_two_tile_gap() {
        let mut g = Game::new();
        place(&mut g, 1, 9, 1);
        g.level.rooms[1].tiles[1][8] = Tile::Floor; // avoid the loose tile for this test
        step(&mut g, right(false), 0.25);
        let mut inp = right(false);
        // jump as late as possible before the gap at col 12
        for _ in 0..200 {
            if g.p.x >= 11.0 * 16.0 + 10.0 {
                break;
            }
            g.update(&inp, DT);
        }
        inp.up = true;
        inp.up_pressed = true;
        g.update(&inp, DT);
        inp.up_pressed = false;
        step(&mut g, inp, 0.5);
        idle(&mut g, 0.3);
        assert_eq!(g.p.row(), 1, "should land on the same floor beyond the gap");
        assert!(col_of(g.p.x) >= 14);
    }

    #[test]
    fn plate_opens_iron_gate_and_sword_is_taken() {
        let mut g = Game::new();
        place(&mut g, 2, 6, 1);
        g.p.facing = 1.0;
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row()), (2, 0));
        walk_to(&mut g, 2, 11, false);
        assert!(g.has_sword);
        idle(&mut g, 1.5);
        assert!(!g.level.blocks(3, 4, 1), "gate in D3 should be open");
        // drop down and walk through the gate
        walk_to(&mut g, 2, 12, false);
        idle(&mut g, 1.0);
        assert_eq!(g.p.row(), 1);
        walk_to(&mut g, 3, 9, false);
        assert_eq!(g.p.room, 3);
    }

    #[test]
    fn climb_between_rooms() {
        let mut g = Game::new();
        place(&mut g, 3, 13, 0);
        g.p.facing = 1.0;
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row()), (7, 2), "into the Grande Salão");

        let mut g = Game::new();
        place(&mut g, 4, 3, 0);
        g.p.facing = 1.0;
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row()), (8, 2), "onto the ramparts");
    }

    #[test]
    fn fall_damage() {
        let mut g = Game::new();
        place(&mut g, 1, 12, 1); // over the gap: 1 row fall
        g.p.y = floor_y(1);
        idle(&mut g, 1.0);
        assert_eq!((g.p.hp, g.p.row()), (3, 2));
    }

    #[test]
    fn sword_fight_and_victory() {
        let mut g = Game::new();
        g.has_sword = true;
        g.has_key = true;
        g.has_banner = true;
        g.p.max_hp = 20;
        g.p.hp = 20;
        place(&mut g, 10, 7, 1);
        let atk = Input { attack: true, ..Default::default() };
        for _ in 0..200 {
            if g.trava_dead {
                break;
            }
            step(&mut g, right(false), 0.3);
            step(&mut g, atk, 0.4);
        }
        assert!(g.trava_dead, "Trava should be beatable");
        assert!(g.p.alive());
        walk_to(&mut g, 11, 12, false);
        step(&mut g, up(), 3.0);
        assert_eq!(g.outcome, Some(Outcome::Won));
    }

    #[test]
    fn locked_gate_needs_key() {
        let mut g = Game::new();
        place(&mut g, 9, 9, 1);
        step(&mut g, right(false), 1.0);
        assert!(g.level.blocks(9, 11, 1));
        g.has_key = true;
        step(&mut g, right(false), 2.0);
        assert!(!g.level.blocks(9, 11, 1));
    }
}
