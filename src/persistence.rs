use crate::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub const ACTIONS: [&str; 16] = [
    "Up", "Left", "Down", "Right", "Reload", "Roll", "Sprint", "Crouch", "Interact", "Melee",
    "Switch", "Grenade", "Slot 1", "Slot 2", "Slot 3", "Slot 4",
];
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub keys: [String; 16],
    pub values: [u8; 20],
    pub auto_aim: bool,
}
pub const OPTIONS: [&str; 20] = [
    "Master",
    "Music",
    "Effects",
    "Footsteps",
    "Brightness",
    "Sensitivity",
    "Stick dead zone",
    "Fullscreen",
    "Resolution",
    "High contrast",
    "Reduce motion",
    "Disable flashes",
    "Hide rain",
    "Hide shadows",
    "Hide HUD",
    "Hide subtitles",
    "Large captions",
    "Aim toggle",
    "Disable slow time",
    "Disable shake",
];
impl Default for Settings {
    fn default() -> Self {
        Self {
            keys: [
                "W",
                "A",
                "S",
                "D",
                "R",
                "Space",
                "LeftShift",
                "LeftControl",
                "E",
                "F",
                "Q",
                "G",
                "Key1",
                "Key2",
                "Key3",
                "Key4",
            ]
            .map(String::from),
            auto_aim: true,
            values: [8, 5, 8, 4, 10, 5, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        }
    }
}
impl Settings {
    pub fn bind(&mut self, i: usize, key: String) -> bool {
        if self.keys.contains(&key) || matches!(key.as_str(), "Escape" | "F11" | "Tab" | "Enter") {
            false
        } else {
            self.keys[i] = key;
            true
        }
    }
}
pub const BADGES: [&str; 15] = [
    "First Contract",
    "Silent Entry",
    "Perfect Escape",
    "Last Magazine",
    "Untouchable",
    "Against the Odds",
    "One Life",
    "Midnight Runner",
    "The Survivor",
    "Contract Completed",
    "Close Work",
    "Keeper Down",
    "Deadeye",
    "On the Move",
    "Sublevel",
];
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub badges: [bool; 15],
    pub best: Option<(u32, usize)>,
    pub highest: usize,
    pub progress: usize,
    pub cleared: [bool; CHAPTERS],
    pub time: f32,
    pub deaths: u32,
    pub last: Stats,
}
impl Profile {
    pub fn update(&mut self, r: &Run, finish: bool) -> Vec<usize> {
        let s = &r.stats;
        self.progress = self.progress.max(if finish { 15 } else { r.stage });
        if finish {
            self.cleared[r.chapter] = true;
            self.last = s.clone();
            self.highest = self.highest.max(r.mode + 1);
            let record = self.best.get_or_insert((s.time as u32, s.rank()));
            record.0 = record.0.min(s.time as u32);
            record.1 = record.1.min(s.rank())
        }
        let mut new = vec![];
        for (i, yes) in [
            s.kills > 0,
            s.silent > 0,
            finish && s.deaths == 0,
            s.last,
            finish && s.damage == 0,
            finish && r.mode >= 2,
            finish && r.mode == 4,
            finish && s.time < 900.,
            finish && r.hp < 20.,
            finish,
            s.melee >= 3,
            s.boss,
            s.shots >= 20 && s.accuracy() >= 80,
            s.rolls >= 10,
            r.stage >= 3,
        ]
        .into_iter()
        .enumerate()
        {
            if yes && !self.badges[i] {
                self.badges[i] = true;
                new.push(i)
            }
        }
        new
    }
}
pub trait Record: Serialize + DeserializeOwned {
    fn valid(&self) -> bool;
}
impl Record for Run {
    fn valid(&self) -> bool {
        self.chapter < CHAPTERS
            && self.stage < 15
            && self.mode < 5
            && self.gun < self.unlocked().max(1)
            && self.hp > 0.
            && self.hp <= 100.
            && self
                .mag
                .iter()
                .chain(&self.spare)
                .all(|v| (0..10000).contains(v))
            && (0..100).contains(&self.bombs)
            && self.stats.valid()
    }
}
impl Stats {
    fn valid(&self) -> bool {
        self.time.is_finite()
            && self.time >= 0.
            && self.hits <= self.shots
            && [
                self.kills,
                self.hits,
                self.shots,
                self.damage,
                self.melee,
                self.silent,
                self.deaths,
                self.rolls,
            ]
            .iter()
            .all(|x| *x < 100_000_000)
    }
}
impl Record for Profile {
    fn valid(&self) -> bool {
        self.best.is_none_or(|v| v.1 < 6)
            && self.progress <= 15
            && self.highest <= 5
            && self.last.valid()
            && self.time.is_finite()
            && self.deaths < 100_000_000
    }
}
impl Record for Settings {
    fn valid(&self) -> bool {
        self.values.iter().enumerate().all(|(i, v)| {
            *v <= match i {
                0..=5 => 10,
                6 => 8,
                8 => 2,
                _ => 1,
            }
        }) && self
            .keys
            .iter()
            .enumerate()
            .all(|(i, k)| !k.is_empty() && !self.keys[..i].contains(k))
    }
}
#[derive(Serialize, Deserialize)]
struct File<T> {
    version: u8,
    data: T,
}
fn decode<T: Record>(p: &Path) -> Option<T> {
    let raw = fs::read_to_string(p).ok()?;
    let data = match ron::from_str::<File<T>>(&raw) {
        Ok(f) if f.version == 1 => f.data,
        Ok(_) => return None,
        Err(_) => ron::from_str::<T>(&raw).ok()?,
    };
    data.valid().then_some(data)
}
pub struct Store(pub PathBuf);
impl Store {
    pub fn import_previous(&self) {
        let old = Self(self.0.with_file_name("BlackContract"));
        fn copy<T: Record>(new: &Store, old: &Store, key: &str) {
            if new.paths(key).iter().all(|p| !p.exists())
                && let Some(v) = old.load::<T>(key)
                && new.save(key, &v).is_err()
            {
                tracing::warn!("Import failed")
            }
        }
        copy::<Settings>(self, &old, "settings");
        copy::<Profile>(self, &old, "profile");
        for key in ["auto", "one", "two", "three"] {
            copy::<Run>(self, &old, key)
        }
    }
    fn paths(&self, k: &str) -> [PathBuf; 3] {
        [
            self.0
                .join(if k == "settings" { "config" } else { "saves" })
                .join(format!("{k}.ron")),
            self.0.join(format!("backups/{k}.1")),
            self.0.join(format!("backups/{k}.2")),
        ]
    }
    pub fn load<T: Record>(&self, k: &str) -> Option<T> {
        for (i, p) in self.paths(k).iter().enumerate() {
            if let Some(v) = decode(p) {
                if i > 0 {
                    tracing::warn!(slot = k, "Recovered backup")
                }
                return Some(v);
            }
        }
        None
    }
    pub fn save<T: Record>(&self, k: &str, data: &T) -> io::Result<()> {
        if !data.valid() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let [p, b, c] = self.paths(k);
        let tmp = p.with_extension("tmp");
        for dir in ["config", "saves", "backups", "logs", "screenshots"] {
            fs::create_dir_all(self.0.join(dir))?
        }
        let mut f = fs::File::create(&tmp)?;
        f.write_all(
            ron::to_string(&File { version: 1, data })
                .map_err(io::Error::other)?
                .as_bytes(),
        )?;
        f.sync_all()?;
        drop(f);
        if decode::<T>(&tmp).is_none() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if decode::<T>(&p).is_some() {
            if decode::<T>(&b).is_some() {
                fs::copy(&b, c)?;
            }
            fs::copy(&p, b)?;
        }
        fs::rename(tmp, p)
    }
}
