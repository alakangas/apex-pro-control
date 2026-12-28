//! The original board receives all 68 logical primary thresholds in one frame.
//! The caller must supply a complete map. There is deliberately no default map.
use crate::actuation::{Draft, Threshold};

pub fn usages() -> impl Iterator<Item = u8> {
    (4..=40)
        .chain(42..=57)
        .chain([100])
        .chain(135..=139)
        .chain(224..=231)
        .chain([240])
}

#[derive(Clone, PartialEq, Eq)]
pub struct Map([Threshold; 68]);

impl Map {
    pub fn from_ordered(records: &[(u8, Threshold)]) -> Result<Self, &'static str> {
        if records.len() != 68 || !records.iter().map(|r| r.0).eq(usages()) {
            return Err("Missing, duplicate or out-of-order primary threshold.");
        }
        Ok(Self(std::array::from_fn(|i| records[i].1)))
    }
    pub fn records(&self) -> impl Iterator<Item = (u8, Threshold)> + '_ {
        usages().zip(self.0.iter().copied())
    }
    pub fn edited(&self, draft: &Draft) -> Result<Self, &'static str> {
        let mut changed = self.clone();
        for (i, (usage, old)) in self.records().enumerate() {
            if let Some(value) = draft.tenths(usage as usize) {
                if old.tenths().is_none() {
                    return Err("Selected key has an unknown threshold.");
                }
                changed.0[i] = Threshold::from_tenths(value).ok_or("Unsupported distance.")?;
            }
        }
        Ok(changed)
    }
    pub fn frame(&self) -> [u8; 643] {
        let mut out = [0; 643];
        out[1] = 0x31;
        out[2] = 71;
        for (i, (id, t)) in self.records().enumerate() {
            out[3 + i * 3..6 + i * 3].copy_from_slice(&[id, t.high, t.low]);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::actuation::Editor;
    fn records() -> Vec<(u8, Threshold)> {
        usages()
            .map(|id| (id, Threshold { high: 50, low: 46 }))
            .collect()
    }
    #[test]
    fn exact_windows_layout() {
        let map = Map::from_ordered(&records()).unwrap();
        let f = map.frame();
        assert_eq!(f[..6], [0, 49, 71, 4, 50, 46]);
        assert_eq!(f[204..207], [240, 50, 46]);
        assert!(f[207..].iter().all(|v| *v == 0));
        assert_eq!(map.records().count(), 68);
    }
    #[test]
    fn single_key_never_changes_left_windows() {
        let mut r = records();
        for (id, t) in &mut r {
            if *id == 227 {
                *t = Threshold { high: 64, low: 59 };
            }
            if *id == 135 {
                *t = Threshold {
                    high: 255,
                    low: 254,
                };
            }
        }
        let base = Map::from_ordered(&r).unwrap();
        let mut e = Editor::new();
        e.select(4, false);
        e.assign(21);
        let before = base.frame();
        let after = base.edited(&e.draft).unwrap().frame();
        assert_eq!(after[..6], [0, 49, 71, 4, 64, 59]);
        assert_eq!(after[6..], before[6..]);
        assert_eq!(base.frame(), before);
    }
    #[test]
    fn isolation_for_every_key() {
        let base = Map::from_ordered(&records()).unwrap();
        for id in usages().filter(|v| crate::actuation::adjustable(*v as usize)) {
            let mut e = Editor::new();
            e.select(id as usize, false);
            e.assign(24);
            for (key, t) in base.edited(&e.draft).unwrap().records() {
                assert_eq!(t.tenths(), Some(if key == id { 24 } else { 18 }));
            }
        }
    }
    #[test]
    fn reject_bad_maps_and_unknown_targets() {
        let mut r = records();
        assert!(Map::from_ordered(&r[1..]).is_err());
        r.swap(1, 2);
        assert!(Map::from_ordered(&r).is_err());
        r.swap(1, 2);
        r[0].1 = Threshold { high: 0, low: 0 };
        let m = Map::from_ordered(&r).unwrap();
        let mut e = Editor::new();
        e.assign(12);
        assert!(m.edited(&e.draft).is_err());
    }
}

/// Private preflight data exported from a GG cache. This is not live readback.
#[derive(Clone)]
pub struct Snapshot {
    pub slot: u8,
    pub exported: String,
    original: Map,
    secondary: Option<Vec<(u8, u8)>>,
    pub stored: Option<crate::profiles::StoredSlot>,
}
impl Snapshot {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let mut lines = std::str::from_utf8(bytes).ok()?.lines();
        let mut secondary = match lines.next()? {
            "APC1610-GG-PRIMARY-v1" => None,
            "APC1610-GG-PRIMARY-v2" => Some(Vec::new()),
            _ => return None,
        };
        let mut details = lines.next()?.strip_prefix("1038:1610,4.16.8,")?.split(',');
        let slot = details.next()?.parse().ok()?;
        let exported = details.next()?;
        if !(1..=5).contains(&slot)
            || details.next().is_some()
            || exported.len() != 20
            || !exported
                .bytes()
                .zip(b"0000-00-00T00:00:00Z")
                .all(|(c, &template)| {
                    if template == b'0' {
                        c.is_ascii_digit()
                    } else {
                        c == template
                    }
                })
        {
            return None;
        }
        let mut records = Vec::new();
        for line in lines {
            let mut fields = line.split(',');
            let mut byte = || {
                let s = fields.next()?;
                if !s.bytes().all(|v| v.is_ascii_digit()) {
                    return None;
                }
                s.parse::<u8>().ok()
            };
            let id = byte()?;
            let pair = Threshold {
                high: byte()?,
                low: byte()?,
            };
            let primary = pair.tenths()?;
            if let Some(keys) = &mut secondary {
                let second = Threshold {
                    high: byte()?,
                    low: byte()?,
                };
                if second
                    != (Threshold {
                        high: 255,
                        low: 255,
                    })
                {
                    let depth = second.tenths()?;
                    if depth <= primary || keys.len() >= 8 {
                        return None;
                    }
                    keys.push((id, depth));
                }
            }
            if fields.next().is_some() {
                return None;
            }
            records.push((id, pair));
        }
        let original = Map::from_ordered(&records).ok()?;
        Some(Self {
            slot,
            exported: exported.to_string(),
            original,
            secondary,
            stored: None,
        })
    }
    /// Links are local consistency checks. Never accept device commands from a file.
    pub fn pair(bytes: &[u8], stored: crate::profiles::StoredSlot) -> Option<Vec<u8>> {
        use sha2::{Digest, Sha256};
        let snap = Self::parse(bytes)?;
        if snap.slot != stored.number || bytes.len() > 2048 {
            return None;
        }
        let mut data = b"APC1610-link-v1".to_vec();
        data.extend(stored.digest);
        data.extend(bytes);
        let checksum = Sha256::digest(&data);
        data.extend(checksum);
        Some(data)
    }
    pub fn paired(bytes: &[u8], stored: crate::profiles::StoredSlot) -> Option<Self> {
        let body = bytes.strip_prefix(b"APC1610-link-v1")?;
        let source = body.get(32..body.len().checked_sub(32)?)?;
        if Self::pair(source, stored)? != bytes {
            return None;
        }
        let mut snap = Self::parse(source)?;
        snap.stored = Some(stored);
        Some(snap)
    }
    pub fn summary(&self) -> String {
        let mut values = self
            .original
            .records()
            .filter_map(|(_, pair)| pair.tenths());
        let Some(first) = values.next() else {
            return "Unavailable".into();
        };
        if values.all(|v| v == first) {
            format!("{}.{} mm", first / 10, first % 10)
        } else {
            "Mixed".into()
        }
    }
    pub fn value(&self, usage: usize) -> Option<u8> {
        self.original
            .records()
            .find(|(id, _)| *id as usize == usage)?
            .1
            .tenths()
    }
    pub fn secondary_note(&self) -> String {
        match &self.secondary {
            None => {
                "Legacy snapshot. Confirm secondary actuation is disabled before previewing.".into()
            }
            Some(v) => format!("{} secondary thresholds in the snapshot.", v.len()),
        }
    }
    pub fn prepare(&self, edits: Option<&Draft>) -> Result<Map, String> {
        let Some(draft) = edits else {
            return Ok(self.original.clone());
        };
        if let Some(keys) = &self.secondary {
            for &(id, depth) in keys {
                if draft.tenths(id as usize).is_some_and(|p| p >= depth) {
                    return Err(format!(
                        "Key {id:02X}: choose a primary distance below {}.{} mm.",
                        depth / 10,
                        depth % 10
                    ));
                }
            }
        }
        let changed = self.original.edited(draft)?;
        if changed == self.original {
            return Err("Set a different distance on at least one key.".into());
        }
        if draft
            .tenths(227)
            .is_some_and(|v| Some(v) != self.value(227))
        {
            return Err("Left Win is locked. Clear its edit before previewing.".into());
        }
        Ok(changed)
    }
}
#[cfg(test)]
mod snapshot_tests {
    use super::*;
    fn sample() -> String {
        let mut s =
            String::from("APC1610-GG-PRIMARY-v1\n1038:1610,4.16.8,5,2026-12-28T00:00:00Z\n");
        for id in usages() {
            s.push_str(&format!("{id},50,46\n"));
        }
        s
    }
    #[test]
    fn links_bind_both_images_and_snapshot() {
        use crate::profiles::StoredSlot;
        let slot = StoredSlot {
            number: 5,
            digest: [42; 32],
        };
        let mut bytes = Snapshot::pair(sample().as_bytes(), slot).unwrap();
        assert_eq!(Snapshot::paired(&bytes, slot).unwrap().summary(), "1.8 mm");
        for bad in [
            StoredSlot { number: 4, ..slot },
            StoredSlot {
                digest: [21; 32],
                ..slot
            },
        ] {
            assert!(Snapshot::paired(&bytes, bad).is_none());
        }
        for i in 0..bytes.len() {
            assert!(Snapshot::paired(&bytes[..i], slot).is_none());
        }
        bytes[90] ^= 1;
        assert!(Snapshot::paired(&bytes, slot).is_none());
    }
    #[test]
    fn secondary_constraints() {
        let plain = sample()
            .replace("PRIMARY-v1", "PRIMARY-v2")
            .replace(",50,46\n", ",50,46,255,255\n");
        let with_n = |n| plain.replacen("255,255", "64,59", n);
        assert!(Snapshot::parse(with_n(9).as_bytes()).is_none());
        assert!(Snapshot::parse(plain.replacen("255,255", "50,46", 1).as_bytes()).is_none());
        let eight = Snapshot::parse(with_n(8).as_bytes()).unwrap();
        let mut e = crate::actuation::Editor::new();
        e.assign(21);
        assert!(eight.prepare(Some(&e.draft)).is_err());
        e.assign(20);
        assert!(eight.prepare(Some(&e.draft)).is_ok());
    }
    #[test]
    fn reject_corrupt_snapshots() {
        for input in [
            sample().replace("1610", "1640"),
            sample().replace("4.16.8", "4.16.6"),
            sample().replace("4,50,46\n", ""),
            sample().replace("50,46", "255,255"),
            sample().replace("50,46", "-1,46"),
            sample() + "1,2,3\n",
        ] {
            assert!(Snapshot::parse(input.as_bytes()).is_none());
        }
    }
    #[test]
    fn reapply_from_immutable_source() {
        let s = Snapshot::parse(sample().as_bytes()).unwrap();
        let mut e = crate::actuation::Editor::new();
        e.assign(21);
        let preview = s.prepare(Some(&e.draft)).unwrap().frame();
        let original = s.prepare(None).unwrap().frame();
        assert_eq!(preview[4..6], [64, 59]);
        assert_eq!(original[4..6], [50, 46]);
        assert_eq!(preview[6..], original[6..]);
        e.select(227, false);
        e.assign(21);
        assert!(s.prepare(Some(&e.draft)).is_err());
    }
}
