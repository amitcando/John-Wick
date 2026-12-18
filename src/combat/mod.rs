use crate::*;
use bevy_app::{App, Plugin, Update};
use bevy_ecs::prelude::*;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
pub const GOAL: usize = 8 * W + 30;
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
pub struct Stats {
    pub time: f32,
    pub kills: u32,
    pub hits: u32,
    pub shots: u32,
    pub damage: u32,
    pub melee: u32,
    pub silent: u32,
    pub deaths: u32,
    pub rolls: u32,
    pub last: bool,
    pub boss: bool,
}
impl Stats {
    pub fn rank(&self) -> usize {
        (self.deaths.min(5) + self.damage / 100 + (self.time / 900.) as u32).min(5) as usize
    }
    pub fn accuracy(&self) -> u32 {
        self.hits.saturating_mul(100) / self.shots.max(1)
    }
}
pub const RANK: [&str; 6] = ["S+", "S", "A", "B", "C", "D"];
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Run {
    #[serde(default)]
    pub chapter: usize,
    pub stage: usize,
    pub mode: usize,
    pub hp: f32,
    pub mag: [i32; 5],
    pub spare: [i32; 5],
    pub gun: usize,
    pub bombs: i32,
    pub stats: Stats,
}
impl Run {
    pub fn start(b: &Book, mode: usize) -> Self {
        Self {
            chapter: 0,
            stage: 0,
            mode,
            hp: 100.,
            mag: std::array::from_fn(|i| b.guns[i].1),
            spare: std::array::from_fn(|i| b.guns[i].1 * b.modes[mode].3),
            gun: 0,
            bombs: 2,
            stats: Stats::default(),
        }
    }
    pub fn chapter_start(b: &Book, mode: usize, chapter: usize) -> Self {
        Self {
            chapter,
            ..Self::start(b, mode)
        }
    }
    pub fn mission(&self) -> usize {
        self.chapter * 5 + self.stage / 3
    }
    pub fn unlocked(&self) -> usize {
        if self.chapter > 0 {
            return 5;
        }
        match self.stage {
            0..=2 => 1,
            3..=5 => 2,
            6..=8 => 3,
            9..=11 => 4,
            _ => 5,
        }
    }
    pub fn select(&mut self, i: usize) -> bool {
        if i < self.unlocked() && i != self.gun {
            self.gun = i;
            true
        } else {
            false
        }
    }
    pub fn reload(&mut self, b: &Book) {
        let i = self.gun;
        let n = (b.guns[i].1 - self.mag[i]).min(self.spare[i]);
        self.mag[i] += n;
        self.spare[i] -= n
    }
    pub fn checkpoint(&self) -> bool {
        self.mode != 4 && (self.mode != 3 || self.stage.is_multiple_of(3))
    }
}
#[derive(Default, Resource, Clone, Copy)]
pub struct Input {
    pub dir: Vec2,
    pub aim: Vec2,
    /// Absolute aim point in map units. Stick input uses the aim direction instead.
    pub target: Option<Vec2>,
    pub auto_aim: bool,
    pub fire: bool,
    pub fire_pressed: bool,
    pub focus: bool,
    pub run: bool,
    pub crouch: bool,
    pub roll: bool,
    pub reload: bool,
    pub melee: bool,
    pub interact: bool,
    pub enter_door: bool,
    pub grenade: bool,
    pub next: bool,
    pub slot: Option<usize>,
    pub slow: bool,
}
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Ai {
    Idle,
    Patrol,
    Investigate,
    Suspicious,
    Alert,
    Chase,
    Attack,
    TakeCover,
    Reload,
    Retreat,
    Dead,
}
#[derive(Clone)]
pub struct Enemy {
    pub p: Vec2,
    pub kind: usize,
    pub hp: i32,
    pub state: Ai,
    pub timer: f32,
    pub memory: f32,
    pub target: Vec2,
    pub burst: i32,
    pub hit: f32,
    pub home: Vec2,
}
#[derive(Resource)]
pub struct Arena {
    pub dog: Companion,
    pub run: Run,
    pub p: Vec2,
    pub aim: Vec2,
    pub g: Vec<u8>,
    pub foes: Vec<Enemy>,
    pub stamina: f32,
    pub dodge: f32,
    pub roll_dir: Vec2,
    pub cooldown: f32,
    pub shot_buffer: f32,
    pub reload: f32,
    pub hurt: f32,
    pub flash: f32,
    pub beam: Vec2,
    pub noise: f32,
    pub done: bool,
    pub slow: f32,
    pub sound: Option<Cue>,
    pub step: f32,
    pub swing: f32,
    pub loot: Vec<Vec2>,
    pub blast: Option<(Vec2, f32)>,
}
impl Arena {
    pub fn spawn(b: &Book, run: Run) -> Self {
        let s = run.stage;
        let g = grid(&b.maps[run.mission()], s % 3);
        let mut foes = vec![];
        let dist = field(&g, GOAL);
        let mut places: Vec<_> = (0..N)
            .filter(|i| i % W > 8 && dist[*i] < u16::MAX && *i != GOAL)
            .collect();
        for k in 0..if s < 2 && run.chapter == 0 {
            s + 1
        } else {
            3 + s / 2 + usize::from(run.chapter > 2)
        } {
            let index = if run.chapter == 0 && s < 2 && k == 0 {
                places.iter().position(|&i| i == 8 * W + 13).unwrap_or(0)
            } else {
                (k * 53 + s * 31 + run.chapter * 17) % places.len()
            };
            let p = center(places.swap_remove(index));
            let kind = if s == 11 && k == 0 {
                5
            } else {
                (s + k) % (2 + s / 3).min(5)
            };
            foes.push(Enemy {
                p,
                kind,
                hp: [70, 55, 80, 150, 110, 630][kind],
                state: Ai::Idle,
                timer: 0.,
                memory: 0.,
                target: p,
                burst: 0,
                hit: 0.,
                home: p,
            })
        }
        Self {
            run,
            dog: Companion::default(),
            p: center(W * 8 + 1),
            aim: Vec2::X,
            g,
            foes,
            stamina: 100.,
            dodge: 0.,
            roll_dir: Vec2::X,
            cooldown: 0.,
            shot_buffer: 0.,
            reload: 0.,
            hurt: 0.,
            flash: 0.,
            beam: Vec2::ZERO,
            noise: 0.,
            done: false,
            slow: 0.,
            sound: None,
            step: 0.,
            swing: 0.,
            loot: vec![],
            blast: None,
        }
    }
    pub fn clear(&self) -> bool {
        self.foes
            .iter()
            .all(|e| e.hp <= 0 || (self.run.stage / 3 == 2 && e.memory <= 0.))
    }
    pub fn near(&self) -> bool {
        self.p.distance(center(GOAL)) < 1.3
    }
    fn strike(&mut self, i: usize, dmg: i32, melee: bool) {
        let e = &mut self.foes[i];
        e.hp -= if self.dog.rage > 0. {
            dmg + dmg / 2
        } else {
            dmg
        };
        e.hit = 0.12;
        if e.hp <= 0 {
            e.state = Ai::Dead;
            let st = &mut self.run.stats;
            st.kills += 1;
            st.boss |= e.kind == 5;
            if melee {
                st.melee += 1;
                if e.memory <= 0. {
                    st.silent += 1
                }
            }
            self.loot.push(e.p);
            self.slow = 0.11;
        }
    }
    /// Use the same obstruction checks as combat, after the player's movement.
    pub fn auto_target(&self, input: Input) -> Option<Vec2> {
        if !input.auto_aim
            || input.focus
            || input.grenade
            || input.interact
            || self.run.unlocked() == 0
        {
            return None;
        }
        self.foes
            .iter()
            .filter(|e| e.hp > 0 && sight(&self.g, self.p, e.p))
            .min_by(|a, b| {
                a.p.distance_squared(self.p)
                    .total_cmp(&b.p.distance_squared(self.p))
            })
            .map(|e| e.p)
    }
    fn shoot(&mut self, b: &Book, input: Input, locked: bool) {
        let w = self.run.gun;
        self.run.mag[w] -= 1;
        self.run.stats.shots += 1;
        self.cooldown = b.guns[w].3;
        self.noise = 0.24;
        self.flash = 0.08;
        self.sound = Some(Cue::Shot(w));
        let mut hit = false;
        for j in 0..if w == 3 { 6 } else { 1 } {
            let spread = if locked && (w != 3 || j == 2) {
                0.
            } else if w == 3 {
                (j as f32 - 2.5) * 0.065
            } else if input.focus {
                0.
            } else {
                (self.step * 39.).sin() * 0.038
            };
            let v = Vec2::from_angle(spread).rotate(self.aim);
            for n in 1..400 {
                let q = self.p + v * n as f32 * 0.09;
                self.beam = q;
                let id = cell(q);
                if self.g[id] != b'.' {
                    if self.g[id] == b'c' {
                        self.g[id] = b'.'
                    }
                    break;
                }
                if let Some(i) = self
                    .foes
                    .iter()
                    .position(|e| e.hp > 0 && e.p.distance(q) < 0.46)
                {
                    let crit = input.focus && (self.foes[i].p - self.p).perp_dot(v).abs() < 0.13;
                    self.strike(i, b.guns[w].2 * if crit { 2 } else { 1 }, false);
                    hit = true;
                    break;
                }
            }
        }
        if hit {
            self.run.stats.hits += 1;
            self.run.stats.last |= self.run.mag[w] == 0
        }
    }
    fn player(&mut self, b: &Book, a: Input, dt: f32) {
        self.run.stats.time += dt;
        self.step += dt;
        for t in [
            &mut self.cooldown,
            &mut self.shot_buffer,
            &mut self.flash,
            &mut self.hurt,
            &mut self.noise,
            &mut self.dodge,
            &mut self.slow,
            &mut self.swing,
        ] {
            *t = (*t - dt).max(0.)
        }
        if let Some((_, t)) = &mut self.blast {
            *t -= dt;
            if *t <= 0. {
                self.blast = None
            }
        }
        if a.aim.length() > 0.01 {
            self.aim = a.aim.normalize()
        }
        let dir = a.dir.clamp_length_max(1.);
        if a.roll && self.stamina >= 30. && self.dodge == 0. {
            self.run.stats.rolls += 1;
            self.stamina -= 30.;
            self.dodge = 0.27;
            self.roll_dir = if dir == Vec2::ZERO { self.aim } else { dir }
        }
        let vel = if self.dodge > 0. {
            self.roll_dir * 10.
        } else if a.run && self.stamina > 1. && dir != Vec2::ZERO {
            self.stamina -= dt * 24.;
            dir * 5.8
        } else {
            self.stamina = (self.stamina + dt * 16.).min(100.);
            dir * if a.crouch {
                1.6
            } else if a.focus {
                2.4
            } else {
                3.65
            }
        };
        let old = self.p;
        slide(&self.g, &mut self.p, vel * dt);
        self.dog.follow(old, self.p);
        // Resolve the crosshair after collision and movement on every simulation tick.
        let lock = self.auto_target(a);
        if let Some(target) = lock.or(a.target)
            && let Some(v) = (target - self.p).try_normalize()
        {
            self.aim = v
        }
        if a.fire_pressed && self.reload <= 0. && self.dodge <= 0. {
            self.shot_buffer = 0.12;
        }
        if old != self.p && !a.crouch && (self.step * 3.).floor() != ((self.step - dt) * 3.).floor()
        {
            self.sound = Some(Cue::Step)
        }
        if a.interact && !self.near() && self.run.stage / 3 == 1 {
            let id = cell(self.p + self.aim * 0.85);
            if self.g[id] == b'c' {
                self.g[id] = b'.';
                self.run.spare[self.run.gun] += 8;
                self.noise = 0.3;
                self.sound = Some(Cue::Switch)
            }
        }
        if let Some(i) = self.loot.iter().position(|p| p.distance(self.p) < 0.72) {
            self.loot.swap_remove(i);
            self.run.hp = (self.run.hp + 9.).min(100.);
            self.run.spare[self.run.gun] += 4
        }
        if a.enter_door && self.near() && self.clear() {
            if self.run.chapter == 0 && self.run.stage == 1 {
                self.run.spare[0] += b.guns[0].1;
                self.run.reload(b);
            }
            self.done = true;
            return;
        }
        if self.reload > 0. {
            self.reload -= dt;
            if self.reload <= 0. {
                self.run.reload(b)
            }
        }
        if self.cooldown > 0. || self.dodge > 0. {
            return;
        }
        let w = self.run.gun;
        if let Some(i) = a
            .slot
            .or_else(|| a.next.then(|| (w + 1) % self.run.unlocked().max(1)))
            && self.run.select(i)
        {
            self.shot_buffer = 0.;
            self.reload = 0.;
            self.cooldown = 0.25;
            self.sound = Some(Cue::Switch);
            return;
        }
        if a.melee {
            self.swing = 0.22;
            self.cooldown = 0.42;
            self.sound = Some(Cue::Strike);
            if let Some(i) = self.foes.iter().position(|e| {
                e.hp > 0 && e.p.distance(self.p) < 1.65 && sight(&self.g, self.p, e.p)
            }) {
                self.strike(i, if self.foes[i].memory <= 0. { 180 } else { 85 }, true)
            }
            return;
        }
        if self.run.unlocked() == 0 {
            return;
        }
        if a.grenade && self.run.bombs > 0 {
            self.run.bombs -= 1;
            let mut q = self.p;
            for _ in 0..70 {
                let r = q + self.aim * 0.1;
                if self.g[cell(r)] != b'.' {
                    break;
                }
                q = r
            }
            self.blast = Some((q, 0.35));
            self.noise = 0.3;
            self.sound = Some(Cue::Blast);
            self.cooldown = 0.6;
            for i in 0..self.foes.len() {
                let e = &self.foes[i];
                if e.hp > 0 && e.p.distance(q) < 3.5 && sight(&self.g, q, e.p) {
                    self.strike(i, 150, false)
                }
            }
            return;
        }
        if self.reload > 0. {
            return;
        }
        let firing = a.fire || self.shot_buffer > 0.;
        if (a.reload || firing && self.run.mag[w] == 0)
            && self.run.spare[w] > 0
            && self.run.mag[w] < b.guns[w].1
        {
            self.reload = b.guns[w].4;
            self.sound = Some(Cue::Reload)
        } else if firing && self.run.mag[w] > 0 {
            self.shot_buffer = 0.;
            self.shoot(b, a, lock.is_some())
        }
    }
}
pub struct Combat;
impl Plugin for Combat {
    fn build(&self, app: &mut App) {
        app.init_resource::<Input>()
            .add_systems(Update, (advance, guards).chain());
    }
}
pub const DT: f32 = 1. / 60.;
fn advance(mut a: ResMut<Arena>, b: Res<Book>, input: Res<Input>) {
    if !a.done && a.run.hp > 0. {
        a.player(&b, *input, DT)
    }
}
fn guards(mut arena: ResMut<Arena>, b: Res<Book>, input: Res<Input>) {
    let a = &mut *arena;
    if a.done || a.run.hp <= 0. {
        return;
    }
    let dt = if input.slow && a.slow > 0. {
        DT * 0.35
    } else {
        DT
    };
    let mode = &b.modes[a.run.mode];
    for e in &mut a.foes {
        if e.hp <= 0 {
            continue;
        }
        e.hit -= dt;
        e.timer -= dt;
        e.memory = (e.memory - dt).max(0.);
        let range = e.p.distance(a.p);
        let boss = e.kind == 5;
        let phase = boss && e.hp <= 315;
        let sees = range
            < if input.crouch && e.memory == 0. {
                2.2
            } else {
                11.
            }
            && sight(&a.g, e.p, a.p);
        if sees || a.noise > 0. && range < 14. || e.hit > 0. {
            e.memory = 5.;
            if e.state != Ai::Attack {
                e.target = a.p
            }
        }
        if e.state == Ai::Attack {
            if e.timer <= 0. {
                if e.kind != 1
                    && a.dog.health > 0
                    && e.target.distance(a.dog.p) < if boss { 1.55 } else { 0.62 }
                    && sight(&a.g, e.p, a.dog.p)
                {
                    a.dog.hit();
                }
                if sees
                    && a.dodge == 0.
                    && a.hurt == 0.
                    && a.p.distance(e.target) < if boss { 1.8 } else { 1. }
                    && (e.kind != 1 || range < 1.65)
                {
                    let damage = mode.1 * [12., 18., 16., 14., 19., 30.][e.kind];
                    a.run.hp -= damage;
                    a.run.stats.damage += damage.ceil() as u32;
                    a.hurt = 0.42;
                    a.sound = Some(Cue::Impact)
                }
                e.burst += 1;
                e.state = if e.burst % 3 == 0 {
                    Ai::Reload
                } else if phase {
                    Ai::Retreat
                } else {
                    Ai::Alert
                };
                e.timer = if e.state == Ai::Reload { 1.8 } else { 0.46 };
            }
            continue;
        }
        if e.timer > 0. && matches!(e.state, Ai::Reload | Ai::Alert | Ai::Suspicious) {
            continue;
        }
        if sees && matches!(e.state, Ai::Idle | Ai::Patrol) {
            e.state = Ai::Suspicious;
            e.timer = mode.2;
            continue;
        }
        if sees && range < if e.kind == 1 { 1.3 } else { 9. } && e.timer <= 0. {
            e.state = Ai::Attack;
            e.timer = mode.2
                * if phase {
                    0.8
                } else if boss {
                    1.6
                } else {
                    1.
                };
            // A ranged enemy warns before aiming its second shot at the companion.
            e.target = if e.kind != 1
                && e.burst % 3 == 1
                && a.dog.health > 0
                && e.p.distance(a.dog.p) < 10.
                && sight(&a.g, e.p, a.dog.p)
            {
                a.dog.p
            } else {
                a.p
            };
            continue;
        }
        if e.memory == 0. {
            e.state = Ai::Patrol;
            let j = cell(e.home);
            e.target = if (a.step as i32 + j as i32) % 8 < 4 && a.g[j + 1] == b'.' {
                center(j + 1)
            } else {
                e.home
            }
        } else if e.state == Ai::Retreat && e.timer > 0. {
            e.target = e.home
        } else if e.hp < 30 && sees && e.timer <= 0. && range >= 9. {
            e.state = Ai::TakeCover;
            e.target = e.home;
            e.timer = 0.6
        } else {
            e.state = if sees { Ai::Chase } else { Ai::Investigate }
        }
        let i = cell(e.p);
        let dest = cell(e.target);
        let q = if i == dest {
            e.target
        } else {
            let f = field(&a.g, dest);
            let j = [i - 1, i + 1, i - W, i + W]
                .into_iter()
                .min_by_key(|x| f[*x])
                .unwrap_or(i);
            if f[j] >= f[i] {
                e.target = e.home;
                continue;
            }
            let next = center(j);
            let offset = e.p - center(i);
            if offset.perp_dot(next - center(i)).abs() > 0.12 {
                center(i)
            } else {
                next
            }
        };
        let speed = if e.memory == 0. {
            0.65
        } else if e.kind == 1 || phase {
            3.1
        } else {
            1.65
        };
        let delta = (q - e.p).clamp_length_max(speed * dt);
        slide(&a.g, &mut e.p, delta);
    }
}
