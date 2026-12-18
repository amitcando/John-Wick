fn main() -> std::io::Result<()> {
    let sizes = [16usize, 32, 48, 64, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut offset = 6 + sizes.len() * 16;
    for n in sizes {
        let length = 40 + n * n * 4 + n.div_ceil(32) * 4 * n;
        ico.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((length as u32).to_le_bytes());
        ico.extend((offset as u32).to_le_bytes());
        offset += length;
    }
    for n in sizes {
        for field in [40, n, 2 * n, 0x200001, 0, 0, 0, 0, 0, 0] {
            ico.extend((field as u32).to_le_bytes());
        }
        let pixels = std::fs::read(format!("target/icon-{n}.rgba"))?;
        assert_eq!(pixels.len(), n*n*4);
        for row in pixels.chunks_exact(n * 4).rev() {
            for px in row.chunks_exact(4) {
                ico.extend([px[2], px[1], px[0], px[3]]);
            }
        }
        for row in pixels.chunks_exact(n * 4).rev() {
            let mut mask = vec![0; n.div_ceil(32) * 4];
            for (x, px) in row.chunks_exact(4).enumerate() {
                if px[3] == 0 {
                    mask[x / 8] |= 128 >> (x % 8);
                }
            }
            ico.extend(mask);
        }
    }
    std::fs::write("assets/icons/contract.ico", ico)
}
