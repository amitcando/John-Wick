use bevy_app::App;
use john_wick::*;
use macroquad::prelude::*;
#[test]
fn walkthrough() {
    walk(1)
}
#[test]
fn story() {
    walk(0)
}
#[test]
fn hard() {
    walk(2)
}
#[test]
fn extreme() {
    walk(3)
}
#[test]
fn one_life() {
    walk(4)
}
fn walk(mode: usize) {
    let b = Book::open(".".as_ref()).unwrap();
    let mut app = App::new();
    app.add_plugins(Combat).insert_resource(b.clone());
    for chapter in 0..CHAPTERS {
        let mut r = Run::chapter_start(&b, mode, chapter);
        println!("chapter {chapter}");
        for s in 0..15 {
            r.stage = s;
            if s > 0 && s % 3 == 0 {
                r.hp = (r.hp + 50.).min(100.);
                for i in 0..5 {
                    r.spare[i] += b.guns[i].1
                }
            }
            if s >= 3 {
                r.gun = 1;
            }
            if s >= 6 {
                r.gun = 2;
            }
            if s >= 12 || chapter > 0 {
                r.gun = 4;
            }
            let a = Arena::spawn(&b, r);
            assert!(!a.foes.is_empty(), "empty chapter {chapter}, sector {s}");
            assert!(a.run.unlocked() > 0);
            if chapter == 0 && s < 2 {
                assert_eq!(a.foes.len(), s + 1);
                assert!(!a.clear());
            }
            assert!(field(&a.g, GOAL)[cell(a.p)] < u16::MAX);
            app.insert_resource(a);
            for _ in 0..12000 {
                let a = app.world().resource::<Arena>();
                if a.done || a.run.hp <= 0. {
                    break;
                }
                let mut input = Input {
                    enter_door: true,
                    focus: true,
                    ..Default::default()
                };
                let enemies = || a.foes.iter().filter(|e| e.hp > 0);
                let near = |e: &&Enemy| (e.p.distance(a.p) * 100.) as u32;
                if let Some(e) = enemies().filter(|e| sight(&a.g, a.p, e.p)).min_by_key(near) {
                    input.aim = e.p - a.p;
                    if mode == 3 {
                        input.roll = enemies().any(|x| {
                            x.state == Ai::Attack && x.timer < 0.06 && x.target.distance(a.p) < 1.8
                        });
                        input.grenade = e.kind == 5 && input.aim.length() < 7.5 && a.run.bombs > 0;
                    }
                    input.fire = true;
                    input.melee = input.aim.length() < 1.45;
                    let i = a.run.gun;
                    input.next = a.run.mag[i] + a.run.spare[i] == 0;
                } else {
                    let dest = enemies().min_by_key(near).map_or(GOAL, |e| cell(e.p));
                    let f = field(&a.g, dest);
                    let i = cell(a.p);
                    let j = [i - 1, i + 1, i - W, i + W]
                        .into_iter()
                        .min_by_key(|j| f[*j])
                        .unwrap();
                    let mut goal = center(j);
                    if (a.p - center(i)).perp_dot(goal - center(i)).abs() > 0.08 {
                        goal = center(i)
                    }
                    input.dir = (goal - a.p).normalize_or_zero();
                }
                app.insert_resource(input);
                app.update();
            }
            let a = app.world().resource::<Arena>();
            println!(
                "stage {s} {:?} {:?}",
                a.run,
                a.foes
                    .iter()
                    .filter(|e| e.hp > 0)
                    .map(|e| (e.p, e.hp))
                    .collect::<Vec<_>>()
            );
            assert!(
                a.done,
                "stage {s} hp {} pos {:?} remaining {}",
                a.run.hp,
                a.p,
                a.foes.iter().filter(|e| e.hp > 0).count()
            );
            r = a.run.clone();
            if s % 3 != 2 {
                r.hp = (r.hp + 18.).min(100.);
            }
        }
        assert!(r.stats.boss);
        println!(
            "{} kills, {} simulated seconds",
            r.stats.kills, r.stats.time
        );
    }
}
