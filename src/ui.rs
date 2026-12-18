use super::*;
use Screen::*;
#[derive(PartialEq, Clone, Copy)]
pub enum Screen {
    PublisherIntro,
    Help,
    About,
    MainMenu,
    ChapterSelection,
    DifficultySelection,
    Cinematic,
    Playing,
    Paused,
    Inventory,
    SettingsMenu,
    PlayerDeath,
    ChapterCompleted,
    Credits,
    Exiting,
    Confirm,
    Records,
    Achievements,
    Slots,
    Save,
    Bindings,
    Keep,
}
pub struct Game {
    pub screen: Screen,
    pub book: Book,
    pub store: Store,
    pub settings: Settings,
    pub profile: Profile,
    pub notice: (String, f32),
    pub sound: Option<Cue>,
    pub outcry: bool,
    pub test_click: Option<Vec2>,
    app: App,
    index: usize,
    age: f32,
    acc: f32,
    pending: Input,
    checkpoint: Run,
    slots: [Option<Run>; 4],
    draft: Settings,
    back: Screen,
    bind: Option<usize>,
    toggle: bool,
    quit: bool,
    ending: bool,
    selected: usize,
}
pub fn display(s: &Settings) {
    let (w, h) = [(1280., 720.), (1366., 768.), (1920., 1080.)][s.values[8] as usize];
    set_fullscreen(false);
    request_new_screen_size(w, h);
    if s.values[7] > 0 {
        set_fullscreen(true)
    }
}
const FILES: [&str; 4] = ["auto", "one", "two", "three"];
impl Game {
    pub fn new(store: Store, book: Book) -> Self {
        let mut app = App::new();
        let checkpoint = Run::start(&book, 1);
        app.insert_resource(book.clone())
            .insert_resource(Arena::spawn(&book, checkpoint.clone()))
            .add_plugins(Combat);
        let settings = store.load("settings").unwrap_or_default();
        Self {
            screen: PublisherIntro,
            slots: FILES.map(|k| {
                store.load::<Run>(k).filter(|r| {
                    r.mode != 4 && r.mag.iter().enumerate().all(|(i, v)| *v <= book.guns[i].1)
                })
            }),
            profile: store.load("profile").unwrap_or_default(),
            settings,
            store,
            book,
            app,
            checkpoint,
            index: 0,
            age: 0.,
            acc: 0.,
            pending: Input::default(),
            notice: (String::new(), 0.),
            sound: None,
            outcry: false,
            test_click: None,
            draft: Settings::default(),
            back: MainMenu,
            bind: None,
            toggle: false,
            quit: false,
            ending: false,
            selected: 0,
        }
    }
    pub fn save<T: Record>(&self, k: &str, x: &T) -> bool {
        if self.store.save(k, x).is_err() {
            tracing::error!(slot = k, "Write failed");
            false
        } else {
            true
        }
    }
    pub fn step_past_cover(&mut self) {
        let mut a = self.app.world_mut().resource_mut::<Arena>();
        a.p = center(8 * W + 9);
        a.dog.p = a.p - Vec2::X;
    }
    pub fn approach_door(&mut self) {
        let mut a = self.app.world_mut().resource_mut::<Arena>();
        a.foes.clear();
        a.p = center(GOAL) - vec2(1., 0.);
    }
    pub fn simulate_companion_loss(&mut self) {
        let mut a = self.app.world_mut().resource_mut::<Arena>();
        a.dog.hit();
        a.dog.hurt = 0.;
        a.dog.hit();
    }
    pub fn simulate_extraction(&mut self) {
        let mut r = self.arena().run.clone();
        r.stage = 14;
        self.begin(r, false);
        self.app.world_mut().resource_mut::<Arena>().done = true;
    }
    pub fn arena(&self) -> &Arena {
        self.app.world().resource::<Arena>()
    }
    fn go(&mut self, next: Screen) {
        if self.screen == Playing {
            self.pending = Input::default();
            self.app.world_mut().resource_mut::<Arena>().shot_buffer = 0.;
        }
        self.screen = next;
        self.index = 0;
        self.age = 0.;
        self.sound = Some(if next == ChapterCompleted {
            Cue::Victory
        } else {
            Cue::Menu
        })
    }
    fn note(&mut self, s: &str) {
        self.notice = (s.into(), 3.)
    }
    pub fn begin(&mut self, r: Run, film: bool) {
        self.selected = r.chapter;
        self.ending = false;
        self.acc = 0.;
        self.pending = Input::default();
        self.toggle = false;
        if r.checkpoint() {
            self.checkpoint = r.clone();
            if self.save("auto", &r) {
                self.slots[0] = Some(r.clone())
            } else {
                self.note("Checkpoint write failed. Check disk space.")
            }
        } else if r.mode == 4 {
            self.checkpoint = Run::chapter_start(&self.book, 4, r.chapter)
        }
        self.app.insert_resource(Arena::spawn(&self.book, r));
        self.go(if film { Cinematic } else { Playing });
        if self.arena().run.stage == 11 {
            self.sound = Some(Cue::Boss)
        }
    }
    fn play(&mut self, pad: &controls::Pad, mouse: Vec2, dt: f32, t: f32) {
        if is_key_pressed(KeyCode::Escape) || pad.tap(Button::Start) {
            self.go(Paused);
            return;
        }
        if is_key_pressed(KeyCode::Tab) || pad.tap(Button::Select) {
            self.go(Inventory);
            return;
        }
        let pos = world(self.arena().p);
        let mut a = pad.actions(&self.settings, mouse, pos, &mut self.toggle);
        self.acc += dt;
        a.roll |= self.pending.roll;
        a.interact |= self.pending.interact;
        a.enter_door |= self.pending.enter_door;
        a.grenade |= self.pending.grenade;
        a.next |= self.pending.next;
        a.slot = a.slot.or(self.pending.slot);
        a.reload |= self.pending.reload;
        a.fire |= self.pending.fire;
        a.fire_pressed |= self.pending.fire_pressed;
        self.pending = if self.acc < DT { a } else { Input::default() };
        while self.acc >= DT {
            self.acc -= DT;
            self.profile.time += DT;
            self.app.insert_resource(a);
            self.app.update();
            self.outcry |= self
                .app
                .world_mut()
                .resource_mut::<Arena>()
                .dog
                .take_outcry();
            if let Some(i) = self.app.world_mut().resource_mut::<Arena>().sound.take()
                && (i != Cue::Step || self.sound.is_none())
            {
                self.sound = Some(i)
            }
            a.fire_pressed = false;
            a.roll = false;
            a.interact = false;
            a.enter_door = false;
            a.grenade = false;
            a.next = false;
            if self.arena().done || self.arena().run.hp <= 0. {
                break;
            }
        }
        let ar = self.arena();
        let mut r = ar.run.clone();
        let done = ar.done;
        if self.settings.values[19] == 0 && self.settings.values[10] == 0 && ar.hurt > 0.3 {
            set_camera(&screen_camera(Rect::new(
                (t * 110.).sin() * 3.,
                0.,
                960.,
                540.,
            )))
        }
        arena(ar, &self.book, &self.settings, t, a);
        reticle(
            if let Some(target) = ar.auto_target(a) {
                world(target)
            } else if a.target.is_none() {
                world(ar.p) + ar.aim * 80.
            } else {
                mouse
            },
            if a.focus { 5. } else { 9. },
        );
        if r.hp <= 0. {
            self.profile.deaths += 1;
            self.checkpoint.stats.deaths += 1;
            self.go(PlayerDeath);
            if !self.save("profile", &self.profile) {
                self.note("Profile write failed")
            }
            return;
        }
        let finish = done && r.stage == 14;
        let new = self.profile.update(&r, finish);
        if !new.is_empty() {
            self.note(&format!("Unlocked  /  {}", BADGES[new[0]]))
        }
        if (done || !new.is_empty()) && !self.save("profile", &self.profile) {
            self.note("Profile write failed")
        }
        if finish {
            self.ending = true;
            self.go(Cinematic)
        } else if done {
            r.stage += 1;
            let film = r.stage.is_multiple_of(3);
            r.hp = (r.hp + if film { 50. } else { 18. }).min(100.);
            if film {
                r.bombs += 1;
                for i in 0..5 {
                    r.spare[i] += self.book.guns[i].1
                }
            }
            self.begin(r, film)
        }
    }
    pub fn frame(&mut self, pad: &controls::Pad, mouse: Vec2, moved: bool, dt: f32, t: f32) {
        self.age += dt;
        if self.screen == Playing {
            self.play(pad, mouse, dt, t);
            return;
        }
        let injected = self.test_click.take();
        let mouse = injected.unwrap_or(mouse);
        let click = injected.is_some() || is_mouse_button_pressed(MouseButton::Left);
        let ok = is_key_pressed(KeyCode::Enter) || pad.tap(Button::South);
        let esc = is_key_pressed(KeyCode::Escape) || pad.tap(Button::East);
        let skip = ok || esc || click || is_key_pressed(KeyCode::Space);
        if self.screen == PublisherIntro {
            label(375., 275., 29., "amitcando presents", SILVER);
            draw_rectangle(
                0.,
                0.,
                960.,
                540.,
                Color::new(0., 0., 0., (1. - self.age).max(0.)),
            );
            if skip || self.age > 2.7 {
                self.go(MainMenu)
            }
            return;
        }
        city(t, self.settings.values[12] == 0);
        if self.screen != MainMenu {
            draw_rectangle(0., 0., 960., 540., Color::new(0.02, 0.02, 0.04, 0.64))
        }
        let guide = is_key_pressed(KeyCode::F1) || pad.tap(Button::North);
        if matches!(self.screen, MainMenu | Paused) && (help::button(mouse, click) || guide) {
            self.back = self.screen;
            self.go(Help);
            return;
        }
        if matches!(self.screen, Help | About) {
            if let Some(screen) = help::panel(self.screen, self.back, mouse, click, &self.settings)
            {
                self.go(screen)
            } else if esc || guide {
                self.go(self.back)
            } else if ok
                || pad.tap(Button::DPadLeft)
                || pad.tap(Button::DPadRight)
                || is_key_pressed(KeyCode::Left)
                || is_key_pressed(KeyCode::Right)
            {
                self.go(if self.screen == Help { About } else { Help })
            }
            return;
        }
        if self.screen == Cinematic {
            boxel(0., 0., 960., 70., INK);
            boxel(0., 374., 960., 166., INK);
            let m = self.arena().run.mission();
            let chapter = &self.book.cards[self.selected].0;
            let ending = &self.book.endings[self.selected];
            label(50., 44., 25., chapter, GOLD);
            let story = &self.book.missions[m];
            label(
                50.,
                139.,
                45.,
                if self.ending { &ending.1 } else { &story.0 },
                GOLD,
            );
            label(
                50.,
                177.,
                24.,
                if self.ending {
                    "End of chapter"
                } else {
                    &story.1
                },
                SILVER,
            );
            let text = if self.ending { &ending.2 } else { &story.2 };
            if self.settings.values[15] == 0 {
                let mut lines = vec![];
                let mut current = String::new();
                for word in text.split_whitespace() {
                    if current.len() + word.len() > 58 {
                        lines.push(std::mem::take(&mut current))
                    }
                    if !current.is_empty() {
                        current.push(' ')
                    }
                    current.push_str(word)
                }
                lines.push(current);
                for (j, row) in lines.iter().enumerate() {
                    label(
                        50.,
                        418. + j as f32 * 34.,
                        if self.settings.values[16] > 0 {
                            27.
                        } else {
                            23.
                        },
                        row,
                        SILVER,
                    )
                }
            }
            label(50., 510., 18., "ENTER   /   Continue", GOLD);
            if skip {
                self.go(if self.ending {
                    ChapterCompleted
                } else {
                    Playing
                })
            }
            return;
        }
        if let Some(i) = self.bind {
            label(55., 210., 30., "Press a key   /   Esc cancels", GOLD);
            if let Some(k) = get_last_key_pressed() {
                if !esc && !self.draft.bind(i, format!("{k:?}")) {
                    self.note("Reserved or already bound")
                }
                self.bind = None
            }
            return;
        }
        if esc || self.screen == Keep && self.age > 10. {
            let next = match self.screen {
                MainMenu => {
                    self.quit = true;
                    Confirm
                }
                Paused | Inventory => Playing,
                Save => Paused,
                Slots => self.back,
                SettingsMenu => self.back,
                Bindings => SettingsMenu,
                Keep => {
                    display(&self.settings);
                    SettingsMenu
                }
                Records => ChapterCompleted,
                _ => MainMenu,
            };
            self.go(next);
            return;
        }
        let r = self.arena().run.clone();
        let mut rows = vec![];
        let mut y = 156.;
        let mut gap = 39.;
        let mut add = |v: &[&str]| rows.extend(v.iter().map(|x| x.to_string()));
        let title = match self.screen {
            MainMenu => {
                label(54., 83., 67., "JOHN", SILVER);
                label(51., 144., 79., "WICK", GOLD);

                y = 216.;
                gap = 38.;
                add(&[
                    "NEW GAME",
                    "CONTINUE",
                    "CHAPTERS",
                    "ACHIEVEMENTS",
                    "SETTINGS",
                    "CREDITS",
                    "EXIT",
                ]);
                ""
            }
            Confirm => {
                add(&["Cancel", "Confirm"]);
                if self.quit {
                    "Leave the game?"
                } else {
                    "Replace auto checkpoint?"
                }
            }
            ChapterSelection => {
                gap = 52.;
                for (i, (name, open)) in self.book.cards.iter().enumerate() {
                    rows.push(format!(
                        "0{}    {}    {}",
                        i + 1,
                        name,
                        if self.profile.cleared[i] {
                            "REPLAY"
                        } else if *open {
                            "PLAY"
                        } else {
                            "LOCKED"
                        }
                    ))
                }
                label(
                    55.,
                    481.,
                    20.,
                    &format!(
                        "Chapters completed   {} / 6    +    Best chapter {}",
                        self.profile.cleared.iter().filter(|v| **v).count(),
                        self.profile
                            .best
                            .map_or("-".into(), |(sec, k)| format!("{}s  {}", sec, RANK[k]))
                    ),
                    GOLD,
                );
                "Chapters"
            }
            DifficultySelection => {
                rows = self.book.modes.iter().map(|m| m.0.clone()).collect();
                label(
                    55.,
                    420.,
                    19.,
                    "Extreme saves at mission starts. One Life restarts the chapter.",
                    SILVER,
                );
                "Difficulty"
            }
            Paused => {
                add(&[
                    "Resume",
                    "Equipment",
                    "Save sector start",
                    "Load",
                    "Settings",
                    "Main menu",
                ]);
                "Paused"
            }
            Inventory => {
                for i in 0..r.unlocked() {
                    rows.push(format!(
                        "{}     {} / {}",
                        self.book.guns[i].0, r.mag[i], r.spare[i]
                    ))
                }
                rows.push(format!("Return   /   {} grenades", r.bombs));
                "Equipment"
            }
            PlayerDeath => {
                add(&["Retry", "Main menu"]);
                if r.mode == 4 { "Contract lost" } else { "Down" }
            }
            ChapterCompleted => {
                if self.selected + 1 < CHAPTERS {
                    add(&[
                        "Next chapter",
                        "Replay chapter",
                        "View statistics",
                        "Main menu",
                    ]);
                    label(
                        55.,
                        376.,
                        24.,
                        &format!("Next   /   {}", self.book.cards[self.selected + 1].0),
                        GOLD,
                    )
                } else {
                    add(&["Replay chapter", "View statistics", "Main menu"]);
                    label(
                        55.,
                        376.,
                        24.,
                        "The families are home. Thank you for playing.",
                        GOLD,
                    )
                }
                label(55., 114., 23., &self.book.cards[self.selected].0, SILVER);
                if self.selected + 1 == CHAPTERS {
                    "FINAL CHAPTER COMPLETED"
                } else {
                    "CHAPTER COMPLETED"
                }
            }
            Credits => {
                add(&["Return"]);
                label(
                    55.,
                    270.,
                    22.,
                    "Design, story, art & score   /   amitcando",
                    SILVER,
                );
                label(55., 305., 20., "Rust   +   Bevy ECS   +   Macroquad", GOLD);
                "Credits"
            }
            Records => {
                let s = &self.profile.last;
                add(&["Return"]);
                for (i, row) in [
                    format!(
                        "Rank {}   /   {:.0}s    /    {} kills",
                        RANK[s.rank()],
                        s.time,
                        s.kills
                    ),
                    format!(
                        "{} shots   /   {}% accuracy   /   {} damage",
                        s.shots,
                        s.accuracy(),
                        s.damage
                    ),
                    format!(
                        "{} deaths    /    {} silent    /    {} melee",
                        s.deaths, s.silent, s.melee
                    ),
                    format!(
                        "Total {:.0}s   /   {} deaths   /   Best difficulty {}",
                        self.profile.time,
                        self.profile.deaths,
                        self.book.modes[self.profile.highest.saturating_sub(1)].0
                    ),
                ]
                .iter()
                .enumerate()
                {
                    label(55., 240. + i as f32 * 37., 22., row, SILVER)
                }
                "Debrief"
            }
            Achievements => {
                add(&["Return"]);
                for (i, k) in BADGES.iter().enumerate() {
                    label(
                        55. + (i / 8) as f32 * 315.,
                        205. + (i % 8) as f32 * 35.,
                        22.,
                        &format!("{}  {}", if self.profile.badges[i] { "+" } else { "-" }, k),
                        if self.profile.badges[i] {
                            GOLD
                        } else {
                            0x9999a9
                        },
                    )
                }
                "Achievements"
            }
            Save | Slots => {
                for (i, k) in FILES
                    .iter()
                    .enumerate()
                    .skip(usize::from(self.screen == Save))
                {
                    rows.push(format!(
                        "{}   /   {}",
                        k,
                        self.slots[i].as_ref().map_or("Empty".into(), |x| format!(
                            "{}   Ch{}   {}.{}   {:.0}s",
                            self.book.modes[x.mode].0,
                            x.chapter + 1,
                            x.stage / 3 + 1,
                            x.stage % 3 + 1,
                            x.stats.time
                        ))
                    ))
                }
                if self.screen == Save {
                    "Save sector start"
                } else {
                    "Load checkpoint"
                }
            }
            SettingsMenu => {
                gap = 28.;
                y = 113.;
                for (i, k) in OPTIONS.iter().enumerate() {
                    let n = self.draft.values[i];
                    rows.push(format!(
                        "{}  {}",
                        k,
                        match i {
                            0..=6 => n.to_string(),
                            8 => ["1280x720", "1366x768", "1920x1080"][n as usize].into(),
                            _ => if n > 0 { "ON" } else { "OFF" }.into(),
                        }
                    ))
                }
                rows.push(format!(
                    "Auto-aim  {}",
                    if self.draft.auto_aim { "ON" } else { "OFF" }
                ));
                rows.extend(["Bindings", "Restore defaults", "Apply", "Cancel"].map(String::from));
                "Settings"
            }
            Bindings => {
                gap = 28.;
                y = 113.;
                for (i, k) in ACTIONS.iter().enumerate() {
                    rows.push(format!("{}    {}", k, self.draft.keys[i]))
                }
                rows.push("Return".into());
                "Keyboard"
            }
            Keep => {
                add(&["Keep", "Revert"]);
                label(
                    54.,
                    300.,
                    19.,
                    &format!("Reverting in {:.0}s", 10. - self.age),
                    GOLD,
                );
                "Keep display?"
            }
            _ => return,
        };
        if self.screen != MainMenu {
            label(53., 71., 44., title, GOLD)
        }
        label(
            30.,
            521.,
            16.,
            concat!("v", env!("CARGO_PKG_VERSION")),
            SILVER,
        );
        label(
            620.,
            521.,
            17.,
            concat!("Developed and published by ", env!("CARGO_PKG_AUTHORS")),
            SILVER,
        );
        let n = rows.len();
        let per_column = if n > 24 { 13 } else { 12 };
        let cols = n > per_column;
        let mut hit = false;
        if is_key_pressed(KeyCode::Up) || pad.tap(Button::DPadUp) {
            self.index = (self.index + n - 1) % n
        }
        if is_key_pressed(KeyCode::Down) || pad.tap(Button::DPadDown) {
            self.index = (self.index + 1) % n
        }
        for (i, row) in rows.iter().enumerate() {
            let x = 55. + if cols && i >= per_column { 438. } else { 0. };
            let yy = y + (i % per_column) as f32 * gap;
            if mouse.x > x - 15.
                && mouse.x < x + if cols { 410. } else { 615. }
                && mouse.y > yy - gap * 0.66
                && mouse.y < yy + gap * 0.3
                && (moved || click)
            {
                self.index = i;
                hit = click
            }
            let disabled = match self.screen {
                MainMenu => i == 1 && self.slots.iter().all(Option::is_none),
                ChapterSelection => !self.book.cards[i].1,
                Slots => self.slots[i].is_none(),
                Paused => i == 2 && r.mode >= 3,
                _ => false,
            };
            let active = i == self.index;
            if active {
                menu_arrow(x - 20., yy - 7.)
            }
            label(
                x,
                yy,
                if cols { 21. } else { 24. },
                row,
                if disabled {
                    0x777788
                } else if active {
                    GOLD
                } else {
                    SILVER
                },
            );
        }
        let i = self.index;
        let left = is_key_pressed(KeyCode::Left) || pad.tap(Button::DPadLeft);
        let right = is_key_pressed(KeyCode::Right) || pad.tap(Button::DPadRight);
        if !(ok || hit || self.screen == SettingsMenu && (left || right)) {
            return;
        }
        match self.screen {
            MainMenu => match i {
                0 => {
                    self.selected = 0;
                    self.quit = false;
                    self.go(if self.slots[0].is_some() {
                        Confirm
                    } else {
                        DifficultySelection
                    })
                }
                1 if self.slots.iter().any(Option::is_some) => {
                    self.back = MainMenu;
                    self.go(Slots)
                }
                2 => self.go(ChapterSelection),
                3 => self.go(Achievements),
                4 => self.options(),
                5 => self.go(Credits),
                6 => {
                    self.quit = true;
                    self.go(Confirm)
                }
                _ => {}
            },
            Confirm => self.go(if i == 0 {
                MainMenu
            } else if self.quit {
                Exiting
            } else {
                DifficultySelection
            }),
            ChapterSelection => {
                if self.book.cards[i].1 {
                    self.selected = i;
                    self.quit = false;
                    self.go(if self.slots[0].is_some() {
                        Confirm
                    } else {
                        DifficultySelection
                    })
                }
            }
            DifficultySelection => {
                self.begin(Run::chapter_start(&self.book, i, self.selected), true)
            }
            Paused => match i {
                0 => self.go(Playing),
                1 => self.go(Inventory),
                2 if r.mode < 3 => self.go(Save),
                3 => {
                    self.back = Paused;
                    self.go(Slots)
                }
                4 => self.options(),
                5 => self.go(MainMenu),
                _ => {}
            },
            Inventory => {
                let mut a = self.app.world_mut().resource_mut::<Arena>();
                if a.run.select(i) {
                    a.reload = 0.;
                    a.cooldown = 0.25
                }
                self.go(Playing)
            }
            Slots => {
                if let Some(r) = self.slots[i].clone() {
                    self.begin(r, false)
                }
            }
            Save => {
                if self.save(FILES[i + 1], &self.checkpoint) {
                    self.slots[i + 1] = Some(self.checkpoint.clone());
                    self.note("Saved")
                } else {
                    self.note("Could not write save")
                }
                self.go(Paused)
            }
            PlayerDeath => {
                if i == 0 {
                    self.begin(self.checkpoint.clone(), r.mode == 4)
                } else {
                    self.go(MainMenu)
                }
            }
            ChapterCompleted => {
                let next = self.selected + 1 < CHAPTERS;
                if next && i == 0 {
                    self.begin(
                        Run::chapter_start(&self.book, r.mode, self.selected + 1),
                        true,
                    )
                } else {
                    self.go([DifficultySelection, Records, MainMenu][i - usize::from(next)])
                }
            }
            Records => self.go(ChapterCompleted),
            SettingsMenu => match i {
                0..20 => {
                    let count = match i {
                        0..=5 => 11,
                        6 => 9,
                        8 => 3,
                        _ => 2,
                    };
                    let v = &mut self.draft.values[i];
                    *v = (*v + if left { count - 1 } else { 1 }) % count
                }
                20 => self.draft.auto_aim = !self.draft.auto_aim,
                21 => self.go(Bindings),
                22 => self.draft = Settings::default(),
                23 => {
                    if self.settings.values[7..9] != self.draft.values[7..9] {
                        display(&self.draft);
                        self.go(Keep)
                    } else {
                        self.apply()
                    }
                }
                _ => self.go(self.back),
            },
            Keep => {
                if i == 0 {
                    self.apply()
                } else {
                    display(&self.settings);
                    self.go(SettingsMenu)
                }
            }
            Bindings => {
                if i == 16 {
                    self.go(SettingsMenu)
                } else {
                    self.bind = Some(i)
                }
            }
            _ => self.go(MainMenu),
        }
    }
    fn options(&mut self) {
        self.back = self.screen;
        self.draft = self.settings.clone();
        self.go(SettingsMenu)
    }
    fn apply(&mut self) {
        self.settings = self.draft.clone();
        if !self.save("settings", &self.settings) {
            self.note("Unable to write settings")
        }
        self.go(self.back)
    }
}
