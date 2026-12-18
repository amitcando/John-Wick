#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use bevy_app::App;
use gilrs::Button;
use john_wick::*;
use macroquad::prelude::*;
use std::{fs, path::PathBuf};
mod app_icon;
mod art;
mod audio;
mod controls;
mod help;
mod pointer;
mod ui;
use art::*;
use art::{GOLD, RED};
use ui::*;
fn benchmark() -> bool {
    std::env::args().any(|a| a == "--benchmark")
}
fn conf() -> Conf {
    Conf {
        window_title: env!("CARGO_PKG_DESCRIPTION").into(),
        window_width: if benchmark() { 1920 } else { 1280 },
        window_height: if benchmark() { 1080 } else { 720 },
        high_dpi: true,
        icon: Some(macroquad::miniquad::conf::Icon {
            small: app_icon::pixels(16),
            medium: app_icon::pixels(32),
            big: app_icon::pixels(64),
        }),
        ..Default::default()
    }
}
fn data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(env!("CARGO_PKG_AUTHORS"))
        .join(env!("CARGO_BIN_NAME"))
}
fn main() {
    // Hosted Windows runners may have no interactive desktop or audio device.
    if std::env::args().any(|arg| arg == "--smoke-headless") {
        let result = smoke_package();
        let log = std::env::temp_dir().join(format!("JW-{}/logs", std::process::id()));
        fs::create_dir_all(&log).expect("create package test log directory");
        let message = match &result {
            Ok(()) => "Headless smoke passed: 90 sectors, 120 ticks, movement, shooting and exits",
            Err(error) => error,
        };
        fs::write(log.join("latest.log"), message).expect("write package test log");
        if result.is_err() {
            std::process::exit(2);
        }
        return;
    }
    macroquad::Window::from_config(conf(), desktop());
}

fn smoke_package() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let book = Book::open(exe.parent().ok_or("Missing executable directory")?)?;
    check_simulation(&book)
}

fn check_simulation(book: &Book) -> Result<(), String> {
    let mut app = App::new();
    app.insert_resource(book.clone()).add_plugins(Combat);
    let settings = Settings::default();
    let mut pad = controls::Pad::default();
    pad.desktop.keys.insert(KeyCode::W);
    pad.desktop.firing = true;
    let mut ticks = 0;
    for chapter in 0..CHAPTERS {
        for stage in 0..15 {
            let mut run = Run::chapter_start(book, 1, chapter);
            run.stage = stage;
            let mut arena = Arena::spawn(book, run);
            if arena.foes.is_empty() || field(&arena.g, GOAL)[cell(arena.p)] == u16::MAX {
                return Err(format!("Unplayable chapter {chapter}, sector {stage}"));
            }
            if stage == 0 && chapter == 0 {
                arena.p = center(8 * W + 9);
                let start = arena.p;
                let input = pad.actions(&settings, Vec2::ZERO, world(start), &mut false);
                app.insert_resource(arena).insert_resource(input);
                app.update();
                ticks += 1;
                let first = app.world().resource::<Arena>();
                if first.p.y >= start.y || first.run.stats.hits != 1 {
                    return Err("Movement or auto-aim failed".into());
                }
                app.insert_resource(Input::default());
                for _ in 1..30 {
                    app.update();
                    ticks += 1;
                }
                arena = app.world_mut().remove_resource::<Arena>().unwrap();
            }
            arena.foes.clear();
            arena.p = center(GOAL);
            let mut exit = controls::Pad::default();
            exit.desktop.taps.insert(KeyCode::Enter);
            let input = exit.actions(&settings, Vec2::ZERO, world(arena.p), &mut false);
            app.insert_resource(arena).insert_resource(input);
            app.update();
            ticks += 1;
            if !app.world().resource::<Arena>().done {
                return Err(format!("Blocked exit in chapter {chapter}, sector {stage}"));
            }
        }
    }
    assert_eq!(ticks, 120);
    Ok(())
}

