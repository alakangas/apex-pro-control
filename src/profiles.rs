//! Read-only profile transport for the documented 4.16.8 layout.
//! No save, erase or active-slot command is represented here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Settings,
    Secondary,
}
impl Family {
    fn code(self) -> u8 {
        match self {
            Self::Settings => 2,
            Self::Secondary => 3,
        }
    }
    pub fn len_bytes(self) -> usize {
        match self {
            Self::Settings => 0x3400,
            Self::Secondary => 0x3000,
        }
    }
}
pub trait Reader {
    fn begin(&mut self, request: &[u8; 65]) -> Result<(), String>;
    fn window(&mut self, select: &[u8; 643], dest: &mut [u8]) -> Result<(), String>;
}
fn transfer(
    reader: &mut impl Reader,
    slot: u8,
    family: Family,
    offset: usize,
    dest: &mut [u8],
) -> Result<(), String> {
    if !(1..=5).contains(&slot)
        || !matches!(dest.len(), 2 | 1024)
        || !offset.is_multiple_of(1024)
        || offset > family.len_bytes() - dest.len()
        || (dest.len() == 2 && offset != 0)
    {
        return Err("Invalid read bounds".into());
    }
    let mut req = [0; 65];
    req[1] = 0x85;
    req[3] = slot;
    req[4] = family.code();
    req[5..9].copy_from_slice(&(offset as u32).to_le_bytes());
    req[9..11].copy_from_slice(&(dest.len() as u16).to_le_bytes());
    reader.begin(&req)?;
    for (index, part) in dest.chunks_mut(512).enumerate() {
        let mut select = [0; 643];
        select[1] = 0x83;
        select[3..5].copy_from_slice(&((512 * index) as u16).to_le_bytes());
        select[5..7].copy_from_slice(&(part.len() as u16).to_le_bytes());
        reader.window(&select, part)?;
    }
    Ok(())
}
pub fn read_image(
    reader: &mut impl Reader,
    slot: u8,
    family: Family,
    expected: &[[u8; 2]],
) -> Result<Vec<u8>, String> {
    let mut header = [0; 2];
    transfer(reader, slot, family, 0, &mut header)?;
    if !expected.contains(&header) {
        return Err("Unsupported onboard format. Read cancelled.".into());
    }
    let mut data = vec![0; family.len_bytes()];
    for (i, chunk) in data.chunks_mut(1024).enumerate() {
        transfer(reader, slot, family, i * 1024, chunk)?
    }
    if data[..2] != header {
        return Err("Header changed during read.".into());
    }
    Ok(data)
}

