use john_wick::*;
#[test]
fn modes_and_cards() {
    let b = Book::open(".".as_ref()).unwrap();
    assert!(b.cards.iter().all(|v| v.1));
    assert_eq!(b.cards.len(), 6);
    assert!(!Run::start(&b, 4).checkpoint());
    let mut r = Run::start(&b, 3);
    assert!(r.checkpoint());
    r.stage = 1;
    assert!(!r.checkpoint());
    assert!(b.modes[0].1 < b.modes[3].1)
}
#[test]
fn badges_and_rank() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut r = Run::start(&b, 1);
    let mut p = Profile::default();
    r.stats.kills = 1;
    assert_eq!(p.update(&r, false), [0]);
    assert!(p.update(&r, false).is_empty());
    assert_eq!(r.stats.rank(), 0);
    r.stats.deaths = 6;
    assert_eq!(r.stats.rank(), 5)
}
