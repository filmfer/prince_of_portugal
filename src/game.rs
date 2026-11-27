//! Gameplay: actors, physics, traps, combat, enemy AI and mission tasks.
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

/// Short-lived sparks (sword clashes, hits).
pub struct Spark {
    pub room: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub hot: bool,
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
    pub mission: usize,
    pub level: Level,
    pub p: Actor,
    pub enemies: Vec<Actor>,
    pub has_sword: bool,
    pub got: Vec<ItemKind>,
    pub boss_dead: bool,
    pub msg: String,
    pub msg_t: f32,
    pub time: f32,
    pub debris: Vec<Debris>,
    pub sparks: Vec<Spark>,
    pub flash: f32,
    pub flash_col: u32,
    pub outcome: Option<Outcome>,
    pub end_t: f32,
    pub death_reason: &'static str,
    pub events: Vec<Sfx>,
    pub foe: Option<usize>,
    pub allies: Vec<Actor>,
    pub ally_kinds: Vec<AllyKind>,
    greeted: Vec<bool>,
    thanked: Vec<bool>,
    /// Lightning flash intensity (storm missions).
    pub lightning: f32,
    next_bolt: f32,
    /// Wind strength on a storm deck (-1..1), pushes Afonso around.
    pub wind: f32,
}

impl Game {
    pub fn new(mission_index: usize) -> Self {
        let level = mission(mission_index);
        let (sr, sc, srow) = level.start;
        let p = Actor::new(sr, sc, srow, 3);
        let tough = mission_index as f32;
        let enemies = level
            .spawns
            .iter()
            .map(|s| {
                let (hp, skill, cd) = match s.kind {
                    EnemyKind::Guard => (3, 0.28 + tough * 0.025, 1.2 - tough * 0.03),
                    EnemyKind::Captain => (4, 0.46 + tough * 0.025, 1.0 - tough * 0.03),
                    EnemyKind::Boss => (6 + mission_index as i32 / 2, 0.58 + tough * 0.02, 0.8 - tough * 0.025),
                };
                let mut e = Actor::new(s.room, s.col, s.row, hp);
                e.kind = Some(s.kind);
                e.skill = skill.min(0.72);
                e.cooldown = cd;
                e.facing = -1.0;
                e
            })
            .collect();
        let intro = level.intro;
        let allies: Vec<Actor> = level
            .allies
            .iter()
            .map(|a| {
                let mut x = Actor::new(a.room, a.col, a.row, 99);
                x.skill = 0.5;
                x
            })
            .collect();
        let ally_kinds: Vec<AllyKind> = level.allies.iter().map(|a| a.kind).collect();
        let n_allies = allies.len();
        let mut g = Game {
            allies,
            ally_kinds,
            greeted: vec![false; n_allies],
            thanked: vec![false; n_allies],
            lightning: 0.0,
            next_bolt: 2.0,
            wind: 0.0,
            mission: mission_index,
            has_sword: level.start_sword,
            level,
            p,
            enemies,
            got: Vec::new(),
            boss_dead: false,
            msg: String::new(),
            msg_t: 0.0,
            time: 0.0,
            debris: Vec::new(),
            sparks: Vec::new(),
            flash: 0.0,
            flash_col: 0,
            outcome: None,
            end_t: 0.0,
            death_reason: "",
            events: Vec::new(),
            foe: None,
        };
        g.say(intro);
        g
    }

    pub fn has(&self, k: ItemKind) -> bool {
        (k == ItemKind::Sword && self.has_sword) || self.got.contains(&k)
    }

    fn req_done(&self, r: Req) -> bool {
        match r {
            Req::Item(k) => self.has(k),
            Req::Boss => self.boss_dead,
            Req::ClearRoom(r) => self.room_clear(r),
            Req::Exit => self.outcome == Some(Outcome::Won),
        }
    }

    pub fn room_clear(&self, room: usize) -> bool {
        self.enemies.iter().filter(|e| e.room == room).all(|e| !e.alive())
    }

