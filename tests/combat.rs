use bevy_app::App;
use john_wick::*;
use macroquad::prelude::*;
#[test]
fn collision() {
    let b = Book::open(".".as_ref()).unwrap();
    let a = Arena::spawn(&b, Run::start(&b, 0));
    let mut p = a.p;
    slide(&a.g, &mut p, vec2(-0.3, 0.));
    assert_eq!(p, a.p);
    slide(&a.g, &mut p, vec2(0., 0.1));
    assert!(p.y > a.p.y);
    assert!(!sight(&a.g, p, center(W * 8)))
}
#[test]
fn exchange() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut r = Run::start(&b, 1);
    r.stage = 2;
    let mut a = Arena::spawn(&b, r);
    a.foes.truncate(1);
    a.foes[0].p = a.p + Vec2::X * 2.;
    a.foes[0].kind = 0;
    a.foes[0].hp = 100;
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(b)
        .insert_resource(a);
    app.update();
    assert_eq!(
        app.world().resource::<Arena>().foes[0].state,
        Ai::Suspicious
    );
    app.insert_resource(Input {
        fire: true,
        focus: true,
        aim: Vec2::X,
        ..Default::default()
    });
    app.update();
    assert_eq!(app.world().resource::<Arena>().foes[0].hp, 26);
    app.insert_resource(Input {
        roll: true,
        ..Default::default()
    });
    app.update();
    assert_eq!(app.world().resource::<Arena>().stamina, 70.);
    app.insert_resource(Input::default());
    for _ in 0..300 {
        app.update()
    }
    assert!(app.world().resource::<Arena>().run.hp < 100.);
}
#[test]
fn silent_idle_then_opening_shot() {
    let book = Book::open(".".as_ref()).unwrap();
    let arena = Arena::spawn(&book, Run::start(&book, 1));
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(book)
        .insert_resource(arena);
    for _ in 0..180 {
        app.update();
        assert!(app.world().resource::<Arena>().sound.is_none())
    }
    app.insert_resource(Input {
        aim: Vec2::X,
        fire: true,
        ..Default::default()
    });
    app.update();
    let a = app.world().resource::<Arena>();
    assert_eq!(a.sound, Some(Cue::Shot(0)));
    assert_eq!(a.run.mag[0], 11);
}
#[test]
fn gun_safe_resupplies_once() {
    let book = Book::open(".".as_ref()).unwrap();
    let mut r = Run::start(&book, 1);
    r.stage = 1;
    r.mag[0] = 0;
    r.spare[0] = 0;
    let mut a = Arena::spawn(&book, r);
    a.p = center(GOAL);
    a.foes.clear();
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(book)
        .insert_resource(a);
    app.insert_resource(Input {
        enter_door: true,
        ..Default::default()
    });
    app.update();
    app.update();
    let a = app.world().resource::<Arena>();
    assert!(a.done);
    assert_eq!(a.run.mag[0], 12);
    assert_eq!(a.run.spare[0], 0);
}
#[test]
fn moving_fire_tracks_target_after_each_step() {
    let b = Book::open(".".as_ref()).unwrap();
    for (run, crouch, focus) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut app = App::new();
        app.add_plugins(Combat)
            .insert_resource(b.clone())
            .insert_resource(Arena::spawn(&b, Run::start(&b, 1)));
        for i in 0..24 {
            let target = vec2(6., 3. + 0.4 * i as f32);
            let before = app.world().resource::<Arena>().p;
            app.insert_resource(Input {
                target: Some(target),
                dir: Vec2::X,
                fire: true,
                run,
                crouch,
                focus,
                ..Default::default()
            });
            app.update();
            let a = app.world().resource::<Arena>();
            assert!(a.p.x > before.x);
            assert!(a.aim.dot((target - a.p).normalize()) > 0.99999);
        }
        let a = app.world().resource::<Arena>();
        assert_eq!(a.run.stats.shots, 2);
        assert_eq!(a.run.mag[0], 10);
    }
}
#[test]
fn tap_near_cooldown_fires_once_while_strafing() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut a = Arena::spawn(&b, Run::start(&b, 1));
    a.cooldown = 0.08;
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(b)
        .insert_resource(a);
    for tick in 0..20 {
        app.insert_resource(Input {
            dir: Vec2::X,
            fire_pressed: tick == 0,
            aim: -Vec2::Y,
            ..Default::default()
        });
        app.update();
        if tick == 0 {
            assert_eq!(app.world().resource::<Arena>().run.stats.shots, 0)
        }
    }
    let a = app.world().resource::<Arena>();
    assert_eq!(a.run.stats.shots, 1);
    assert!(a.p.x > 2.);
}

#[test]
fn door_requires_proximity_clearance_and_enter() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut a = Arena::spawn(&b, Run::start(&b, 1));
    let mut app = App::new();
    a.p = center(GOAL);
    assert!(!a.clear());
    app.add_plugins(Combat)
        .insert_resource(b)
        .insert_resource(a);
    let mut step = |enter_door, interact, near, clear| {
        {
            let mut a = app.world_mut().resource_mut::<Arena>();
            if clear {
                a.foes.clear();
            }
            a.p = if near { center(GOAL) } else { center(GOAL - 3) };
        }
        app.insert_resource(Input {
            enter_door,
            interact,
            ..Default::default()
        });
        app.update();
        app.world().resource::<Arena>().done
    };
    assert!(!step(true, false, true, false));
    assert!(!step(true, false, false, true));
    assert!(!step(false, true, true, true));
    assert!(step(true, false, true, true));
}

#[test]
fn nearest_clear_enemy_while_strafing() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut a = Arena::spawn(&b, Run::start(&b, 1));
    for y in 2..13 {
        for x in 2..14 {
            a.g[y * W + x] = b'.';
        }
    }
    a.p = vec2(5.5, 5.5);
    let mut near = a.foes[0].clone();
    near.p = vec2(8.5, 5.5);
    let mut far = near.clone();
    far.p = vec2(5.5, 11.5);
    a.foes = vec![far.clone(), near.clone()];
    let mut input = Input {
        auto_aim: true,
        dir: Vec2::X,
        aim: -Vec2::Y,
        fire: true,
        ..Default::default()
    };
    assert_eq!(a.auto_target(input), Some(near.p));
    input.focus = true;
    assert_eq!(a.auto_target(input), None);
    input.focus = false;
    a.foes[1].hp = 0;
    assert_eq!(a.auto_target(input), Some(far.p));
    a.foes[1].hp = near.hp;
    for tile in *b"#cv" {
        a.g[5 * W + 7] = tile;
        assert_eq!(a.auto_target(input), Some(far.p));
    }
    a.g[8 * W + 5] = b'#';
    assert_eq!(a.auto_target(input), None);
    a.g[8 * W + 5] = b'.';
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(b)
        .insert_resource(a)
        .insert_resource(input);
    app.update();
    let a = app.world().resource::<Arena>();
    assert!(a.p.x > 5.5);
    assert!(a.aim.dot((far.p - a.p).normalize()) > 0.99999);
    assert!(a.foes[0].hp < far.hp);
    assert_eq!(a.foes[1].hp, near.hp);
}