#[test]
fn packaged_simulation_without_desktop() {
    check_simulation(&Book::open(".".as_ref()).unwrap()).unwrap();
}

async fn desktop() {
    let bench = benchmark();
    let smoke = bench || std::env::args().any(|a| a == "--smoke");
    let capture = std::env::args().any(|a| a == "--capture");
    let root = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_default();
    let store = Store(if smoke || capture {
        std::env::temp_dir().join(format!("JW-{}", std::process::id()))
    } else {
        data()
    });
    if !smoke && !capture {
        store.import_previous();
    }
    let log = store.0.join("logs");
    let _ = fs::create_dir_all(&log);
    let _ = fs::rename(log.join("latest.log"), log.join("previous.log"));
    if let Ok(file) = fs::File::create(log.join("latest.log")) {
        let _ = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
            .try_init();
    }
    tracing::info!("Boot {}", env!("CARGO_PKG_VERSION"));
    let base = if root.join("content").is_dir()
        || !root
            .parent()
            .is_some_and(|p| p.ends_with("target") && p.join("../Cargo.toml").exists())
    {
        root.clone()
    } else {
        root.join("../..")
    };
    let mut pad = gilrs::Gilrs::new().ok();
    clear_background(BLACK);
    next_frame().await;
    let b = match Book::open(&base) {
        Ok(x) => x,
        Err(e) => {
            tracing::error!("{}", e);
            if smoke || capture {
                std::process::exit(2)
            }
            loop {
                clear_background(BLACK);
                label(35., 90., 25., &e, RED);
                label(
                    35.,
                    130.,
                    22.,
                    "Restore the content folder beside JohnWick.exe. Esc to close.",
                    SILVER,
                );
                if is_key_pressed(KeyCode::Escape) {
                    return;
                }
                next_frame().await
            }
        }
    };
    let audio = audio::Mixer::new().await;
    let mut game = Game::new(store, b);
    let mut time = 0.;
    let mut pointer = pointer::Pointer::default();
    let mut frame = 0;
    if smoke || capture {
        game.screen = Screen::MainMenu
    } else {
        display(&game.settings)
    }
    let started = std::time::Instant::now();
    let mut sample = started;
    let mut times = Vec::new();
    loop {
        let dt = get_frame_time().min(0.08);
        time += dt;
        frame += 1;
        let scale = (screen_width() / 960.)
            .min(screen_height() / 540.)
            .max(0.01);
        let size = vec2(screen_width(), screen_height()) / scale;
        let offset = (size - vec2(960., 540.)) * 0.5;
        clear_background(BLACK);
        set_camera(&screen_camera(Rect::new(
            -offset.x, -offset.y, size.x, size.y,
        )));
        let on = game.screen == Screen::Playing;
        let (mut cursor, moved) = pointer.sample(
            on && !smoke && !capture,
            scale,
            offset,
            game.settings.values[5],
        );
        let mut ctrl = controls::Pad::read(&mut pad, game.settings.values[6]);
        if smoke && !bench {
            ctrl = smoke_input(frame, &game);
            if (70..100).contains(&frame) {
                let chapter = ((frame - 70) / 5) as usize;
                let step = (frame - 70) % 5;
                let expected = [
                    Screen::Playing,
                    Screen::Cinematic,
                    Screen::ChapterCompleted,
                    Screen::Cinematic,
                    Screen::Playing,
                ][step as usize];
                if step <= 2 || chapter + 1 < CHAPTERS {
                    if game.screen != expected
                        || game.arena().run.chapter != chapter + usize::from(step >= 3)
                    {
                        tracing::error!("Chapter transition failed at frame {}", frame);
                        std::process::exit(4)
                    }
                    if step == 0 {
                        game.simulate_extraction()
                    } else if step <= 3 && !(step == 2 && chapter + 1 == CHAPTERS) {
                        ctrl.taps.push(Button::South)
                    }
                }
            }
            if frame == 100
                && (!game.profile.cleared.iter().all(|x| *x)
                    || game.screen != Screen::ChapterCompleted)
            {
                std::process::exit(5)
            }
            game.test_click = match frame {
                60 => Some(vec2(910., 48.)),
                61 => Some(vec2(400., 85.)),
                62 => Some(vec2(800., 85.)),
                _ => None,
            };
        }
        if on && moved {
            ctrl.aim = Vec2::ZERO;
        }
        let v = game.settings.values;
        let t = if v[10] == 0 { time } else { 0. };
        if is_key_pressed(KeyCode::F11) {
            game.settings.values[7] ^= 1;
            set_fullscreen(game.settings.values[7] == 1)
        }
        if ((capture || bench) && frame == 12) || (smoke && !bench && frame == 65) {
            let mut r = Run::start(&game.book, 1);
            r.stage = 6;
            game.profile.badges[14] = true;
            game.begin(r, false)
        }
        let test_lock = smoke && !bench && frame == 64;
        if test_lock {
            game.begin(Run::start(&game.book, 1), false);
            game.step_past_cover();
            cursor = Vec2::ZERO;
            ctrl.desktop.firing = true;
            ctrl.desktop.keys.insert(KeyCode::W);
        }
        if smoke && !bench && frame == 67 {
            game.approach_door();
            ctrl.desktop.taps.insert(KeyCode::Enter);
        }
        if smoke && !bench && frame == 69 {
            assert!(game.screen == Screen::Playing && game.arena().run.stage == 7);
            tracing::info!("Enter advanced one sector through the exit door");
        }
        if capture {
            match frame {
                81 => game.step_past_cover(),
                83 => game.approach_door(),
                40 => game.screen = Screen::SettingsMenu,
                45 => game.screen = Screen::Help,
                55 => game.screen = Screen::About,
                65 => game.screen = Screen::ChapterSelection,
                75 => game.begin(Run::start(&game.book, 1), false),
                90 => {
                    let mut r = Run::start(&game.book, 1);
                    r.stage = 1;
                    game.begin(r, false)
                }
                100 => game.simulate_companion_loss(),
                _ => {}
            }
        }
        // Exercise the real control mapping and fixed-step loop on every packaged build.
        let strafe = smoke && !bench && frame >= 101;
        if strafe {
            if frame == 101 {
                // Exercise the manual aiming fallback during the cursor sweep.
                game.settings.auto_aim = false;
                game.begin(Run::start(&game.book, 1), false);
            }
            ctrl.desktop.keys.insert(KeyCode::D);
            ctrl.desktop.firing = true;
            cursor = vec2(360., 120. + (frame - 101) as f32 * 15.);
        }
        game.frame(
            &ctrl,
            cursor,
            moved && !smoke,
            if test_lock || strafe || (smoke && !bench && frame == 67) {
                DT
            } else {
                dt
            },
            t,
        );
        if test_lock {
            assert_eq!(game.arena().run.stats.hits, 1);
            tracing::info!("Auto-aim hit a visible enemy while moving with the cursor aimed away");
        }
        if strafe {
            let a = game.arena();
            let expected = (cursor - world(a.p)).normalize();
            if a.p.x <= 1.5
                || a.aim.dot(expected) < 0.9999
                || a.run.stats.shots == 0
                || frame == 120 && a.run.stats.shots < 2
            {
                tracing::error!(
                    "Simultaneous movement, aiming or firing failed at frame {}",
                    frame
                );
                std::process::exit(6)
            }
            if frame == 120 {
                tracing::info!(
                    "Strafe and crosshair sweep passed with {} shots",
                    a.run.stats.shots
                );
            }
        }
        if game.screen == Screen::Exiting {
            break;
        }
        if std::mem::take(&mut game.outcry) {
            audio.play(Cue::Outcry, &game.settings.values)
        }
        if let Some(cue) = game.sound.take() {
            audio.play(cue, &game.settings.values)
        }
        draw_rectangle(
            0.,
            0.,
            960.,
            540.,
            Color::new(0., 0., 0., (10 - v[4]) as f32 * 0.06),
        );
        if game.notice.1 > 0. {
            game.notice.1 -= dt;
            boxel(490., 35., 470., 32., INK);
            label(503., 57., 19., &game.notice.0, GOLD)
        }
        if capture && matches!(frame, 43 | 50 | 60 | 70 | 80 | 82 | 87 | 95 | 110) {
            get_screen_data().export_png(match frame {
                43 => "settings.png",
                50 => "help.png",
                60 => "about.png",
                80 => "opening.png",
                82 => "auto-aim.png",
                87 => "door.png",
                95 => "safe.png",
                110 => "rage.png",
                _ => "chapters.png",
            })
        }
        if capture && [8, 36].contains(&frame) {
            get_screen_data().export_png(if frame == 8 { "menu.png" } else { "game.png" })
        }
        if is_key_pressed(KeyCode::F12) {
            let _ = fs::create_dir_all(game.store.0.join("screenshots"));
            if let Some(path) = game
                .store
                .0
                .join(format!(
                    "screenshots/{}.png",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                ))
                .to_str()
            {
                get_screen_data().export_png(path)
            }
        }
        next_frame().await;
        if bench {
            let now = std::time::Instant::now();
            if frame > 60 {
                times.push(now.duration_since(sample).as_secs_f64() * 1000.);
            }
            sample = now;
            if frame == 660 {
                times.sort_by(f64::total_cmp);
                tracing::info!(
                    "{}x{} physical, 600 frames mean FPS {:.2}, p99 {:.2} ms",
                    screen_width() * screen_dpi_scale(),
                    screen_height() * screen_dpi_scale(),
                    600000. / times.iter().sum::<f64>(),
                    times[593]
                );
                break;
            }
        } else if (smoke || capture) && frame >= 120 {
            tracing::info!("120 frames {:?}", started.elapsed());
            break;
        }
    }
    game.save("profile", &game.profile);
}

