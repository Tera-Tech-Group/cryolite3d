//! Cryolite3D application mark.
//!
//! The pixels are the Norite Cryolite3D icon (bone glyph on #287AA9), stored as straight-alpha
//! RGBA at 256×256. This file does not contain the SolidCraft five-face mark.

/// Width and height of [`MASTER`].
const MASTER_SIZE: usize = 256;
const MASTER: &[u8] = include_bytes!("../../../assets/icons/app/shared/source/cryolite-256.rgba");

/// Render the application mark as row-major, straight-alpha RGBA pixels.
///
/// Returns an error unless `size` is in `1..=2048`; the image is `size` pixels square.
pub fn rgba(size: usize) -> Result<Vec<u8>, String> {
    if !(1..=2048).contains(&size) {
        return Err("icon size must be 1..=2048".into());
    }
    if MASTER.len() != MASTER_SIZE * MASTER_SIZE * 4 {
        return Err("cryolite icon master is the wrong length".into());
    }
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let sx = x * MASTER_SIZE / size;
            let sy = y * MASTER_SIZE / size;
            let i = (sy * MASTER_SIZE + sx) * 4;
            let o = (y * size + x) * 4;
            out[o..o + 4].copy_from_slice(&MASTER[i..i + 4]);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_is_the_cryolite_badge() {
        let px = rgba(64).unwrap();
        assert_eq!(px.len(), 64 * 64 * 4);
        let at = |x: usize, y: usize| {
            let i = (y * 64 + x) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        // Left of the glyph: flat cryolite blue #287AA9. Center: bone glyph #F2EEE6.
        assert_eq!(at(10, 32), [40, 122, 169, 255]);
        assert_eq!(at(32, 32), [242, 238, 230, 255]);
        assert!(rgba(0).is_err());
        assert!(rgba(2049).is_err());
    }
}
