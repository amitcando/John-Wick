use super::*;
// Pixel grid, with dimensions in four-pixel units.
fn car(x: i32, y: i32, w: i32, h: i32, tint: u32) {
    boxel(
        (276 + x * 4) as f32,
        (302 + y * 4) as f32,
        (w * 4) as f32,
        (h * 4) as f32,
        tint,
    )
}
fn wheel(x: i32) {
    for (r, tint) in [
        (9, 0x22233e),
        (8, 0x070911),
        (6, 0x131428),
        (5, 0x8187a6),
        (4, 0x242844),
        (3, 0x090a16),
    ] {
        for y in -r..=r {
            let dx = (((r * r - y * y) as f32).sqrt().round()) as i32;
            car(x - dx, 33 + y, 2 * dx + 1, 1, tint);
        }
    }
    for j in 0..5 {
        let v = Vec2::from_angle(j as f32 * 1.2566);
        for k in 1..5 {
            let p = v * k as f32;
            car(
                x + p.x.round() as i32,
                33 + p.y.round() as i32,
                1,
                1,
                0x9394b3,
            )
        }
    }
    car(x - 1, 32, 3, 3, 0x4b526d);
    car(x, 32, 1, 1, 0xf3ddba);
    car(x - 2, 28, 5, 1, 0xe2e1ec);
    car(x - 4, 29, 2, 1, 0x6daaff);
}
pub fn coupe(t: f32) {
    car(0, 40, 99, 3, 0x080819);
    car(6, 42, 86, 2, 0x090a18);
    // Sloping pillars and split side glass.
    for y in 0..14 {
        let left = 43 - 6 * y / 5;
        let right = 65 + 7 * y / 4;
        car(left, y + 2, right - left, 1, 0x9aa1ce);
        car(left + 1, y + 2, right - left - 1, 1, 0x242b49);
        if y > 1 {
            car(left + 3, y + 2, right - left - 6, 1, 0x090d20);
            car(left + 3, y + 2, 5, 1, 0x384471);
            car(left + 9, y + 2, 2, 1, 0x1e284f);
            car(60 + y / 4, y + 2, 2, 1, 0x65658d);
            car(right - 5, y + 2, 2, 1, 0x703454);
            car(49 - y, y + 2, 2, 1, 0x202746);
            car(53 - y, y + 2, 1, 1, 0x343751);
        }
    }
    car(44, 2, 22, 1, 0xded6ce);
    car(46, 3, 19, 1, 0x626987);
    car(33, 14, 29, 2, 0x090914);
    car(41, 7, 1, 8, 0x686981);
    car(55, 10, 4, 5, 0x343149);
    car(56, 8, 3, 2, 0x343149);
    car(32, 13, 5, 2, 0x878cba);
    // Long hood, raised rear quarter and wet metal reflections.
    for y in 0..21 {
        let left = (8 - y).max(0);
        let right = 96 + (y / 2).min(4);
        let color = match y {
            0 => 0xb6bad7,
            1 => 0x66719e,
            2..5 => 0x424969,
            5 => 0x8298c7,
            6..9 => 0x292e4b,
            9..14 => 0x171c33,
            14 => 0x343953,
            15..18 => 0x20233c,
            _ => 0x080b19,
        };
        car(left, 16 + y, right - left, 1, color);
    }
    car(12, 16, 16, 1, 0x99cbff);
    car(14, 17, 11, 1, 0x13152a);
    car(11, 18, 14, 1, 0x1d2236);
    car(37, 17, 26, 1, 0x8796ba);
    car(86, 15, 12, 1, 0xc886a4);
    car(87, 14, 12, 1, 0x181428);
    car(0, 22, 12, 9, 0x080a19);
    car(0, 23, 12, 1, 0x5a6c91);
    car(0, 31, 14, 2, 0x9099b0);
    car(0, 33, 12, 1, 0x2c3357);
    car(3, 28, 6, 1, 0x455673);
    car(3, 29, 5, 1, 0xd07535);
    car(35, 23, 1, 9, 0x14172b);
    car(64, 18, 1, 14, 0x10152a);
    car(57, 22, 5, 1, 0xb0adbb);
    car(58, 23, 4, 1, 0x090919);
    car(10, 34, 86, 1, 0x777690);
    car(10, 32, 84, 1, 0xb59567);
    for j in 0..3 {
        car(68 + j * 2, 24 - j, 1, 4, 0x090d1e)
    }
    wheel(22);
    wheel(82);
    car(96, 22, 4, 5, 0xe63354);
    car(96, 23, 4, 1, 0xff9a86);
    car(94, 31, 6, 1, 0xe39fa0);
    for x in [1, 7] {
        car(x, 24, 4, 4, 0x99dcff);
        car(x - 1, 25, 6, 2, 0xc2edff);
        car(x, 25, 4, 2, 0xffffff);
    }
    for k in 0..10 {
        let d = k as f32;
        draw_rectangle(
            280. - d * 6.,
            396. - d,
            40. + d * 6.,
            16. + 2. * d,
            Color::new(0.49, 0.79, 1., 0.035),
        );
        boxel(
            266. + (t * 2. + d).sin() * 8.,
            466. + d * 4.,
            46. - d * 3.,
            2.,
            if k % 3 == 0 { 0x6998c4 } else { 0x213863 },
        )
    }
}
const SITTING: &str = "
          bbbbbbb
        bbtttttttbb
       btttttttttkkb
      btwwwtttkkkhhkb
     btwkkwtttkhhhkkb
     btkgkwttkhhhkkkb
  bbbwwwwttttkhhhkkkb
 kkkwwwwwwtttkhhkkkkb
 kkkwwwwwttttkkkkkkb
  bwwwwtttttttkkkkb
   bkkkkttttttthhb
      bwwwwtttthhkb
       brrrrrrrrrrb
       bgggrrrrrrrkb
       bwggwwtthhhkkb
      bwwwwwttthhhkkkb
      bwwwwwttthhhkkkkb
      bwwwwttttkhhkkkkkb
      bwwwtttttkhhkkkkkkb
       bwwtttttkkkhkkkkkkb
       bwwttktthkkkhkkkhkb
        bwttktttkkkhtttthkb
        bwttktttkkhtttttthb
        bwttktttkkttttttthb
        bwttktttktttttttthb
        bwttktttkttttttthhb
        bwttktttkkttttthhb
       bwwwkwwwkkttttthhkb
      bwwwbwwwbwwwwttthhb
      bbbbbbbbbbbbbbbbbb";
