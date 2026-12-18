mod rooftop;
use super::*;
pub const GOLD: u32 = 0xe1bb73;
pub const INK: u32 = 0x09090b;
pub const SILVER: u32 = 0xe4e4e7;
pub const RED: u32 = 0xff5564;
pub const BLUE: u32 = 0x76deff;
pub fn c(v: u32) -> Color {
    Color::from_hex(v)
}
pub fn boxel(x: f32, y: f32, w: f32, h: f32, t: u32) {
    draw_rectangle(x, y, w, h, c(t))
}
pub fn label(x: f32, y: f32, size: f32, s: &str, t: u32) {
    draw_text(s, x, y, size, c(t));
}
pub fn line(a: Vec2, b: Vec2, w: f32, t: u32) {
    draw_line(a.x, a.y, b.x, b.y, w, c(t))
}
pub fn menu_arrow(x: f32, y: f32) {
    boxel(x - 10., y - 2., 13., 4., GOLD);
    for i in 0..5 {
        let d = i as f32 * 2.;
        boxel(x + 4. - d, y - 2. - d, 5., 4., GOLD);
        boxel(x + 4. - d, y - 2. + d, 5., 4., GOLD);
    }
}
fn exit_door(p: Vec2, ready: bool) {
    let (x, y) = (p.x, p.y);
    let light = if ready { 0x68f7c6 } else { RED };
    boxel(x - 16., y - 32., 32., 48., INK);
    boxel(x - 14., y - 30., 28., 44., 0x796781);
    boxel(x - 12., y - 28., 24., 42., INK);
    boxel(x - 10., y - 26., 20., 40., 0x353249);
    boxel(x - 8., y - 24., 16., 36., 0x48435a);
    boxel(x - 6., y - 21., 12., 10., INK);
    boxel(
        x - 5.,
        y - 20.,
        10.,
        8.,
        if ready { 0x296555 } else { 0x632638 },
    );
    boxel(x + 3., y - 5., 6., 3., GOLD);
    boxel(x - 16., y + 12., 32., 3., GOLD);
    boxel(x - 15., y - 45., 30., 14., INK);
    label(x - 12., y - 34., 13., "EXIT", light);
    boxel(x - 11., y - 30., 22., 2., light);
    if ready {
        boxel(x - 12., y - 26., 2., 38., light);
        boxel(x - 10., y + 10., 20., 2., light);
    }
}
fn door_prompt(p: Vec2, ready: bool) {
    let (msg, tint) = if ready {
        ("Press Enter to go through the door", GOLD)
    } else {
        ("Clear threats to unlock the door", RED)
    };
    let width = measure_text(msg, None, 20, 1.).width + 24.;
    let x = p.x + 30. - width;
    boxel(x, p.y - 87., width, 30., INK);
    boxel(x, p.y - 59., width, 2., tint);
    label(x + 12., p.y - 66., 20., msg, tint);
}
pub fn reticle(p: Vec2, r: f32) {
    draw_circle_lines(p.x, p.y, r + 0.6, 3.5, c(INK));
    draw_circle_lines(p.x, p.y, r, 2., c(GOLD));
    draw_circle(p.x, p.y, 1.2, WHITE);
}
fn pixels(data: &str, p: Vec2, z: f32, t: u32, mirror: bool) {
    for (y, row) in data.lines().enumerate() {
        for (x, k) in row.bytes().enumerate() {
            let tint = match k {
                b'x' => t,
                b'h' => 0x222338,
                b'k' => 0x090c18,
                b'l' => 0xb99589,
                b's' => 0x986459,
                _ => continue,
            };
            let dx = if mirror { 14. - x as f32 } else { x as f32 };
            boxel(p.x + dx * z, p.y + y as f32 * z, z + 0.1, z + 0.1, tint)
        }
    }
}
fn rain(time: f32, n: usize) {
    for i in 0..n {
        let x = (i as f32 * 117.9 - time * 77.).rem_euclid(990.);
        let y = (i as f32 * 79.34 + time * (240. + (i % 4) as f32 * 51.)) % 540.;
        draw_line(x, y, x - 3., y + 13., 1., Color::new(0.66, 0.79, 1., 0.24))
    }
}
pub fn city(t: f32, wet: bool) {
    for i in 0..90 {
        let v = i as f32 / 90.;
        draw_rectangle(
            0.,
            i as f32 * 6.,
            960.,
            6.,
            Color::new(0.055 + v * 0.49, 0.06 + v * 0.19, 0.15 + v * 0.48, 1.),
        )
    }
    for i in 0..28 {
        draw_rectangle(
            (i as f32 * 95. + t * 6.) % 1160. - 200.,
            (i * 39 % 170) as f32,
            200.,
            6.,
            Color::new(0.1, 0.06, 0.21, 0.16),
        )
    }
    for layer in 0..3 {
        for i in 0..24 {
            let k = i * 137 + layer * 311;
            let x = (i * 45 + layer * 15) as f32;
            let y = 105. + (k * k % 205) as f32 + layer as f32 * 60.;
            let base = [0x463662, 0x242342, 0x10142b][layer];
            boxel(x, y, 44., 450., base);
            boxel(x + 8., y - 10., 22., 10., base);
            boxel(x + 10., y - 44., 2., 40., base);
            let neon = if i % 3 == 0 { 0xf05585 } else { 0x5286ff };
            if (t * 2. + i as f32).sin() > 0. {
                boxel(x + 10., y - 44., 3., 3., RED)
            }
            if layer > 0 {
                boxel(x + 1., y, 2., 92., neon)
            }
            for j in 0..30 {
                for a in 0..5 {
                    if (a * 13 + j * 17 + k) % 7 < 2 {
                        boxel(
                            x + 6. + a as f32 * 7.,
                            y + 7. + j as f32 * 9.,
                            4.,
                            3.,
                            if j % 5 == 0 { GOLD } else { neon },
                        )
                    }
                }
            }
        }
    }
    boxel(0., 437., 960., 103., 0x101124);
    boxel(0., 435., 960., 3., 0x59658a);
    for i in 0..170 {
        boxel(
            (i * 331 % 960) as f32 + (t * 2. + i as f32).sin() * 5.,
            440. + (i * 29 % 95) as f32,
            (i % 34 + 3) as f32,
            2.,
            [0x253256, 0x302442, 0x151933][i % 3],
        )
    }
    for i in 0..120 {
        draw_rectangle(
            i as f32 * 6.,
            0.,
            6.,
            540.,
            Color::new(0.022, 0.026, 0.057, (1.2 - i as f32 / 100.).clamp(0., 0.97)),
        )
    }
    rooftop::coupe(t);
    rooftop::seated(t);
    pixels(
        include_str!("../assets/characters/vale.txt"),
        vec2(646., 214. + (t * 2.).sin().round()),
        6.,
        0x668fff,
        false,
    );
    if wet {
        rain(t, 240)
    }
}
pub fn world(p: Vec2) -> Vec2 {
    p * 30. + vec2(0., 30.)
}
fn actor(p: Vec2, v: Vec2, t: u32, stride: f32, z: f32) {
    let p = world(p);
    for d in [-1., 1.] {
        boxel(p.x + 5. * d - 4., p.y + 8. + stride * d, 7., 8., INK)
    }
    pixels(
        include_str!("../assets/characters/field.txt"),
        p - vec2(7.5 * z, 9. * z),
        z,
        t,
        v.x < 0.,
    );
    line(p, p + v * 21., 6., INK);
    line(p + v * 11., p + v * 22., 2., t)
}
pub fn arena(a: &Arena, b: &Book, s: &Settings, t: f32, input: Input) {
    let m = a.run.stage / 3;
    let accent = [GOLD, BLUE, 0xfa69ee, 0xff8155, 0x95c5ff][(m + a.run.chapter) % 5];
    let v = s.values;
    for (i, &tile) in a.g.iter().enumerate() {
        let p = world(center(i)) - 15.;
        let (x, y) = (p.x, p.y);
        let floor = [0x302631, 0x222937, 0x281a3e, 0x33282a, 0x172639][m];
        boxel(x, y, 30., 30., floor);
        boxel(
            x,
            y,
            29.,
            29.,
            floor + if i % 3 == 0 { 0x060606 } else { 0x030303 },
        );
        if m == 1 && i % 6 == 0 || m == 3 && i % 32 == 18 {
            boxel(x, y, 2., 27., 0x998657)
        }
        if i % 9 == 1 {
            boxel(x + 7., y + 6., 9., 1., 0x464053)
        }
        if tile != b'.' {
            if v[13] == 0 {
                draw_rectangle(x + 5., y + 6., 30., 30., Color::new(0., 0., 0., 0.4))
            }
            boxel(x, y, 30., 30., 0x090c19);
            boxel(x + 1., y - 3., 28., 26., 0x44455b);
            boxel(x + 2., y - 1., 26., 22., 0x191b2c);
            if tile == b'c' {
                boxel(x + 3., y, 24., 19., 0x594353);
                for j in [5., 21.] {
                    boxel(x + j, y - 1., 3., 23., 0xb29179)
                }
                boxel(x + 10., y + 4., 9., 5., GOLD)
            } else if i % 4 == 0 {
                boxel(x + 3., y + 21., 24., 2., accent);
                for k in 1..6 {
                    draw_rectangle(
                        x + 3.,
                        y + 23. + k as f32 * 3.,
                        24.,
                        3.,
                        Color {
                            a: 0.18 / k as f32,
                            ..c(accent)
                        },
                    )
                }
            }
        }
    }
    details(a, m, t, accent);
    if m == 4 && v[12] == 0 {
        rain(t, 150)
    }
    for &p in &a.loot {
        let q = world(p);
        boxel(q.x - 6., q.y - 5., 12., 10., INK);
        boxel(q.x - 4., q.y - 1., 8., 2., BLUE);
        boxel(q.x - 1., q.y - 4., 2., 8., BLUE)
    }
    let end = world(center(GOAL));
    exit_door(end, a.clear());
    for e in &a.foes {
        let q = world(e.p);
        if e.hp <= 0 {
            line(q - vec2(10., 4.), q + vec2(10., 4.), 9., 0x160f1d);
            continue;
        }
        let tint = [RED, 0xf69361, 0xd48aff, 0xa4a9bd, 0xff2480, GOLD][e.kind];
        actor(
            e.p,
            (e.target - e.p).normalize_or_zero(),
            if e.hit > 0. && v[11] == 0 {
                0xffffff
            } else {
                tint
            },
            if matches!(e.state, Ai::Patrol | Ai::Chase) {
                (t * 15.).sin() * 3.
            } else {
                0.
            },
            if e.kind == 5 { 2.6 } else { 1.8 },
        );
        if e.state == Ai::Attack {
            line(q, world(e.target), 1.5, RED);
            label(q.x - 4., q.y - 20., 20., "!", GOLD)
        } else if e.memory > 0. {
            label(
                q.x - 8.,
                q.y - 18.,
                14.,
                if e.state == Ai::Reload { "R" } else { "^" },
                tint,
            )
        }
        if e.kind == 5 {
            boxel(340., 63., 280. * e.hp as f32 / 630., 5., RED);
            label(
                403.,
                84.,
                16.,
                &format!("{}  /  KEEPER", b.endings[a.run.chapter].0.to_uppercase()),
                GOLD,
            )
        }
    }
    rooftop::companion(a, s);
    let p = world(a.p);
    actor(
        a.p,
        if a.reload > 0. {
            -Vec2::Y
        } else if a.swing > 0. {
            Vec2::from_angle(a.swing * 13.).rotate(a.aim)
        } else {
            a.aim
        },
        if a.dog.rage > 0. { RED } else { BLUE },
        (a.step * if input.run { 22. } else { 14. }).sin() * input.dir.length() * 3.,
        if input.crouch || a.dodge > 0. {
            1.45
        } else {
            2.
        },
    );
    if a.flash > 0. && v[11] == 0 {
        line(p + a.aim * 20., world(a.beam), 1., GOLD);
        let base = p + a.aim * 21.;
        let side = a.aim.perp() * 3.;
        draw_triangle(base + side, base - side, base + a.aim * 10., c(GOLD));
        line(base, base + a.aim * 6., 2., 0xffffff);
    }
    if let Some((q, f)) = a.blast {
        for j in 0..20 {
            let d = Vec2::from_angle(j as f32 * 2.4);
            line(
                world(q) + d * (0.35 - f) * 220.,
                world(q) + d * (0.35 - f) * 300.,
                3.,
                GOLD,
            )
        }
    }
    if a.hurt > 0. {
        draw_rectangle_lines(0., 30., 960., 480., 10., c(RED))
    }
    if v[14] == 0 {
        boxel(0., 0., 960., 30., INK);
        boxel(0., 510., 960., 30., INK);
        let r = &a.run;
        let w = r.gun;
        label(
            16.,
            21.,
            21.,
            &format!(
                "0{}   /   {}    +    {}",
                r.chapter + 1,
                b.missions[r.mission()].0,
                b.missions[r.mission()].3[r.stage % 3]
            ),
            if v[9] > 0 { 0xffffff } else { GOLD },
        );
        label(
            745.,
            21.,
            19.,
            &format!(
                "HOSTILES   {:02}",
                a.foes.iter().filter(|e| e.hp > 0).count()
            ),
            SILVER,
        );
        label(
            16.,
            532.,
            20.,
            &format!(
                "HP {:03}     STA {:03}     G x{}",
                r.hp.max(0.) as i32,
                a.stamina as i32,
                r.bombs
            ),
            SILVER,
        );
        label(
            620.,
            532.,
            21.,
            &if r.unlocked() == 0 {
                "UNARMED".into()
            } else {
                format!(
                    "{}    {} / {}   {}",
                    b.guns[w].0,
                    r.mag[w],
                    r.spare[w],
                    if a.reload > 0. { "RELOAD" } else { "" }
                )
            },
            BLUE,
        );
    }
    if a.near() {
        door_prompt(end, a.clear());
    }
    rooftop::anger(a, s);
}
fn details(a: &Arena, m: usize, t: f32, accent: u32) {
    for (i, &tile) in a.g.iter().enumerate() {
        let q = world(center(i));
        let x = q.x - 15.;
        let y = q.y - 15.;
        if tile == b'.' {
            match m {
                0 => {
                    for j in [7., 15., 23.] {
                        boxel(x, y + j, 29., 1., 0x281f2a)
                    }
                    if (7..=9).contains(&(i / 32)) {
                        boxel(x, y, 30., 30., 0x461f37);
                        if i / 32 != 8 {
                            boxel(x, y + 14., 30., 2., 0x946055)
                        }
                    }
                }
                2 => {
                    let wave = (t * 2. + q.x * 0.008 + q.y * 0.014).sin();
                    let color = if wave > 0. { 0xe435ab } else { 0x3258ed };
                    draw_rectangle(
                        x + 2.,
                        y + 2.,
                        26.,
                        26.,
                        Color {
                            a: wave.abs() * 0.17,
                            ..c(color)
                        },
                    );
                    if i % 5 == 1 {
                        boxel(x + 4., y + 5., 4., 2., accent)
                    }
                }
                3 => {
                    if i / 32 == 8 {
                        for k in 0..4 {
                            boxel(x + k as f32 * 7., y, 3., 29., 0x21202a)
                        }
                        boxel(x, y + 1., 30., 2., 0x816142);
                        boxel(x, y + 27., 30., 2., 0x816142)
                    }
                }
                4 => {
                    for j in 0..3 {
                        let dx = (t * 1.7 + i as f32).sin() * 4.;
                        boxel(
                            x + 6. + dx,
                            y + ((i * 17 + j * 11) % 30) as f32,
                            13.,
                            1.,
                            0x2c405b,
                        )
                    }
                }
                _ => {}
            }
        }
        if m == 1
            && tile == b'c'
            && i % 32 < 31
            && a.g[i + 1] == b'c'
            && (i < 32 || a.g[i - 32] != b'c')
        {
            boxel(x + 3., y + 4., 54., 23., INK);
            boxel(x + 6., y + 1., 48., 28., 0x635266);
            boxel(x + 14., y + 4., 30., 22., 0x0e1926);
            boxel(x + 22., y + 4., 15., 22., 0x876c79);
            for yy in [5., 21.] {
                boxel(x + 4., y + yy, 4., 5., RED);
                boxel(x + 51., y + yy, 4., 5., GOLD)
            }
        }
        if tile == b'#' && i < 32 && i % 4 == 1 {
            for j in 0..10 {
                draw_rectangle(
                    x - 12. - j as f32 * 3.,
                    y + 27. + j as f32 * 7.,
                    54. + j as f32 * 6.,
                    7.,
                    Color {
                        a: (10 - j) as f32 * 0.014,
                        ..c(accent)
                    },
                )
            }
        }
    }
    if m == 2 {
        for j in 0..4 {
            let x = 142. + j as f32 * 225.;
            let dx = (t * 0.8 + j as f32).sin() * 115.;
            draw_triangle(
                vec2(x, 54.),
                vec2(x + dx - 95., 470.),
                vec2(x + dx + 90., 470.),
                Color {
                    a: 0.08,
                    ..c(if j % 2 == 0 { 0xff85ff } else { BLUE })
                },
            );
        }
    }
}
