use john_wick::*;
#[test]
fn limits() {
    let b = Book::open(".".as_ref()).unwrap();
    let mut r = Run::start(&b, 1);
    assert!(!r.select(1));
    r.stage = 6;
    assert!(r.select(2));
    assert!(!r.select(3));
    r.mag[2] = 28;
    r.spare[2] = 4;
    r.reload(&b);
    assert_eq!((r.mag[2], r.spare[2]), (30, 2));
    r.mag[2] = 0;
    r.reload(&b);
    assert_eq!(r.mag[2], 2)
}
