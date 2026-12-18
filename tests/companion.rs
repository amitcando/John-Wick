use bevy_app::App;
use john_wick::*;
use macroquad::prelude::*;

fn setup() -> App {
    let b = Book::open(".".as_ref()).unwrap();
    let a = Arena::spawn(&b, Run::start(&b, 1));
    let mut app = App::new();
    app.add_plugins(Combat)
        .insert_resource(b)
        .insert_resource(a);
    app
}

#[test]
fn enemy_hits_trigger_one_pair_and_temporary_rage() {
    let mut app = setup();
    {
        let mut a = app.world_mut().resource_mut::<Arena>();
        let p = a.p;
        let e = &mut a.foes[0];
        e.p = p + Vec2::X * 2.;
        e.burst = 1;
        e.state = Ai::Chase;
    }
    app.update();
    let a = app.world().resource::<Arena>();
    assert_eq!(a.foes[0].state, Ai::Attack);
    assert_eq!(a.foes[0].target, a.dog.p);
    for _ in 0..50 {
        app.update()
    }
    {
        let mut a = app.world_mut().resource_mut::<Arena>();
        assert_eq!(a.dog.health, 1);
        assert!(!a.dog.take_outcry());
        a.foes[0].burst = 1;
    }
    for _ in 0..85 {
        app.update()
    }
    {
        let mut a = app.world_mut().resource_mut::<Arena>();
        assert_eq!(a.dog.health, 0);
        assert!(a.dog.rage > 5.);
        assert!(a.dog.take_outcry());
        a.dog.hit();
        assert!(!a.dog.take_outcry());
        a.foes[0].hp = 500;
    }
    app.insert_resource(Input {
        fire: true,
        aim: Vec2::X,
        focus: true,
        ..Default::default()
    });
    app.update();
    assert_eq!(app.world().resource::<Arena>().foes[0].hp, 500 - 111);
    app.world_mut().resource_mut::<Arena>().foes.clear();
    app.insert_resource(Input::default());
    for _ in 0..361 {
        app.update()
    }
    assert_eq!(app.world().resource::<Arena>().dog.rage, 0.);
}
#[test]
fn dog_follows_clear_trail_and_resets_in_every_sector() {
    let b = Book::open(".".as_ref()).unwrap();
    for chapter in 0..CHAPTERS {
        for stage in 0..15 {
            let mut r = Run::chapter_start(&b, 1, chapter);
            r.stage = stage;
            let mut a = Arena::spawn(&b, r);
            assert_eq!(a.dog.health, 2);
            for dir in [Vec2::Y, -Vec2::Y, Vec2::X, -Vec2::Y, Vec2::X, Vec2::Y] {
                for _ in 0..60 {
                    let old = a.p;
                    slide(&a.g, &mut a.p, dir * 0.1);
                    a.dog.follow(old, a.p);
                    assert_eq!(a.g[cell(a.dog.p)], b'.');
                    assert!(a.dog.p.distance(a.p) < 1.1);
                }
            }
        }
    }
}
#[test]
fn cover_blocks_companion_damage() {
    let mut app = setup();
    let mut a = app.world_mut().resource_mut::<Arena>();
    a.g[9 * W + 2] = b'#';
    a.foes[0].p = center(9 * W + 3);
    a.foes[0].target = a.dog.p;
    a.foes[0].state = Ai::Attack;
    app.update();
    assert_eq!(app.world().resource::<Arena>().dog.health, 2);
}
