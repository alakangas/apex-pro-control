//! Sparse primary actuation edits for the Nordic ISO board.
//! Distances here are user choices, never unverified switch readings.
/// GG 126 full-size labels. Keep unknown pairs intact, including sentinel values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Threshold {
    pub high: u8,
    pub low: u8,
}

const TABLE: [(u8, u8); 40] = [
    (6, 6),
    (6, 5),
    (8, 6),
    (10, 8),
    (11, 10),
    (13, 11),
    (15, 13),
    (18, 15),
    (20, 18),
    (23, 20),
    (25, 23),
    (28, 25),
    (31, 28),
    (35, 31),
    (38, 35),
    (42, 38),
    (46, 42),
    (50, 46),
    (55, 50),
    (59, 55),
    (64, 59),
    (70, 64),
    (76, 70),
    (82, 76),
    (89, 82),
    (96, 89),
    (104, 96),
    (113, 104),
    (123, 113),
    (133, 123),
    (144, 133),
    (156, 144),
    (170, 156),
    (184, 170),
    (192, 184),
    (200, 192),
    (208, 200),
    (217, 208),
    (217, 210),
    (217, 212),
];
impl Threshold {
    pub fn from_tenths(value: u8) -> Option<Self> {
        let &(high, low) = TABLE.get(value.checked_sub(1)? as usize)?;
        Some(Self { high, low })
    }
    pub fn tenths(self) -> Option<u8> {
        TABLE
            .iter()
            .position(|pair| *pair == (self.high, self.low))
            .map(|i| i as u8 + 1)
    }
}
/// GG's exact legacy-to-modern migrations. A legacy pair must be identified
/// by its source format, never inferred from an unknown byte offset.
pub const LEGACY: [(Threshold, Threshold); 10] = [
    (
        Threshold { high: 20, low: 19 },
        Threshold { high: 20, low: 18 },
    ),
    (
        Threshold { high: 29, low: 27 },
        Threshold { high: 28, low: 25 },
    ),
    (
        Threshold { high: 39, low: 36 },
        Threshold { high: 38, low: 35 },
    ),
    (
        Threshold { high: 49, low: 46 },
        Threshold { high: 50, low: 46 },
    ),
    (
        Threshold { high: 63, low: 58 },
        Threshold { high: 64, low: 59 },
    ),
    (
        Threshold { high: 90, low: 83 },
        Threshold { high: 89, low: 82 },
    ),
    (
        Threshold {
            high: 130,
            low: 122,
        },
        Threshold {
            high: 133,
            low: 123,
        },
    ),
    (
        Threshold {
            high: 165,
            low: 156,
        },
        Threshold {
            high: 170,
            low: 156,
        },
    ),
    (
        Threshold {
            high: 190,
            low: 181,
        },
        Threshold {
            high: 192,
            low: 184,
        },
    ),
    (
        Threshold {
            high: 210,
            low: 200,
        },
        Threshold {
            high: 208,
            low: 200,
        },
    ),
];
pub fn migrate_legacy(pair: Threshold) -> Threshold {
    LEGACY
        .iter()
        .find(|(old, _)| pair == *old)
        .map(|(_, new)| *new)
        .unwrap_or(pair)
}
pub const fn adjustable(id: usize) -> bool {
    matches!(id, 4..=40 | 42..=48 | 50..=57 | 100 | 224..=231 | 240)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft([u8; 256]);

impl Draft {
    pub const EMPTY: Self = Self([0; 256]);
    const MAGIC: &[u8] = b"APC1610-ISO-keys-v1\0";
    pub fn tenths(&self, id: usize) -> Option<u8> {
        self.0.get(id).copied().filter(|v| *v != 0)
    }
    pub fn edits(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(id, &v)| (v != 0).then_some((id, v)))
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Self::MAGIC.to_vec();
        for (id, v) in self.edits() {
            bytes.extend([id as u8, v]);
        }
        bytes
    }
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(Self::MAGIC)?;
        let (pairs, tail) = payload.as_chunks::<2>();
        if !tail.is_empty() {
            return None;
        }
        let mut result = Self::EMPTY;
        for &[id, v] in pairs {
            let id = id as usize;
            if !adjustable(id) || !(1..=40).contains(&v) || result.0[id] != 0 {
                return None;
            }
            result.0[id] = v;
        }
        Some(result)
    }
}

