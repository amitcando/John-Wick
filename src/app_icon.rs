// Only the OS window uses this data. The executable resource uses the same ICO.
const ICO: &[u8] = include_bytes!("../assets/icons/contract.ico");

pub fn pixels<const N: usize>(size: usize) -> [u8; N] {
    assert_eq!(N, size * size * 4);
    let count = u16::from_le_bytes([ICO[4], ICO[5]]) as usize;
    let entry = ICO[6..6 + 16 * count]
        .as_chunks::<16>()
        .0
        .iter()
        .find(|e| e[0] == size as u8 && e[1] == size as u8)
        .expect("missing app icon size");
    let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
    // scripts/icon.rs stores uncompressed, bottom-up BGRA behind a 40-byte header.
    let mut out = [0; N];
    for (src, dst) in ICO[offset + 40..offset + 40 + N]
        .chunks_exact(size * 4)
        .rev()
        .zip(out.chunks_exact_mut(size * 4))
    {
        for (bgra, rgba) in src
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst.as_chunks_mut::<4>().0.iter_mut())
        {
            rgba.copy_from_slice(&[bgra[2], bgra[1], bgra[0], bgra[3]]);
        }
    }
    out
}

#[test]
fn launcher_and_taskbar_use_red_logo() {
    assert_eq!(&ICO[..6], &[0, 0, 1, 0, 6, 0]);
    for data in [
        &pixels::<1024>(16)[..],
        &pixels::<4096>(32)[..],
        &pixels::<16384>(64)[..],
    ] {
        assert!(data[0] > 200 && data[1] < 40 && data[2] < 40);
        assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        assert!(
            data.as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0] < 50 && p[1] < 50 && p[2] < 50)
        );
    }
}
