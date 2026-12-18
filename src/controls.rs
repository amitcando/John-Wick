use super::*;
use std::collections::HashSet;
#[derive(Default)]
pub struct DesktopInput {
    pub keys: HashSet<KeyCode>,
    pub taps: HashSet<KeyCode>,
    pub firing: bool,
    pub clicked: bool,
    pub focus: bool,
    pub toggle_focus: bool,
}
impl DesktopInput {
    fn read() -> Self {
        Self {
            keys: get_keys_down(),
            taps: get_keys_pressed(),
            firing: is_mouse_button_down(MouseButton::Left),
            clicked: is_mouse_button_pressed(MouseButton::Left),
            focus: is_mouse_button_down(MouseButton::Right),
            toggle_focus: is_mouse_button_pressed(MouseButton::Right),
        }
    }
}
use gilrs::{Axis, Button, EventType, Gilrs};
#[derive(Default)]
pub struct Pad {
    pub desktop: DesktopInput,
    pub stick: Vec2,
    pub aim: Vec2,
    pub taps: Vec<Button>,
    pub held: Vec<Button>,
}
impl Pad {
    pub fn read(device: &mut Option<Gilrs>, dead: u8) -> Self {
        let mut pad = Self {
            desktop: DesktopInput::read(),
            ..Default::default()
        };
        if let Some(g) = device {
            while let Some(ev) = g.next_event() {
                if let EventType::ButtonPressed(b, _) = ev.event {
                    pad.taps.push(b)
                }
            }
            if let Some((_, p)) = g.gamepads().next() {
                let stick = |x, y| {
                    let v = vec2(p.value(x), -p.value(y));
                    if v.length() > dead as f32 / 10. {
                        v
                    } else {
                        Vec2::ZERO
                    }
                };
                pad.stick = stick(Axis::LeftStickX, Axis::LeftStickY);
                pad.aim = stick(Axis::RightStickX, Axis::RightStickY);
                for b in [
                    Button::RightTrigger2,
                    Button::LeftTrigger2,
                    Button::LeftThumb,
                    Button::RightThumb,
                ] {
                    if p.is_pressed(b) {
                        pad.held.push(b)
                    }
                }
            }
        }
        pad
    }
    pub fn tap(&self, b: Button) -> bool {
        self.taps.contains(&b)
    }
    pub fn actions(&self, s: &Settings, mouse: Vec2, p: Vec2, toggle: &mut bool) -> Input {
        use Button::*;
        let keys = &self.desktop.keys;
        let taps = &self.desktop.taps;
        let down = |i: usize| keys.iter().any(|k| format!("{k:?}") == s.keys[i]);
        let press = |i: usize| taps.iter().any(|k| format!("{k:?}") == s.keys[i]);
        let held = |b| self.held.contains(&b);
        if self.desktop.toggle_focus {
            *toggle = !*toggle
        }
        let free_key = |key: KeyCode| !s.keys.contains(&format!("{key:?}"));
        let arrow = |key| i32::from(free_key(key) && keys.contains(&key)) as f32;
        let arrows = vec2(
            arrow(KeyCode::Right) - arrow(KeyCode::Left),
            arrow(KeyCode::Down) - arrow(KeyCode::Up),
        );
        let direction = if arrows != Vec2::ZERO {
            arrows.normalize()
        } else {
            self.aim
        };
        let keyboard_fire = free_key(KeyCode::J);
        Input {
            auto_aim: s.auto_aim && direction == Vec2::ZERO,
            dir: self.stick
                + vec2(
                    down(3) as i32 as f32 - down(1) as i32 as f32,
                    down(2) as i32 as f32 - down(0) as i32 as f32,
                ),
            aim: if direction != Vec2::ZERO {
                direction
            } else {
                mouse - p
            },
            target: (direction == Vec2::ZERO).then_some((mouse - world(Vec2::ZERO)) / 30.),
            fire: self.desktop.firing
                || held(RightTrigger2)
                || (keyboard_fire && keys.contains(&KeyCode::J)),
            fire_pressed: self.desktop.clicked
                || self.tap(RightTrigger2)
                || (keyboard_fire && taps.contains(&KeyCode::J)),
            focus: held(LeftTrigger2)
                || if s.values[17] == 1 {
                    *toggle
                } else {
                    self.desktop.focus
                },
            run: down(6) || held(LeftThumb),
            crouch: down(7) || held(RightThumb),
            roll: press(5) || self.tap(East),
            reload: press(4) || self.tap(West),
            melee: down(9) || self.tap(RightTrigger),
            interact: press(8) || self.tap(South),
            enter_door: taps.contains(&KeyCode::Enter)
                || taps.contains(&KeyCode::KpEnter)
                || self.tap(South),
            grenade: press(11) || self.tap(LeftTrigger),
            next: press(10) || self.tap(North),
            slot: (0..4).find(|i| press(12 + i)),
            slow: s.values[18] == 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_only_aim_and_shoot_during_strafe() {
        let mut pad = Pad::default();
        pad.desktop
            .keys
            .extend([KeyCode::A, KeyCode::Up, KeyCode::Right, KeyCode::J]);
        let mut s = Settings::default();
        let a = pad.actions(&s, Vec2::ZERO, Vec2::ZERO, &mut false);
        assert_eq!(a.dir, -Vec2::X);
        assert!(a.fire && a.target.is_none() && !a.auto_aim);
        assert!(a.aim.x > 0. && a.aim.y < 0.);
        assert!(s.bind(4, "J".into()));
        assert!(!pad.actions(&s, Vec2::ZERO, Vec2::ZERO, &mut false).fire);
    }
    #[test]
    fn mouse_tap_while_running_and_aiming() {
        let mut pad = Pad::default();
        pad.desktop
            .keys
            .extend([KeyCode::W, KeyCode::D, KeyCode::LeftShift]);
        pad.desktop.clicked = true;
        pad.desktop.focus = true;
        let target = vec2(8., 3.);
        let a = pad.actions(&Settings::default(), world(target), Vec2::ZERO, &mut false);
        assert_eq!(a.target, Some(target));
        assert_eq!(a.dir, vec2(1., -1.));
        assert!(a.run && a.fire_pressed && a.focus);
    }
}