/// Identity of two complete, repeatable reads. This is not a live/active-slot indicator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StoredSlot {
    pub number: u8,
    pub digest: [u8; 32],
}
impl StoredSlot {
    fn new(number: u8, main: &[u8], secondary: &[u8]) -> Self {
        use sha2::{Digest, Sha256};
        let digest = Sha256::new()
            .chain_update(b"APC1610-4.16.8")
            .chain_update([number])
            .chain_update(main)
            .chain_update(secondary)
            .finalize()
            .into();
        Self { number, digest }
    }
}
pub const SCAN_ORDER: [u8; 68] = [
    0x35, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2d, 0x2e, 0x89, 0x2b, 0x14,
    0x1a, 0x08, 0x15, 0x17, 0x1c, 0x18, 0x0c, 0x12, 0x13, 0x2f, 0x30, 0x31, 0x39, 4, 0x16, 7, 9,
    10, 11, 13, 14, 15, 0x33, 0x34, 0x32, 0x28, 0xe1, 0x64, 0x1d, 0x1b, 6, 0x19, 5, 0x11, 0x10,
    0x36, 0x37, 0x38, 0x87, 0xe5, 0xe0, 0xe3, 0xe2, 0x8b, 0x2c, 0x8a, 0x88, 0xe6, 0xe7, 0xf0, 0xe4,
    0x2a,
];
const GLOBAL: [u8; 20] = [
    1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 37, 40,
];
fn checksum(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for word in data.as_chunks::<4>().0 {
        crc ^= u32::from_le_bytes(*word);
        for _ in 0..32 {
            crc = (crc << 1) ^ if crc >> 31 == 1 { 0x04c11db7 } else { 0 };
        }
    }
    crc
}
#[derive(Debug)]
pub struct Primary {
    pub selector: u8,
    pub index: u8,
    pub values: [(u8, u8); 68],
}
impl Primary {
    fn read(b: &[u8]) -> Result<Self, String> {
        if b.len() < 0x3110
            || b[..2] != [15, 0]
            || checksum(&b[..0x310c]).to_le_bytes() != b[0x310c..0x3110]
        {
            return Err("Settings checksum mismatch. Keep GG closed and retry.".into());
        }
        Ok(Self {
            selector: b[0x9d3],
            index: b[0x9d4],
            values: std::array::from_fn(|i| (b[0x947 + i], b[0x98d + i])),
        })
    }
    pub fn matches(&self, map: &crate::preview::Map) -> bool {
        self.selector == 1
            && map.records().all(|(id, t)| {
                id == 227
                    || SCAN_ORDER
                        .iter()
                        .position(|v| *v == id)
                        .is_some_and(|i| self.values[i] == (t.high, t.low))
            })
    }
    fn label(&self) -> String {
        match (self.selector, self.index) {
            (0, 1..=20) => format!(
                "Global    {:.1} mm",
                GLOBAL[self.index as usize - 1] as f32 / 10.
            ),
            (1, _) => "Per-key".into(),
            _ => format!("Mode {} / index {}", self.selector, self.index),
        }
    }
}
#[derive(Debug)]
pub struct Summary {
    pub primary: Primary,
    pub stored: StoredSlot,
    pub title: String,
    pub detail: String,
}
fn name(data: &[u8]) -> Option<String> {
    let field = data.get(2..)?.iter().take(24);
    let mut text = String::new();
    for &value in field {
        if value == 0 {
            return (!text.trim().is_empty()).then_some(text);
        }
        if !(32..=126).contains(&value) {
            return None;
        }
        text.push(char::from(value));
    }
    None
}
pub fn inspect(reader: &mut impl Reader, slot: u8) -> Result<Summary, String> {
    let mut pass = || -> Result<_, String> {
        let main = read_image(reader, slot, Family::Settings, &[[15, 0]])?;
        let other = read_image(reader, slot, Family::Secondary, &[[2, 0], [3, 0], [5, 0]])?;
        Ok((main, other))
    };
    let images = pass()?;
    if images != pass()? {
        return Err(format!(
            "Slot {slot} reads disagree. Results discarded. Keep GG closed and try again."
        ));
    }
    let primary = Primary::read(&images.0)?;
    Ok(Summary {
        stored: StoredSlot::new(slot, &images.0, &images.1),
        title: name(&images.0).unwrap_or_else(|| "Name unavailable".into()),
        detail: primary.label(),
        primary,
    })
}
#[test]
fn bounded_names() {
    assert_eq!(name(b"xxConfig 5\0trailing").as_deref(), Some("Config 5"));
    for invalid in [
        b"xxvery long slot name with no end in field\0".as_slice(),
        b"xx\xff\0",
        b"xxA\nB\0",
        b"x",
        b"xxno end",
    ] {
        assert!(name(invalid).is_none())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        offset: usize,
        reads: usize,
        windows: usize,
        fail: bool,
    }
    impl Reader for Fake {
        fn begin(&mut self, req: &[u8; 65]) -> Result<(), String> {
            assert_eq!(req[..4], [0, 0x85, 0, 5]);
            assert!(matches!(req[4], 2 | 3));
            assert!(req[11..].iter().all(|v| *v == 0));
            self.offset = u32::from_le_bytes(req[5..9].try_into().unwrap()) as usize;
            assert_eq!(self.offset, self.reads.saturating_sub(1) * 1024);
            assert_eq!(&req[9..11], if self.reads == 0 { &[2, 0] } else { &[0, 4] });
            self.reads += 1;
            Ok(())
        }
        fn window(&mut self, sel: &[u8; 643], dest: &mut [u8]) -> Result<(), String> {
            if self.fail {
                return Err("Disconnected".into());
            }
            assert_eq!(sel[..3], [0, 0x83, 0]);
            assert!(sel[7..].iter().all(|v| *v == 0));
            assert_eq!(&sel[5..7], &(dest.len() as u16).to_le_bytes());
            let rel = u16::from_le_bytes([sel[3], sel[4]]) as usize;
            assert_eq!(
                rel,
                if self.windows > 0 && self.windows.is_multiple_of(2) {
                    512
                } else {
                    0
                }
            );
            dest.fill(((self.offset + rel) / 512) as u8 + 1);
            self.windows += 1;
            Ok(())
        }
    }
    #[test]
    fn complete_reads() {
        for (family, n) in [(Family::Settings, 13), (Family::Secondary, 12)] {
            let mut fake = Fake::default();
            let data = read_image(&mut fake, 5, family, &[[1, 1]]).unwrap();
            assert_eq!(fake.reads, 1 + n);
            assert_eq!(fake.windows, 1 + n * 2);
            assert_eq!(data.len(), 1024 * n);
            for (i, b) in data.iter().enumerate() {
                assert_eq!(*b, (i / 512 + 1) as u8)
            }
        }
    }
    #[test]
    fn early_exit() {
        let mut fake = Fake::default();
        for slot in [0, 6, 255] {
            assert!(read_image(&mut fake, slot, Family::Settings, &[[1, 1]]).is_err());
        }
        assert_eq!(fake.reads, 0);
        assert!(read_image(&mut fake, 5, Family::Settings, &[[9, 9]]).is_err());
        assert_eq!(fake.reads, 1);
        let mut disconnected = Fake {
            fail: true,
            ..Default::default()
        };
        assert!(read_image(&mut disconnected, 5, Family::Secondary, &[[1, 1]]).is_err());
        assert_eq!(disconnected.reads, 1);
    }
}

