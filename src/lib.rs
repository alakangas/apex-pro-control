//! Portable display model. See docs/sources.md for hardware references.
pub type Colors = [u32; 256];
pub const VID: u16 = 0x1038;
pub const PID: u16 = 0x1610;
pub fn matches_board(vid: u16, pid: u16, page: u16, usage: u16, path: &str) -> bool {
    (vid, pid, page, usage) == (VID, PID, 0xffc0, 1) && path.to_ascii_lowercase().contains("&mi_01")
}
pub fn rgb(colors: &Colors) -> [u8; 643] {
    let mut out = [0; 643];
    out[1] = 0x3a;
    // Exact 4.16.8 Nordic GG frame. ISO and wide keys follow the modifiers.
    out[2] = 105;
    let ids = (4..=39)
        .chain(41..=43)
        .chain(45..=48)
        .chain(51..=99)
        .chain(224..=229)
        .chain([231, 240, 44, 40, 50, 100, 230]);
    for (i, id) in ids.enumerate() {
        let [_, r, g, b] = colors[id as usize].to_be_bytes();
        out[3 + i * 4..7 + i * 4].copy_from_slice(&[id, r, g, b]);
    }
    out
}
pub fn oled(pixels: &[u8; 640]) -> [u8; 643] {
    let mut out = [0; 643];
    out[1] = 0x61;
    out[2..642].copy_from_slice(pixels);
    out
}
pub fn restore() -> [u8; 65] {
    let mut out = [0; 65];
    out[1] = 0x3b;
    out
}

