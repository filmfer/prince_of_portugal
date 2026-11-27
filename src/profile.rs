//! Player profiles: a name, which missions are completed and the best time for each.
//!
//! Saved as plain text in `~/.prince_of_portugal.sav`:
//!   current=0
//!   player=AFONSO;best=95,130,-,-,-,-,-,-
//! (`-` = not completed, a number = best time in seconds). An old save that holds only
//! a number (missions unlocked) is migrated into a player called "PLAYER".
use crate::level::MISSION_COUNT;

pub const MAX_NAME: usize = 12;
pub const MAX_PLAYERS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    /// Best completion time in seconds for each mission (None = not completed yet).
    pub best: Vec<Option<u32>>,
}

impl Player {
    pub fn new(name: &str) -> Self {
        Player { name: name.to_string(), best: vec![None; MISSION_COUNT] }
    }
    pub fn completed(&self, m: usize) -> bool {
        self.best.get(m).copied().flatten().is_some()
    }
    pub fn completed_count(&self) -> usize {
        self.best.iter().filter(|b| b.is_some()).count()
    }
    /// Missions open to play: every completed one plus the next.
    pub fn unlocked(&self) -> usize {
        (self.best.iter().take_while(|b| b.is_some()).count() + 1).min(MISSION_COUNT)
    }
    pub fn reset(&mut self) {
        self.best = vec![None; MISSION_COUNT];
    }
    /// Record a completed mission; returns true when it is a new best time.
    pub fn complete(&mut self, m: usize, secs: u32) -> bool {
        if m >= self.best.len() {
            return false;
        }
        let better = match self.best[m] {
            None | Some(0) => true,
            Some(old) => secs < old,
        };
        if better {
            self.best[m] = Some(secs);
        }
        better
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profiles {
    pub players: Vec<Player>,
    pub current: usize,
}

/// Characters allowed in a player name (all drawable by the game font).
pub fn name_char_ok(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == ' ' || c == '-' || "ÁÀÃÂÉÊÍÓÔÕÚÇáàãâéêíóôõúç".contains(c)
}

pub fn clean_name(s: &str) -> String {
    let up: String = s.chars().filter(|c| name_char_ok(*c)).flat_map(|c| c.to_uppercase()).collect();
    up.trim().chars().take(MAX_NAME).collect()
}

impl Profiles {
    fn path() -> Option<std::path::PathBuf> {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(std::path::PathBuf::from(home).join(".prince_of_portugal.sav"))
    }

    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| Self::parse(&s)).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = Self::path() {
            let _ = std::fs::write(p, self.serialize());
        }
    }

    pub fn parse(s: &str) -> Self {
        let t = s.trim();
        // legacy format: just the number of unlocked missions
        if let Ok(n) = t.parse::<usize>() {
            let mut p = Player::new("PLAYER");
            for m in 0..n.saturating_sub(1).min(MISSION_COUNT) {
                p.best[m] = Some(0);
            }
            return Profiles { players: vec![p], current: 0 };
        }
        let mut out = Profiles::default();
        for line in t.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("current=") {
                out.current = v.parse().unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("player=") {
                let mut parts = rest.split(';');
                let name = clean_name(parts.next().unwrap_or(""));
                if name.is_empty() {
                    continue;
                }
                let mut p = Player::new(&name);
                for part in parts {
                    if let Some(list) = part.strip_prefix("best=") {
                        for (i, v) in list.split(',').enumerate().take(MISSION_COUNT) {
                            p.best[i] = v.trim().parse::<u32>().ok();
                        }
                    }
                }
                out.players.push(p);
            }
        }
        if out.current >= out.players.len() {
            out.current = 0;
        }
        out
    }

    pub fn serialize(&self) -> String {
        let mut s = format!("current={}\n", self.current);
        for p in &self.players {
            let best: Vec<String> = p.best.iter().map(|b| b.map(|v| v.to_string()).unwrap_or_else(|| "-".into())).collect();
            s.push_str(&format!("player={};best={}\n", p.name, best.join(",")));
        }
        s
    }

    pub fn player(&self) -> Option<&Player> {
        self.players.get(self.current)
    }
    pub fn player_mut(&mut self) -> Option<&mut Player> {
        self.players.get_mut(self.current)
    }
    pub fn unlocked(&self) -> usize {
        self.player().map(|p| p.unlocked()).unwrap_or(1)
    }
    pub fn exists(&self, name: &str) -> bool {
        self.players.iter().any(|p| p.name == name)
    }
    /// Add a player and make it current. Returns false if the name is empty, taken or the list is full.
    pub fn add(&mut self, name: &str) -> bool {
        let name = clean_name(name);
        if name.is_empty() || self.exists(&name) || self.players.len() >= MAX_PLAYERS {
            return false;
        }
        self.players.push(Player::new(&name));
        self.current = self.players.len() - 1;
        true
    }
    pub fn remove(&mut self, i: usize) {
        if i < self.players.len() {
            self.players.remove(i);
            if self.current >= self.players.len() {
                self.current = self.players.len().saturating_sub(1);
            }
        }
    }
}

pub fn fmt_time(secs: u32) -> String {
    if secs == 0 {
        "--:--".into()
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_progress() {
        let mut pr = Profiles::default();
        assert!(pr.add("afonso"));
        assert!(!pr.add("AFONSO"), "names are unique");
        assert!(pr.add("Teresa"));
        pr.current = 0;
        assert_eq!(pr.unlocked(), 1);
        assert!(pr.player_mut().unwrap().complete(0, 200));
        assert!(!pr.player_mut().unwrap().complete(0, 250), "slower is not a record");
        assert!(pr.player_mut().unwrap().complete(0, 150));
        assert_eq!(pr.unlocked(), 2);
        let back = Profiles::parse(&pr.serialize());
        assert_eq!(back, pr);
        assert_eq!(back.players[0].name, "AFONSO");
        assert_eq!(back.players[0].best[0], Some(150));
        pr.player_mut().unwrap().reset();
        assert_eq!(pr.unlocked(), 1);
        pr.remove(0);
        assert_eq!(pr.players.len(), 1);
        assert_eq!(pr.player().unwrap().name, "TERESA");
    }

    #[test]
    fn legacy_save_is_migrated() {
        let pr = Profiles::parse("4\n");
        assert_eq!(pr.players.len(), 1);
        assert_eq!(pr.unlocked(), 4);
        assert_eq!(pr.player().unwrap().completed_count(), 3);
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("  joão!! "), "JOÃO");
        assert_eq!(clean_name("averyveryverylongname"), "AVERYVERYVER");
    }
}
