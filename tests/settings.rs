use john_wick::*;
#[test]
fn bindings() {
    let dir = Store(std::env::temp_dir().join(format!("bc-settings-{}", std::process::id())));
    let mut s = Settings::default();
    assert!(!s.bind(0, "S".into()));
    assert!(s.bind(0, "Z".into()));
    dir.save("settings", &s).unwrap();
    assert_eq!(dir.load("settings"), Some(s))
}

#[test]
fn legacy_settings_enable_auto_aim() {
    let mut s = Settings::default();
    assert!(s.auto_aim);
    s.auto_aim = false;
    let raw = ron::to_string(&s).unwrap();
    assert_eq!(ron::from_str::<Settings>(&raw).unwrap(), s);
    let legacy = raw.replace(",auto_aim:false", "");
    assert!(ron::from_str::<Settings>(&legacy).unwrap().auto_aim);
}