#[cfg(test)]
mod stability {
    use super::*;
    #[derive(Default)]
    struct Snapshot {
        family: u8,
        index: usize,
        reads: u8,
        stale: bool,
    }
    impl Reader for Snapshot {
        fn begin(&mut self, r: &[u8; 65]) -> Result<(), String> {
            self.family = r[4];
            self.index = u32::from_le_bytes(r[5..9].try_into().unwrap()) as usize;
            if self.family == 2 && r[9] == 2 {
                self.reads += 1;
            }
            Ok(())
        }
        fn window(&mut self, select: &[u8; 643], out: &mut [u8]) -> Result<(), String> {
            if self.index == 0 && select[4] == 0 {
                out[0] = if self.family == 2 { 15 } else { 3 };
                if out.len() > 2 {
                    out[2..6].copy_from_slice(b"Test");
                }
            }
            if self.family == 2 && self.index == 0x3000 && select[4] == 0 {
                let mut image = vec![0; 0x310c];
                image[0] = 15;
                image[2..6].copy_from_slice(b"Test");
                out[0x10c..0x110].copy_from_slice(&checksum(&image).to_le_bytes());
            }
            if self.stale
                && self.family == 3
                && self.reads == 2
                && self.index == 11264
                && select[4] == 2
            {
                out[511] = 1;
            }
            Ok(())
        }
    }
    #[test]
    fn link_covers_slot_and_both_images() {
        let id = StoredSlot::new(1, &[1, 2], &[3, 4]);
        assert_ne!(id, StoredSlot::new(2, &[1, 2], &[3, 4]));
        assert_ne!(id, StoredSlot::new(1, &[1, 0], &[3, 4]));
        assert_ne!(id, StoredSlot::new(1, &[1, 2], &[3, 0]));
    }
    #[test]
    fn reject_a_single_stale_byte() {
        assert_eq!(inspect(&mut Snapshot::default(), 1).unwrap().title, "Test");
        assert!(
            inspect(
                &mut Snapshot {
                    stale: true,
                    ..Default::default()
                },
                1
            )
            .is_err()
        );
    }
}

#[test]
fn stored_primary_integrity() {
    let mut b = vec![0; 0x3400];
    b[0] = 15;
    b[0x9d4] = 13;
    b[0x964] = 82;
    b[0x9aa] = 76;
    let crc = checksum(&b[..0x310c]);
    b[0x310c..0x3110].copy_from_slice(&crc.to_le_bytes());
    let a = Primary::read(&b).unwrap();
    assert_eq!(a.label(), "Global    2.4 mm");
    assert_eq!(SCAN_ORDER[29], 4);
    assert_eq!(SCAN_ORDER[57], 227);
    assert_eq!(a.values[29], (82, 76));
    let mut ids = SCAN_ORDER;
    ids.sort();
    assert!(ids.into_iter().eq(crate::preview::usages()));
    b[0x964] ^= 1;
    assert!(Primary::read(&b).is_err());
}
