//! Map raw motion and touchpad cursor motion to one independent game crosshair.
use macroquad::prelude::*;

#[derive(Default)]
pub struct Pointer {
    pos: Vec2,
    last_raw: Vec2,
    last_client: Option<Vec2>,
    grabbed: bool,
}

#[cfg(windows)]
fn client_position() -> Option<Vec2> {
    use winapi::shared::windef::POINT;
    use winapi::um::winuser::{GetActiveWindow, GetCursorPos, GetForegroundWindow, ScreenToClient};
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: Only the foreground window of this UI thread is used. Both
    // calls write to a live stack POINT and their results are checked.
    unsafe {
        let hwnd = GetActiveWindow();
        if hwnd.is_null()
            || hwnd != GetForegroundWindow()
            || GetCursorPos(&mut p) == 0
            || ScreenToClient(hwnd, &mut p) == 0
        {
            return None;
        }
    }
    Some(vec2(p.x as f32, p.y as f32) / screen_dpi_scale())
}

#[cfg(not(windows))]
fn client_position() -> Option<Vec2> {
    Some(mouse_position().into())
}

impl Pointer {
    fn update(&mut self, raw: Vec2, client: Option<Vec2>, gain: f32) {
        // Some touchpads send ordinary pointer movement without raw deltas.
        // Never add both sources for the same frame.
        let relative = raw - self.last_raw;
        let delta = if relative != Vec2::ZERO {
            relative
        } else {
            client
                .zip(self.last_client)
                .map_or(Vec2::ZERO, |(now, old)| now - old)
        };
        self.pos = (self.pos + delta * gain).clamp(Vec2::ZERO, vec2(960., 540.));
        self.last_raw = raw;
        self.last_client = client;
    }
    pub fn sample(
        &mut self,
        playing: bool,
        scale: f32,
        offset: Vec2,
        sensitivity: u8,
    ) -> (Vec2, bool) {
        let raw = Vec2::from(mouse_position());
        let client = client_position();
        let grab = playing && client.is_some();
        let previous = self.pos;
        if grab != self.grabbed {
            set_cursor_grab(grab);
            self.grabbed = grab;
            self.last_raw = raw;
            self.last_client = client;
        }
        if grab {
            self.update(raw, client, (0.5 + f32::from(sensitivity) * 0.1) / scale);
        } else if !playing {
            self.pos = client.unwrap_or(raw) / scale - offset;
        }
        show_mouse(!grab);
        (self.pos, self.pos != previous)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continued_motion_at_window_edge_and_touchpad_fallback() {
        let mut p = Pointer {
            pos: vec2(400., 120.),
            last_client: Some(vec2(600., 150.)),
            ..Default::default()
        };
        p.update(vec2(10., 0.), Some(vec2(615., 150.)), 1.);
        assert_eq!(p.pos, vec2(410., 120.));
        p.update(vec2(43., 0.), Some(vec2(615., 150.)), 1.);
        assert_eq!(p.pos, vec2(443., 120.));
        p.update(vec2(43., 0.), Some(vec2(615., 165.)), 1.);
        assert_eq!(p.pos, vec2(443., 135.));
    }
}