    pub fn tasks(&self) -> Vec<Task> {
        self.level.tasks.iter().map(|t| Task { text: t.text, done: self.req_done(t.req) }).collect()
    }

    pub fn objective(&self) -> &'static str {
        self.tasks().into_iter().find(|t| !t.done).map(|t| t.text).unwrap_or("MISSION COMPLETE!")
    }

    /// Horizontal position of the current lightning bolt (stable during one flash).
    pub fn next_bolt_x(&self) -> f32 {
        self.next_bolt * 97.0
    }

    pub fn exit_open(&self) -> bool {
        self.blocking_task().is_none()
    }

    /// First unfinished task that must be done before the exit opens.
    fn blocking_task(&self) -> Option<&'static str> {
        self.level.tasks.iter().find(|t| t.req != Req::Exit && !self.req_done(t.req)).map(|t| t.text)
    }

    pub fn say(&mut self, s: &str) {
        self.msg = s.to_string();
        self.msg_t = 3.5;
    }

    fn sfx(&mut self, s: Sfx) {
        self.events.push(s);
    }

    fn flash(&mut self, col: u32) {
        self.flash = 0.25;
        self.flash_col = col;
    }

    fn sparks_at(&mut self, room: usize, x: f32, y: f32, n: usize, hot: bool) {
        for _ in 0..n {
            self.sparks.push(Spark {
                room,
                x,
                y,
                vx: gen_range(-70.0, 70.0),
                vy: gen_range(-90.0, 10.0),
                life: gen_range(0.2, 0.45),
                hot,
            });
        }
    }

    fn kill_player(&mut self, reason: &'static str) {
        if self.p.st == St::Dead {
            return;
        }
        self.p.hp = 0;
        self.p.set(St::Dead);
        self.p.vx = 0.0;
        self.death_reason = reason;
        self.flash(crate::pix::c::B_RED);
        self.sfx(Sfx::Die);
    }

    fn hurt_player(&mut self, dmg: i32, from_dir: f32) {
        if !self.p.alive() {
            return;
        }
        self.p.hp -= dmg;
        self.flash(crate::pix::c::B_RED);
        if self.p.hp <= 0 {
            self.kill_player("SLAIN IN BATTLE");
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
        for s in self.sparks.iter_mut() {
            s.vy += GRAV * 0.6 * dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.life -= dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        self.update_storm(dt);
        self.update_player(inp, dt);
        for i in 0..self.enemies.len() {
            self.update_enemy(i, dt);
        }
        for i in 0..self.allies.len() {
            self.update_ally(i, dt);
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
                            rm.version += 1;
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
        let mut crashed = Vec::new();
        let level = &self.level;
        self.debris.retain_mut(|d| {
            let old = d.y;
            d.vy += GRAV * dt;
            d.y += d.vy * dt;
            for r in 0..3 {
                let fy = floor_y(r);
                if old < fy && d.y >= fy && level.is_floor(d.room, col_of(d.x), r) {
                    crashed.push((d.room, d.x, fy));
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
        for (room, x, y) in crashed {
            self.sfx(Sfx::Crash);
            self.sparks_at(room, x, y - 2.0, 10, false);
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

    /// Where a climb from (room, col, row) facing `d` would end, if possible.
    pub fn climb_target(level: &Level, room: usize, col: i32, row: i32, d: i32) -> Option<(usize, i32, i32, f32)> {
        let (troom, trow, yoff) = if row > 0 {
            (room, row - 1, 0.0)
        } else {
            (level.neighbor(room, 0, -1)?, 2, -ROOM_H)
        };
        if level.is_floor(troom, col, trow) {
            return None;
        }
        let nc = col + d;
        if (0..16).contains(&nc) && level.is_floor(troom, nc, trow) && !level.blocks(troom, nc, trow) {
            Some((troom, nc, trow, yoff))
        } else {
            None
        }
    }

    fn try_climb(level: &Level, a: &mut Actor) -> bool {
        let col = col_of(a.x);
        let row = a.row();
        for d in [a.facing, -a.facing] {
            if let Some((troom, nc, trow, yoff)) = Self::climb_target(level, a.room, col, row, d as i32) {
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
            _ => self.ground_input(inp, dirx, dt),
        }
        if self.p.grounded() {
            self.check_ground();
        }
    }

    fn ground_input(&mut self, inp: &Input, dirx: f32, dt: f32) {
        let combat = self.has_sword && self.foe.is_some();
        if combat {
            let i = self.foe.unwrap();
            let fx = self.enemies[i].x;
            self.p.facing = if fx >= self.p.x { 1.0 } else { -1.0 };
            if inp.attack {
                self.p.set(St::Attack);
                self.p.hit_done = false;
                self.sfx(Sfx::Swing);
                let e = &mut self.enemies[i];
                if (e.x - self.p.x).abs() < 36.0 && matches!(e.st, St::Guard | St::Idle) && gen_range(0.0, 1.0) < e.skill {
                    e.set(St::Block);
                }
            } else if inp.block {
                self.p.set(St::Block);
            } else {
                self.p.moving = dirx != 0.0;
                if dirx != 0.0 {
                    let towards = (fx - self.p.x).signum() == dirx.signum();
                    if !(towards && (fx - self.p.x).abs() < 14.0) {
                        Self::try_move(&self.level, &mut self.p, dirx * 38.0 * dt);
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
            let (col, row) = (col_of(self.p.x), self.p.row());
            if self.level.tile(self.p.room, col, row) == Tile::Door {
                match self.blocking_task() {
                    None => {
                        self.p.set(St::Exit);
                        self.sfx(Sfx::Victory);
                        self.say("THE GATE OPENS... VICTORY!");
                    }
                    Some(t) => {
                        self.sfx(Sfx::Door);
                        let m = format!("NOT YET: {t}");
                        self.say(&m);
                    }
                }
                return;
            }
            if Self::try_climb(&self.level, &mut self.p) {
                self.sfx(Sfx::Jump);
                return;
            }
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

    fn bump_into(&mut self, dirx: f32) {
        let col = col_of(self.p.x + 6.0 * dirx);
        let row = self.p.row();
        if let Some((rm, c, r)) = self.level.resolve(self.p.room, col, row) {
            let t = self.level.rooms[rm].tiles[r as usize][c as usize];
            let closed = self.level.rooms[rm].open_target[r as usize][c as usize] < 1.0;
            if t == Tile::Locked && closed {
                if self.has(ItemKind::Key) {
                    self.level.set_open(rm, c, r, 1.0);
                    self.sfx(Sfx::Gate);
                    self.say("THE KEY TURNS. THE GATE RISES!");
                } else if self.msg_t < 1.0 {
                    self.say("A LOCKED GATE. FIND THE KEY.");
                }
            } else if t == Tile::Gate && closed && self.msg_t < 1.0 {
                self.say("AN IRON GATE... A HIDDEN PLATE MUST OPEN IT.");
            }
        }
    }

    fn check_ground(&mut self) {
        let col = col_of(self.p.x);
        let row = self.p.row();
        let room = self.p.room;
        if !self.level.is_floor(room, col, row) {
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
        match self.level.tile(room, col, row) {
            Tile::Spikes if self.p.st == St::Run => self.kill_player("IMPALED ON THE SPIKES"),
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
            let (msg, snd) = match k {
                ItemKind::Sword => {
                    self.has_sword = true;
                    ("YOUR SWORD! SPACE: STRIKE   X: PARRY", Sfx::Pickup)
                }
                ItemKind::Potion => {
                    self.p.hp = (self.p.hp + 1).min(self.p.max_hp);
                    self.flash(crate::pix::c::GREEN);
                    ("A HEALING DRAUGHT.", Sfx::Potion)
                }
                ItemKind::LifePotion => {
                    self.p.max_hp += 1;
                    self.p.hp = self.p.max_hp;
                    self.flash(crate::pix::c::B_YELLOW);
                    ("ELIXIR OF THE MONKS: +1 LIFE!", Sfx::Potion)
                }
                ItemKind::Key => ("A HEAVY IRON KEY!", Sfx::Pickup),
                ItemKind::Banner => {
                    self.flash(crate::pix::c::B_WHITE);
                    ("THE BANNER OF PORTUGAL IS YOURS!", Sfx::Victory)
                }
                ItemKind::Astrolabe => ("THE PILOT'S ASTROLABE!", Sfx::Pickup),
                ItemKind::Chart => ("THE SECRET NAUTICAL CHART!", Sfx::Pickup),
                ItemKind::Seal => ("THE GOVERNOR'S GOLDEN SEAL!", Sfx::Pickup),
                ItemKind::Compass => ("THE SHIP'S COMPASS! NORTH IS FOUND.", Sfx::Pickup),
                ItemKind::Padrao => ("THE STONE PADRÃO OF THE KING!", Sfx::Pickup),
                ItemKind::Relic => ("THE TEMPLAR RELIC IS SAFE!", Sfx::Pickup),
                ItemKind::Standard => {
                    self.flash(crate::pix::c::GOLD);
                    ("THE STANDARD OF CASTILE IS TAKEN!", Sfx::Victory)
                }
            };
            if !matches!(k, ItemKind::Potion | ItemKind::LifePotion | ItemKind::Sword) {
                self.got.push(k);
            }
            self.sfx(snd);
            self.say(msg);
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
        if self.level.tile(self.p.room, col, row) == Tile::Spikes {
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
        let mut killed_boss = false;
        let mut spark = None;
        let level = &self.level;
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
                // pushed back by the clash, but never off solid floor
                let nx = e.x + pf * 4.0;
                let ahead = col_of(nx + pf * 4.0);
                if (0..16).contains(&ahead) && level.is_floor(e.room, ahead, e.row()) && !level.blocks(e.room, ahead, e.row()) {
                    e.x = nx;
                }
                spark = Some((px + pf * 14.0, e.y - 28.0, true));
            } else {
                e.hp -= 1;
                e.set(St::Hurt);
                e.vx = pf * 50.0;
                events.push(Sfx::Hit);
                spark = Some((e.x - pf * 4.0, e.y - 24.0, false));
                if e.hp <= 0 {
                    e.set(St::Dead);
                    events.push(Sfx::Die);
                    if e.kind == Some(EnemyKind::Boss) {
                        killed_boss = true;
                    }
                }
            }
            break;
        }
        for s in events {
            self.sfx(s);
        }
        if let Some((x, y, hot)) = spark {
            self.sparks_at(proom, x, y, if hot { 8 } else { 5 }, hot);
        }
        if killed_boss {
            self.boss_dead = true;
            self.flash(crate::pix::c::B_YELLOW);
            let m = format!("{} IS DEFEATED!", self.level.boss_name);
            self.say(&m);
        }
    }

    fn update_storm(&mut self, dt: f32) {
        self.lightning = (self.lightning - dt * 2.5).max(0.0);
        if !self.level.storm {
            self.wind = 0.0;
            return;
        }
        self.next_bolt -= dt;
        if self.next_bolt <= 0.0 {
            self.lightning = 1.0;
            self.next_bolt = gen_range(3.0, 7.5);
            self.sfx(Sfx::Thunder);
        }
        let deck = self.level.rooms[self.p.room].theme == Theme::StormDeck;
        self.wind = if deck { ((self.time * 0.55).sin() * 1.5).clamp(-1.0, 1.0) } else { 0.0 };
        if self.wind.abs() > 0.6 && matches!(self.p.st, St::Idle | St::Run | St::Step | St::Crouch) && self.foe.is_none() {
            let push = self.wind.signum() * 20.0 * dt;
            Self::try_move(&self.level, &mut self.p, push);
        }
    }

    /// Friendly fighters (Templars, the Padeira) attack the enemies of their room.
    fn update_ally(&mut self, i: usize, dt: f32) {
        // greetings and thanks
        let aroom = self.allies[i].room;
        if !self.greeted[i] && self.p.room == aroom {
            self.greeted[i] = true;
            let g = self.level.allies[i].greet;
            self.say(g);
        } else if self.greeted[i] && !self.thanked[i] && self.room_clear(aroom) && self.msg_t < 1.5 {
            self.thanked[i] = true;
            let t = self.level.allies[i].thanks;
            self.say(t);
            self.sfx(Sfx::Pickup);
        }
        let (ax, arow) = (self.allies[i].x, self.allies[i].row());
        let target = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive() && e.room == aroom && e.row() == arow && (e.x - ax).abs() < 150.0)
            .min_by(|p, q| (p.1.x - ax).abs().partial_cmp(&(q.1.x - ax).abs()).unwrap())
            .map(|(k, e)| (k, e.x));
        let px = self.p.x;
        let same_room = self.p.room == aroom;
        let level = &self.level;
        let a = &mut self.allies[i];
        a.t += dt;
        a.anim += dt;
        let mut strike: Option<usize> = None;
        match a.st {
            St::Hurt => {
                if a.t > 0.3 {
                    a.set(St::Guard);
                }
            }
            St::Block => {
                if a.t > 0.3 {
                    a.set(St::Guard);
                }
            }
            St::Attack => {
                if a.t >= 0.18 && !a.hit_done {
                    a.hit_done = true;
                    if let Some((k, ex)) = target {
                        if (ex - a.x).abs() < 32.0 && (ex - a.x).signum() == a.facing {
                            strike = Some(k);
                        }
                    }
                }
                if a.t >= 0.45 {
                    a.set(St::Guard);
                    a.cooldown = 0.8 + gen_range(0.0, 0.7);
                }
            }
            _ => {
                a.moving = false;
                if let Some((_, ex)) = target {
                    let dx = ex - a.x;
                    a.facing = if dx >= 0.0 { 1.0 } else { -1.0 };
                    a.st = St::Guard;
                    if dx.abs() > 22.0 {
                        let mv = a.facing * 36.0 * dt;
                        let ahead = col_of(a.x + mv + 6.0 * mv.signum());
                        if (0..16).contains(&ahead) && level.is_floor(a.room, ahead, a.row()) && !level.blocks(a.room, ahead, a.row()) {
                            a.x += mv;
                            a.moving = true;
                        }
                    }
                    a.cooldown -= dt;
                    if a.cooldown <= 0.0 && dx.abs() < 30.0 {
                        a.set(St::Attack);
                        a.hit_done = false;
                    }
                } else {
                    a.set(St::Idle);
                    if same_room {
                        a.facing = if px >= a.x { 1.0 } else { -1.0 };
                    }
                }
            }
        }
        if let Some(k) = strike {
            let dir = self.allies[i].facing;
            let e = &mut self.enemies[k];
            if e.st == St::Block || gen_range(0.0, 1.0) < e.skill * 0.4 {
                e.set(St::Block);
                let (ex, ey, er) = (e.x, e.y, e.room);
                self.sfx(Sfx::Clash);
                self.sparks_at(er, ex - dir * 10.0, ey - 28.0, 6, true);
            } else {
                e.hp -= 1;
                e.set(St::Hurt);
                e.vx = dir * 40.0;
                let (ex, ey, er) = (e.x, e.y, e.room);
                let dead = e.hp <= 0;
                let boss = e.kind == Some(EnemyKind::Boss);
                if dead {
                    e.set(St::Dead);
                }
                self.sfx(Sfx::Hit);
                self.sparks_at(er, ex, ey - 24.0, 5, false);
                if dead {
                    self.sfx(Sfx::Die);
                    if boss {
                        self.boss_dead = true;
                    }
                }
            }
        }
    }

    fn update_enemy(&mut self, i: usize, dt: f32) {
        let (pr, prow, palive) = (self.p.room, self.p.row(), self.p.alive() && self.p.st != St::Exit);
        let (ex0, erow0, eroom0) = (self.enemies[i].x, self.enemies[i].row(), self.enemies[i].room);
        // target: Afonso if close, otherwise a nearby ally
        let mut target: Option<(Option<usize>, f32)> = None;
        if palive && eroom0 == pr && erow0 == prow && (self.p.x - ex0).abs() < 110.0 {
            target = Some((None, self.p.x));
        } else if let Some((k, a)) = self
            .allies
            .iter()
            .enumerate()
            .filter(|(_, a)| a.room == eroom0 && a.row() == erow0 && (a.x - ex0).abs() < 110.0)
            .min_by(|p, q| (p.1.x - ex0).abs().partial_cmp(&(q.1.x - ex0).abs()).unwrap())
        {
            target = Some((Some(k), a.x));
        }
        let level = &self.level;
        let e = &mut self.enemies[i];
        e.t += dt;
        e.anim += dt;
        if e.st == St::Dead {
            return;
        }
        let tx = target.map(|t| t.1).unwrap_or(e.x);
        let dx = tx - e.x;
        let dist = dx.abs();
        let mut strike = false;
        match e.st {
            St::Hurt => {
                let vx = e.vx * dt;
                let ahead = col_of(e.x + vx + 4.0 * vx.signum());
                if (0..16).contains(&ahead) && level.is_floor(e.room, ahead, e.row()) {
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
                    strike = target.is_some() && dist < 30.0 && dx.signum() == e.facing;
                }
                if e.t >= 0.45 {
                    e.set(St::Guard);
                    let base = match e.kind {
                        Some(EnemyKind::Boss) => 0.55,
                        Some(EnemyKind::Captain) => 0.75,
                        _ => 0.95,
                    };
                    e.cooldown = base + gen_range(0.0, 0.9);
                }
            }
            _ => {
                if target.is_some() {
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
                        if (0..16).contains(&ahead) && level.is_floor(e.room, ahead, e.row()) && !level.blocks(e.room, ahead, e.row()) {
                            Self::try_move(level, e, mv);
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
        let (efacing, ex, ey, eroom) = (e.facing, e.x, e.y, e.room);
        if strike {
            match target {
                Some((None, _)) => {
                    let blocking = self.p.st == St::Block && self.p.facing == -efacing;
                    if blocking {
                        self.sfx(Sfx::Clash);
                        self.p.x += efacing * 3.0;
                        self.sparks_at(eroom, ex + efacing * 14.0, ey - 28.0, 8, true);
                    } else {
                        self.sfx(Sfx::Hit);
                        let px = self.p.x;
                        self.sparks_at(eroom, px, ey - 24.0, 5, false);
                        self.hurt_player(1, efacing);
                    }
                }
                Some((Some(k), _)) => {
                    let a = &mut self.allies[k];
                    if gen_range(0.0, 1.0) < 0.6 {
                        a.set(St::Block);
                        self.sfx(Sfx::Clash);
                        self.sparks_at(eroom, ex + efacing * 14.0, ey - 28.0, 6, true);
                    } else {
                        a.set(St::Hurt);
                        self.sfx(Sfx::Hit);
                    }
                }
                None => {}
            }
        } else if self.enemies[i].st == St::Attack && self.enemies[i].t < dt * 1.5 && eroom == pr {
            self.sfx(Sfx::Swing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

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
        Input { up_pressed: true, ..Default::default() }
    }
    fn walk_to(g: &mut Game, room: usize, col: i32, careful: bool) {
        let target = col as f32 * 16.0 + 8.0;
        for _ in 0..2000 {
            if g.p.room == room && (g.p.x - target).abs() < 1.5 {
                break;
            }
            let rg = &g.level.rooms;
            let go_right = if g.p.room == room { g.p.x < target } else { rg[g.p.room].gx < rg[room].gx };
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
        let mut g = Game::new(0);
        assert_eq!((g.p.room, g.p.row()), (0, 2));
        walk_to(&mut g, 0, 10, false);
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row(), col_of(g.p.x)), (0, 1, 11));
    }

    #[test]
    fn spikes_kill_runners_but_not_careful_steps() {
        let mut g = Game::new(0);
        place(&mut g, 1, 1, 1);
        step(&mut g, right(false), 1.0);
        assert!(!g.p.alive());
        let mut g = Game::new(0);
        place(&mut g, 1, 1, 1);
        walk_to(&mut g, 1, 5, true);
        assert!(g.p.alive());
    }

    #[test]
    fn running_jump_clears_two_tile_gap() {
        let mut g = Game::new(0);
        place(&mut g, 1, 9, 1);
        g.level.rooms[1].tiles[1][8] = Tile::Floor;
        step(&mut g, right(false), 0.25);
        let mut inp = right(false);
        for _ in 0..200 {
            if g.p.x >= 11.0 * 16.0 + 10.0 {
                break;
            }
            g.update(&inp, DT);
        }
        inp.up_pressed = true;
        g.update(&inp, DT);
        inp.up_pressed = false;
        step(&mut g, inp, 0.5);
        idle(&mut g, 0.3);
        assert_eq!(g.p.row(), 1);
        assert!(col_of(g.p.x) >= 14);
    }

    #[test]
    fn plate_opens_iron_gate_and_sword_is_taken() {
        let mut g = Game::new(0);
        place(&mut g, 2, 6, 1);
        g.p.facing = 1.0;
        step(&mut g, up(), 1.0);
        assert_eq!((g.p.room, g.p.row()), (2, 0));
        walk_to(&mut g, 2, 11, false);
        assert!(g.has_sword);
        idle(&mut g, 1.5);
        assert!(!g.level.blocks(3, 4, 1));
    }

    #[test]
    fn fall_damage() {
        let mut g = Game::new(0);
        place(&mut g, 1, 12, 1);
        idle(&mut g, 1.0);
        assert_eq!((g.p.hp, g.p.row()), (3, 2));
    }

    #[test]
    fn boss_fight_and_victory_in_every_mission() {
        for m in 0..MISSION_COUNT {
            let mut g = Game::new(m);
            g.has_sword = true;
            for t in g.level.tasks.clone() {
                if let Req::Item(k) = t.req {
                    g.got.push(k);
                }
            }
            g.p.max_hp = 60;
            g.p.hp = 60;
            let bi = g.enemies.iter().position(|e| e.kind == Some(EnemyKind::Boss)).unwrap();
            let (br, bx, by) = (g.enemies[bi].room, g.enemies[bi].x, g.enemies[bi].y);
            place(&mut g, br, col_of(bx) - 3, row_of(by - 2.0));
            let atk = Input { attack: true, ..Default::default() };
            for _ in 0..800 {
                if g.boss_dead {
                    break;
                }
                if g.p.room != br || g.p.row() != row_of(by - 2.0) {
                    // fell through a hatch during the fight: climb back next to the boss
                    let bx = g.enemies[bi].x;
                    place(&mut g, br, (col_of(bx) - 2).clamp(0, 15), row_of(by - 2.0));
                }
                let toward = if g.enemies[bi].x > g.p.x { right(false) } else { left(false) };
                step(&mut g, toward, 0.3);
                step(&mut g, atk, 0.4);
            }
            assert!(g.boss_dead, "mission {m}: boss should be beatable");
            // walk to the door
            let (dr, dc, drow) = door_of(&g.level);
            place(&mut g, dr, dc, drow);
            for e in g.enemies.iter_mut() {
                e.st = St::Dead;
            }
            step(&mut g, up(), 3.0);
            assert_eq!(g.outcome, Some(Outcome::Won), "mission {m}");
        }
    }

    #[test]
    fn door_stays_shut_until_tasks_done() {
        let mut g = Game::new(1);
        let (dr, dc, drow) = door_of(&g.level);
        place(&mut g, dr, dc, drow);
        for e in g.enemies.iter_mut() {
            e.st = St::Dead;
        }
        step(&mut g, up(), 3.0);
        assert_eq!(g.outcome, None);
    }

    #[test]
    fn locked_gate_needs_key() {
        let mut g = Game::new(0);
        place(&mut g, 9, 9, 1);
        step(&mut g, right(false), 1.0);
        assert!(g.level.blocks(9, 11, 1));
        g.got.push(ItemKind::Key);
        step(&mut g, right(false), 2.0);
        assert!(!g.level.blocks(9, 11, 1));
    }

    fn door_of(l: &Level) -> (usize, i32, i32) {
        for (ri, rm) in l.rooms.iter().enumerate() {
            for r in 0..3 {
                for c in 0..16 {
                    if rm.tiles[r][c] == Tile::Door {
                        return (ri, c as i32, r as i32);
                    }
                }
            }
        }
        panic!("no door");
    }

    // ---- static reachability check of every mission ------------------------

    type Node = (usize, i32, i32);

    fn standable(l: &Level, n: Node) -> bool {
        let t = l.rooms[n.0].tiles[n.2 as usize][n.1 as usize];
        t.is_floor() && t != Tile::Wall
    }

    /// Where you land when stepping into (room,col,row) with no floor; None = death.
    fn fall_from(l: &Level, room: usize, col: i32, row: i32) -> Option<Node> {
        let mut r = row;
        let mut rows = 0;
        loop {
            let (rm, c, rr) = l.resolve(room, col, r)?;
            let t = l.rooms[rm].tiles[rr as usize][c as usize];
            if t.is_floor() {
                if t == Tile::Wall || t == Tile::Spikes || rows >= 3 {
                    return None;
                }
                return Some((rm, c, rr));
            }
            r += 1;
            rows += 1;
        }
    }

    fn neighbors(l: &Level, n: Node) -> Vec<Node> {
        let mut out = Vec::new();
        let (room, col, row) = n;
        for d in [-1, 1] {
            // walk (gates are assumed openable by their plate/key)
            if let Some((rm, c, r)) = l.resolve(room, col + d, row) {
                let t = l.rooms[rm].tiles[r as usize][c as usize];
                if t != Tile::Wall {
                    if t.is_floor() {
                        out.push((rm, c, r));
                    } else if let Some(f) = fall_from(l, rm, c, r) {
                        out.push(f);
                    }
                }
            }
            // jump over a gap of 1-2 cells on the same floor
            for gap in 1..=2 {
                let mut ok = true;
                for k in 1..=gap {
                    match l.resolve(room, col + d * k, row) {
                        Some((rm, c, r)) => {
                            let t = l.rooms[rm].tiles[r as usize][c as usize];
                            if t.is_floor() {
                                ok = false;
                            }
                        }
                        None => ok = false,
                    }
                }
                if !ok {
                    break;
                }
                if let Some(t) = l.resolve(room, col + d * (gap + 1), row) {
                    if standable(l, t) && l.rooms[t.0].tiles[t.2 as usize][t.1 as usize] != Tile::Spikes {
                        out.push(t);
                    }
                }
            }
            if let Some((tr, nc, trow, _)) = Game::climb_target(l, room, col, row, d) {
                out.push((tr, nc, trow));
            }
        }
        out
    }

    #[test]
    fn every_mission_is_completable() {
        for m in 0..MISSION_COUNT {
            let l = mission(m);
            let start = l.start;
            assert!(standable(&l, start), "mission {m}: bad start");
            let mut seen: HashSet<Node> = HashSet::new();
            let mut q = VecDeque::from([start]);
            seen.insert(start);
            while let Some(n) = q.pop_front() {
                for nb in neighbors(&l, n) {
                    if seen.insert(nb) {
                        q.push_back(nb);
                    }
                }
            }
            for it in &l.items {
                assert!(seen.contains(&(it.room, it.col, it.row)), "mission {m}: item {:?} unreachable", it.kind);
            }
            for s in &l.spawns {
                if s.kind == EnemyKind::Boss {
                    assert!(seen.contains(&(s.room, s.col, s.row)), "mission {m}: boss unreachable");
                }
                let t = l.rooms[s.room].tiles[s.row as usize][s.col as usize];
                assert!(standable(&l, (s.room, s.col, s.row)), "mission {m}: enemy placed on {t:?}");
            }
            assert!(seen.contains(&door_of(&l)), "mission {m}: exit unreachable");
            for tsk in &l.tasks {
                if let Req::Item(k) = tsk.req {
                    assert!(l.items.iter().any(|i| i.kind == k), "mission {m}: no item for task {:?}", k);
                }
            }
        }
    }
}
