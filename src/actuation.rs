//! Sparse primary actuation edits for the Nordic ISO board.
//! Distances here are user choices, never unverified switch readings.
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
        if !adjustable(id) {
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
                adjustable(id)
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
    fn iso_keys() {
        let mut e = Editor::new();
        e.group(false);
        assert_eq!(e.count(), 62);
        assert!(e.contains(100) && e.contains(50) && !e.contains(49));
        assert_eq!(
            crate::layout().iter().filter(|k| e.contains(k.id)).count(),
            62
        );
        e.assign(40);
        assert_eq!(e.draft.edits().count(), 62);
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
        assert_eq!(e.draft.tenths(227), Some(18));
        assert_eq!(e.draft.tenths(4), Some(21));
        e.undo();
        assert_eq!(e.draft, original);
        e.group(true);
        e.assign(0);
        assert_eq!(e.draft.edits().count(), 58);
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