pub struct Editor {
    selected: [bool; 256],
    pub draft: Draft,
    history: Vec<Draft>,
    pub target: u8,
}
impl Editor {
    pub const fn new() -> Self {
        let mut selected = [false; 256];
        selected[4] = true;
        Self {
            selected,
            draft: Draft::EMPTY,
            history: Vec::new(),
            target: 20,
        }
    }
    pub fn contains(&self, id: usize) -> bool {
        self.selected.get(id).copied().unwrap_or(false)
    }
    pub fn count(&self) -> usize {
        self.selected.iter().filter(|v| **v).count()
    }
    pub fn select(&mut self, id: usize, add: bool) {
        if id == 227 || !adjustable(id) {
            return;
        }
        if add {
            if !self.selected[id] || self.count() > 1 {
                self.selected[id] = !self.selected[id];
            }
        } else {
            self.selected.fill(false);
            self.selected[id] = true;
            if let Some(value) = self.draft.tenths(id) {
                self.target = value;
            }
        }
    }
    pub fn group(&mut self, wasd: bool) {
        self.selected = std::array::from_fn(|id| {
            if wasd {
                matches!(id, 4 | 7 | 22 | 26)
            } else {
                id != 227 && adjustable(id)
            }
        });
    }
    pub fn replace(&mut self, next: Draft) {
        if next == self.draft {
            return;
        }
        if self.history.len() >= 32 {
            self.history.remove(0);
        }
        self.history.push(std::mem::replace(&mut self.draft, next));
    }
    pub fn assign(&mut self, tenths: u8) {
        if tenths > 40 {
            return;
        }
        let mut next = self.draft.clone();
        for (k, v) in next.0.iter_mut().enumerate() {
            if self.selected[k] {
                *v = tenths
            }
        }
        self.replace(next);
    }
    pub fn undo(&mut self) {
        if let Some(prev) = self.history.pop() {
            self.draft = prev;
        }
    }
}
impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_conversion_preserves_unknowns() {
        let mut csv = String::from("legacy_high,legacy_low,modern_high,modern_low,millimetres\n");
        for (old, new) in LEGACY {
            assert_eq!(migrate_legacy(old), new);
            assert_eq!(migrate_legacy(new), new);
            let d = new.tenths().unwrap();
            csv.push_str(&format!(
                "{},{},{},{},{}.{}\n",
                old.high,
                old.low,
                new.high,
                new.low,
                d / 10,
                d % 10
            ));
        }
        assert_eq!(
            include_str!("../docs/legacy-actuation.csv").replace("\r\n", "\n"),
            csv
        );
        for unknown in [
            Threshold { high: 0, low: 0 },
            Threshold {
                high: 255,
                low: 255,
            },
            Threshold { high: 49, low: 48 },
        ] {
            assert_eq!(migrate_legacy(unknown), unknown);
        }
    }
    #[test]
    fn exact_conversion_table() {
        let mut csv = String::from("millimetres,high_decimal,low_decimal\n");
        for step in 1..=40 {
            let pair = Threshold::from_tenths(step).unwrap();
            assert_eq!(pair.tenths(), Some(step));
            csv.push_str(&format!(
                "{}.{},{},{}\n",
                step / 10,
                step % 10,
                pair.high,
                pair.low
            ));
        }
        assert_eq!(
            include_str!("../docs/primary-actuation.csv").replace("\r\n", "\n"),
            csv
        );
        for (high, low, step) in [
            (6, 6, 1),
            (6, 5, 2),
            (50, 46, 18),
            (64, 59, 21),
            (82, 76, 24),
            (217, 212, 40),
        ] {
            assert_eq!(Threshold { high, low }.tenths(), Some(step));
        }
        for (high, low) in [(0, 0), (255, 255), (59, 64), (217, 209)] {
            assert_eq!(Threshold { high, low }.tenths(), None);
        }
        assert_eq!(Threshold::from_tenths(0), None);
        assert_eq!(Threshold::from_tenths(41), None);
    }
    #[test]
    fn iso_keys() {
        let mut e = Editor::new();
        e.group(false);
        assert_eq!(e.count(), 61);
        assert!(e.contains(100) && e.contains(50) && !e.contains(49));
        assert_eq!(
            crate::layout().iter().filter(|k| e.contains(k.id)).count(),
            61
        );
        e.assign(40);
        assert_eq!(e.draft.edits().count(), 61);
        assert_eq!(Draft::decode(&e.draft.encode()), Some(e.draft));
    }
    #[test]
    fn spare_slot_regression() {
        let mut e = Editor::new();
        e.group(false);
        e.assign(18);
        let original = e.draft.clone();
        e.select(4, false);
        e.assign(21);
        assert_eq!(e.draft.tenths(227), None);
        assert_eq!(e.draft.tenths(4), Some(21));
        e.undo();
        assert_eq!(e.draft, original);
        e.group(true);
        e.assign(0);
        assert_eq!(e.draft.edits().count(), 57);
    }
    #[test]
    fn invalid_files() {
        for pairs in [
            &[4, 41][..],
            &[4, 0],
            &[4, 18, 4, 19],
            &[49, 12],
            &[41, 18],
            &[4],
        ] {
            let mut data = Draft::EMPTY.encode();
            data.extend(pairs);
            assert!(Draft::decode(&data).is_none());
        }
    }
}