pub struct Key {
    pub id: usize,
    pub label: &'static str,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
/// Nordic ISO. Units are quarter-key pitches horizontally and whole pitches vertically.
pub fn layout() -> Vec<Key> {
    let mut keys = Vec::new();
    let mut row = |y: i32, mut x: i32, labels: &'static str, ids: &[usize], widths: &[i32]| {
        for (i, (label, &id)) in labels.split_whitespace().zip(ids).enumerate() {
            let width = widths.get(i).copied().unwrap_or(4);
            let height = if matches!(id, 87 | 88 | 40) { 2 } else { 1 };
            keys.push(Key {
                id,
                label,
                x,
                y,
                width,
                height,
            });
            x += width;
        }
    };
    row(0, 0, "Esc", &[41], &[]);
    row(0, 8, "F1 F2 F3 F4", &[58, 59, 60, 61], &[]);
    row(0, 26, "F5 F6 F7 F8", &[62, 63, 64, 65], &[]);
    row(0, 44, "F9 F10 F11 F12", &[66, 67, 68, 69], &[]);
    row(0, 62, "Prt Scr Pause", &[70, 71, 72], &[]);
    row(
        1,
        0,
        "§ 1 2 3 4 5 6 7 8 9 0 + ´ Back",
        &[53, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 45, 46, 42],
        &[4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 8],
    );
    row(
        2,
        0,
        "Tab Q W E R T Y U I O P Å ¨ Enter",
        &[43, 20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48, 40],
        &[6, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 6],
    );
    row(
        3,
        0,
        "Caps A S D F G H J K L Ö Ä '",
        &[57, 4, 22, 7, 9, 10, 11, 13, 14, 15, 51, 52, 50],
        &[6],
    );
    row(
        4,
        0,
        "Shift < Z X C V B N M , . - Shift",
        &[225, 100, 29, 27, 6, 25, 5, 17, 16, 54, 55, 56, 229],
        &[5, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 11],
    );
    row(
        5,
        0,
        "Ctrl Win Alt Space AltGr Win SS Ctrl",
        &[224, 227, 226, 44, 230, 231, 240, 228],
        &[5, 5, 5, 25, 5, 5, 5, 5],
    );
    row(1, 62, "Ins Home PgUp", &[73, 74, 75], &[]);
    row(2, 62, "Del End PgDn", &[76, 77, 78], &[]);
    row(4, 66, "↑", &[82], &[]);
    row(5, 62, "← ↓ →", &[80, 81, 79], &[]);
    row(1, 76, "Num / * −", &[83, 84, 85, 86], &[]);
    row(2, 76, "7 8 9 +", &[95, 96, 97, 87], &[]);
    row(3, 76, "4 5 6", &[92, 93, 94], &[]);
    row(4, 76, "1 2 3 ↵", &[89, 90, 91, 88], &[]);
    row(5, 76, "0 ,", &[98, 99], &[8, 4]);
    keys
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_siblings() {
        assert!(matches_board(VID, PID, 0xffc0, 1, "hid&MI_01#"));
        for (pid, page, path) in [
            (0x1644, 0xffc0, "&mi_01"),
            (PID, 0xffc1, "&mi_01"),
            (PID, 0xffc0, "&mi_04"),
        ] {
            assert!(!matches_board(VID, pid, page, 1, path));
        }
    }
    #[test]
    fn nordic() {
        let mut seen = [false; 256];
        let mut map = [[false; 92]; 6];
        for k in layout() {
            assert!(!seen[k.id]);
            seen[k.id] = true;
            for y in k.y..k.y + k.height {
                for x in k.x..k.x + k.width {
                    assert!(!std::mem::replace(&mut map[y as usize][x as usize], true));
                }
            }
        }
        assert_eq!(seen.iter().filter(|x| **x).count(), 105);
        assert!(seen[100] && seen[50] && !seen[49]);
        let frame = rgb(&[0x1ac7ff; 256]);
        assert_eq!(&frame[..7], &[0, 58, 105, 4, 26, 199, 255]);
        for chunk in frame[3..423].as_chunks::<4>().0 {
            assert!(std::mem::take(&mut seen[chunk[0] as usize]));
        }
        assert!(!seen.contains(&true));
        let ids: Vec<_> = frame[3..423]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| c[0])
            .collect();
        assert_eq!(
            &ids[92..],
            &[224, 225, 226, 227, 228, 229, 231, 240, 44, 40, 50, 100, 230]
        );
        assert!(frame[423..].iter().all(|v| *v == 0));
    }
    #[test]
    fn display_boundaries() {
        let mut p = [0; 640];
        p[0] = 128;
        p[639] = 1;
        let r = oled(&p);
        assert_eq!(&r[..3], &[0, 97, 128]);
        assert_eq!(&r[641..], &[1, 0]);
        assert_eq!(&restore()[..3], &[0, 59, 0]);
    }
}
/// Local designs contain display data only. Never accept device commands from files.
pub fn design(colors: &Colors, pixels: &[u8; 640]) -> Vec<u8> {
    let mut data = b"APC1610v1".to_vec();
    for c in colors {
        data.extend_from_slice(&c.to_be_bytes()[1..]);
    }
    data.extend_from_slice(pixels);
    data
}
pub fn load_design(data: &[u8]) -> Option<(Colors, [u8; 640])> {
    let body = data.strip_prefix(b"APC1610v1")?;
    if body.len() != 768 + 640 {
        return None;
    }
    let mut colors = [0; 256];
    for (c, b) in colors.iter_mut().zip(body[..768].as_chunks::<3>().0) {
        *c = u32::from_be_bytes([0, b[0], b[1], b[2]]);
    }
    Some((colors, body[768..].try_into().ok()?))
}
#[test]
fn designs_are_versioned() {
    let c = [0x123456; 256];
    let p = [18; 640];
    let mut bytes = design(&c, &p);
    assert_eq!(load_design(&bytes), Some((c, p)));
    assert!(load_design(&bytes[..100]).is_none());
    bytes[8] = b'2';
    assert!(load_design(&bytes).is_none());
}

pub fn firmware_query(led: bool) -> [u8; 65] {
    let mut frame = [0; 65];
    frame[1] = 0x90;
    frame[2] = u8::from(led);
    frame
}
pub fn parse_version(reply: &[u8]) -> Option<&str> {
    let payload = match reply.len() {
        64 => reply,
        65 if reply[0] == 0 => &reply[1..],
        _ => return None,
    };
    let end = payload.iter().position(|v| *v == 0)?;
    let version = std::str::from_utf8(&payload[..end]).ok()?;
    let mut parts = version.split('.');
    for _ in 0..3 {
        let part = parts.next()?;
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|v| v.is_ascii_digit()) {
            return None;
        }
    }
    parts.next().is_none().then_some(version)
}
#[test]
fn firmware_only_accepts_dotted_replies() {
    assert_eq!(firmware_query(true)[..3], [0, 144, 1]);
    assert_eq!(firmware_query(false)[..3], [0, 144, 0]);
    let mut reply = [0; 65];
    reply[1..7].copy_from_slice(b"4.16.8");
    assert_eq!(parse_version(&reply), Some("4.16.8"));
    assert_eq!(parse_version(&reply[1..]), Some("4.16.8"));
    assert!(parse_version(&reply[..5]).is_none());
    reply[1] = 255;
    assert!(parse_version(&reply).is_none());
}
pub mod actuation;
pub mod preview;
pub mod profiles;
pub mod scene;
pub mod studio;
