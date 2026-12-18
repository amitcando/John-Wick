use john_wick::*;
#[test]
fn migration_and_recovery() {
    let b = Book::open(".".as_ref()).unwrap();
    let dir = Store(std::env::temp_dir().join(format!("bc-save-{}", std::process::id())));
    let r = Run::start(&b, 1);
    dir.save("auto", &r).unwrap();
    let p = dir.0.join("saves/auto.ron");
    std::fs::write(&p, ron::to_string(&r).unwrap()).unwrap();
    assert_eq!(dir.load::<Run>("auto"), Some(r.clone()));
    let mut next = r.clone();
    next.stage = 4;
    dir.save("auto", &next).unwrap();
    std::fs::write(&p, "torn").unwrap();
    assert_eq!(dir.load("auto"), Some(r.clone()));
    next.hp = -1.;
    assert!(dir.save("auto", &next).is_err());
    assert_eq!(dir.load("auto"), Some(r))
}
#[test]
fn import_without_overwriting() {
    let root = std::env::temp_dir().join(format!(
        "jw-import-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let old = Store(root.join("BlackContract"));
    let new = Store(root.join("JohnWick"));
    let b = Book::open(".".as_ref()).unwrap();
    let mut r = Run::start(&b, 1);
    r.stage = 8;
    old.save("two", &r).unwrap();
    let path = old.0.join("saves/two.ron");
    let raw = std::fs::read_to_string(&path)
        .unwrap()
        .replace("chapter:0,", "");
    assert!(!raw.contains("chapter:"));
    std::fs::write(&path, raw).unwrap();
    new.import_previous();
    assert_eq!(new.load::<Run>("two"), Some(r.clone()));
    r.chapter = 5;
    new.save("two", &r).unwrap();
    new.import_previous();
    assert_eq!(new.load::<Run>("two"), Some(r));
    assert_eq!(old.load::<Run>("two").unwrap().chapter, 0);
}