const RUNNING: &str = "
            bbtttb
           btttkktb
 b         btkkkgwwb
  bbb   bbbtkkttwwwk
    bbbbkkkkkrrrbb
   btttkkkkkkggwb
   bthhkkkktttwwb
   bttttttttttwb
    bttbbbbttbb";
fn fur(mask: &str, p: Vec2, z: f32, flip: bool) {
    for (y, row) in mask.trim_matches('\n').lines().enumerate() {
        for (x, v) in row.bytes().enumerate() {
            let color = match v {
                b'b' => 0x6383bf,
                b'k' => 0x101124,
                b'h' => 0x513349,
                b't' => 0xc67b49,
                b'r' => 0xd32745,
                b'w' => 0xf4d9ad,
                b'g' => 0xffda59,
                _ => continue,
            };
            let col = if flip { 19. - x as f32 } else { x as f32 };
            boxel(p.x + col * z, p.y + y as f32 * z, z, z, color)
        }
    }
}
pub fn seated(t: f32) {
    boxel(810., 452., 130., 7., 0x09091a);
    let tip = 417. + (t * 4.).sin() * 11.;
    for i in 0..8 {
        let f = i as f32 / 8.;
        boxel(
            895. + 5. * i as f32,
            438. + (tip - 438.) * f * f,
            9.,
            11.,
            if i > 5 { 0xf3cf9a } else { 0xa45c43 },
        )
    }
    fur(
        SITTING,
        vec2(797., 336. + (t * 1.9).sin().round()),
        4.,
        false,
    )
}
pub fn companion(a: &Arena, s: &Settings) {
    let d = &a.dog;
    let p = world(d.p);
    if d.health == 0 {
        boxel(p.x - 6., p.y, 12., 3., RED);
        boxel(p.x - 2., p.y + 2., 4., 4., GOLD);
        return;
    }
    let base = p - vec2(15., 10.);
    for i in [5., 8., 11., 14.] {
        let stride = (d.stride + i).sin() * 2.;
        boxel(base.x + i * 1.5, base.y + 12. + stride, 3., 6., 0xba734c);
        boxel(base.x + i * 1.5, base.y + 17. + stride, 4., 2., 0xf4d9ad)
    }
    fur(RUNNING, base, 1.5, d.facing_left);
    if s.values[14] == 0 {
        for j in 0..2 {
            boxel(
                p.x - 7. + j as f32 * 8.,
                p.y - 14.,
                7.,
                3.,
                if j < d.health { GOLD } else { 0x512333 },
            )
        }
    }
}
pub fn anger(a: &Arena, s: &Settings) {
    let left = a.dog.rage;
    if left <= 0. {
        return;
    }
    if s.values[14] == 0 {
        boxel(350., 512., 236., 26., INK);
        boxel(350., 535., 236. * left / RAGE_SECONDS, 3., RED);
        label(
            361.,
            531.,
            19.,
            &format!("RAGE    +50%    {:.1}s", left),
            RED,
        )
    }
    let elapsed = RAGE_SECONDS - left;
    if s.values[15] == 0
        && CRY_TIMES
            .iter()
            .any(|&(start, end)| elapsed >= start && elapsed < end)
    {
        boxel(359., 460., 242., 34., INK);
        label(374., 484., 23., "ELIAS   [SCREAMS]", SILVER)
    }
}
