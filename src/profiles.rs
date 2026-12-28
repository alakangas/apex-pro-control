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
#[derive(Debug)]
pub struct Summary {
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
    Ok(Summary {
        stored: StoredSlot::new(slot, &images.0, &images.1),
        title: name(&images.0).unwrap_or_else(|| "Name unavailable".into()),
        detail: format!("Verified twice    /    Formats 15 + {}", images.1[0]),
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
