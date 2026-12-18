use macroquad::prelude::*;
use std::collections::VecDeque;
pub const W: usize = 32;
pub const N: usize = W * 16;
pub fn center(i: usize) -> Vec2 {
    vec2((i % W) as f32 + 0.5, (i / W) as f32 + 0.5)
}
pub fn cell(p: Vec2) -> usize {
    p.y as usize * W + p.x as usize
}
pub fn grid(rows: &[String], sector: usize) -> Vec<u8> {
    let mut g = vec![b'#'; N];
    for (y, row) in rows.iter().enumerate() {
        for (x, v) in row.bytes().enumerate() {
            let i = if sector == 1 { 30 - x } else { x + 1 };
            let j = if sector == 2 { 14 - y } else { y + 1 };
            g[j * W + i] = v
        }
    }
    g
}
pub fn slide(g: &[u8], p: &mut Vec2, d: Vec2) {
    for a in [vec2(d.x, 0.), vec2(0., d.y)] {
        let q = *p + a;
        if [-0.31, 0.31].iter().all(|x| {
            [-0.31, 0.31]
                .iter()
                .all(|y| g.get(cell(q + vec2(*x, *y))) == Some(&b'.'))
        }) {
            *p = q
        }
    }
}
pub fn sight(g: &[u8], a: Vec2, b: Vec2) -> bool {
    let n = (a.distance(b) / 0.09).floor() as i32;
    let dir = (b - a).normalize_or_zero();
    (0..=n).all(|i| g.get(cell(a + dir * i as f32 * 0.09)) == Some(&b'.'))
}
pub fn field(g: &[u8], target: usize) -> Vec<u16> {
    let mut dist = vec![u16::MAX; N];
    let mut q = VecDeque::from([target]);
    dist[target] = 0;
    while let Some(i) = q.pop_front() {
        for j in [i - 1, i + 1, i - W, i + W] {
            if g[j] == b'.' && dist[j] == u16::MAX {
                dist[j] = dist[i] + 1;
                q.push_back(j)
            }
        }
    }
    dist
}