fn screen_camera(rect: Rect) -> Camera2D {
    let mut cam = Camera2D::from_display_rect(rect);
    cam.zoom.y = cam.zoom.y.abs();
    cam
}

// Navigate via the same gamepad actions as a player. Test data lives in TEMP.
fn smoke_input(frame: i32, game: &Game) -> controls::Pad {
    use Button::*;
    use Screen::*;
    let mut pad = controls::Pad::default();
    let expected = match frame {
        2 => Some(DifficultySelection),
        3 => Some(Cinematic),
        4 => Some(Playing),
        5 => Some(Paused),
        8 => Some(Save),
        9 => Some(Paused),
        15 => Some(MainMenu),
        17 => Some(Slots),
        18 => Some(Playing),
        25 => Some(MainMenu),
        28 => Some(ChapterSelection),
        30 => Some(Confirm),
        58 => Some(Help),
        59 => Some(About),
        60 | 63 => Some(MainMenu),
        61 => Some(Help),
        62 => Some(About),
        35 => Some(Achievements),
        41 => Some(SettingsMenu),
        48 => Some(Credits),
        56 => Some(Confirm),
        57 => Some(MainMenu),
        67 => Some(Playing),
        _ => None,
    };
    if expected.is_some_and(|s| s != game.screen) {
        tracing::error!("Unexpected menu at frame {}", frame);
        std::process::exit(3)
    }
    let button = match frame {
        1..=3 | 7..=8 | 14 | 16..=17 | 24 | 27 | 29 | 34 | 40 | 47 | 55 => South,
        4 | 18 => Start,
        5..=6 | 9..=13 | 15 | 19..=23 | 25..=26 | 28 | 31..=33 | 36..=39 | 42..=46 | 49..=54 => {
            DPadDown
        }
        30 | 35 | 41 | 48 | 56 | 59 => East,
        57 => North,
        58 => DPadRight,
        _ => return pad,
    };
    pad.taps.push(button);
    pad
}
