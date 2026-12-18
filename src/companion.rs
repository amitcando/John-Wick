//! Companion state is scoped to a sector, just like hostile actors.
use crate::{DT, W, center};
use macroquad::prelude::*;
use std::collections::VecDeque;

pub const RAGE_SECONDS: f32 = 6.;
pub const CRY_TIMES: [(f32, f32); 2] = [(0., 0.61), (0.82, 1.66)];
pub struct Companion {
    pub p: Vec2,
    pub facing_left: bool,
    pub stride: f32,
    pub health: u8,
    pub rage: f32,
    pub hurt: f32,
    trail: VecDeque<Vec2>,
    trail_length: f32,
    shout_pending: bool,
}
impl Default for Companion {
    fn default() -> Self {
        Self {
            p: center(9 * W + 1),
            facing_left: false,
            stride: 0.,
            health: 2,
            rage: 0.,
            hurt: 0.,
            trail_length: 1.,
            trail: VecDeque::from([center(8 * W + 1)]),
            shout_pending: false,
        }
    }
}
impl Companion {
    /// Consume a single paired vocal cue, independent of weapon and UI sounds.
    pub fn take_outcry(&mut self) -> bool {
        std::mem::take(&mut self.shout_pending)
    }
    pub fn hit(&mut self) {
        if self.health == 0 || self.hurt > 0. {
            return;
        }
        self.health -= 1;
        self.hurt = 0.65;
        if self.health == 0 {
            self.rage = RAGE_SECONDS;
            self.shout_pending = true;
        }
    }
    pub fn follow(&mut self, old: Vec2, player: Vec2) {
        self.rage = (self.rage - DT).max(0.);
        self.hurt = (self.hurt - DT).max(0.);
        if self.health == 0 {
            return;
        }
        // Retrace the two axis-aligned legs of each successful collision step.
        // Only record real displacements. Rolls leave a longer path to catch up on.
        let bend = vec2(player.x, old.y);
        for (from, to) in [(old, bend), (bend, player)] {
            if from != to {
                self.trail_length += from.distance(to);
                self.trail.push_back(to)
            }
        }
        let mut budget = (self.trail_length - 1.).clamp(0., 9. * DT);
        while let Some(&next) = self.trail.front() {
            if budget <= 0. {
                break;
            }
            let delta = next - self.p;
            let d = delta.length();
            if delta.x.abs() > 0.001 {
                self.facing_left = delta.x < 0.
            }
            let moved = d.min(budget);
            self.trail_length -= moved;
            self.stride += moved * 6.;
            if d > budget {
                self.p += delta * (budget / d);
                break;
            }
            self.p = next;
            budget -= moved;
            self.trail.pop_front();
            if budget <= 0. {
                break;
            }
        }
    }
}
