//! Bounded cache of encoded QR symbols (ROADMAP 235 W8). A widget tree is
//! rebuilt every frame and encoding tries eight masks, so [`super::qr_code`]
//! asks here first. Internal.

use std::cell::RefCell;
use std::sync::Arc;

use super::qr_code::QrErrorCorrection;
use super::qr_encode::{QrMatrix, encode};

/// Symbols kept per thread.
const MAX_ENTRIES: usize = 32;
/// Bytes of values and runs kept per thread.
const MAX_BYTES: usize = 256 * 1024;
/// An entry above this is not kept. Every value that fits a symbol is well
/// below it; an over-long one is rejected by the encoder without much work.
const MAX_ENTRY_BYTES: usize = MAX_BYTES / 4;

/// A horizontal run of dark modules: `(row, first column, length)`. A symbol
/// is at most 177 modules wide.
pub(crate) type Run = (u8, u8, u8);

/// What painting needs of an encoded symbol. Cloning shares the runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QrSymbol {
    /// Modules along one side.
    pub modules: usize,
    pub runs: Arc<[Run]>,
}

struct Entry {
    value: Box<[u8]>,
    level: QrErrorCorrection,
    /// `None` when the value does not fit at this level.
    symbol: Option<QrSymbol>,
}

impl Entry {
    fn bytes(&self) -> usize {
        entry_bytes(&self.value, self.symbol.as_ref())
    }
}

fn entry_bytes(value: &[u8], symbol: Option<&QrSymbol>) -> usize {
    value.len() + symbol.map_or(0, |s| std::mem::size_of_val(&*s.runs))
}

struct Cache {
    /// Least recently used first.
    entries: Vec<Entry>,
    /// Sum of [`Entry::bytes`].
    bytes: usize,
    #[cfg(test)]
    encodes: usize,
}

impl Cache {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            bytes: 0,
            #[cfg(test)]
            encodes: 0,
        }
    }

    fn symbol(&mut self, value: &[u8], level: QrErrorCorrection) -> Option<QrSymbol> {
        // The whole key is compared: a hash match could paint another value.
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.level == level && *entry.value == *value)
        {
            let entry = self.entries.remove(index);
            let symbol = entry.symbol.clone();
            self.entries.push(entry);
            return symbol;
        }
        #[cfg(test)]
        {
            self.encodes += 1;
        }
        let symbol = encode(value, level).as_ref().map(symbol_of);
        let bytes = entry_bytes(value, symbol.as_ref());
        if bytes <= MAX_ENTRY_BYTES {
            while self.entries.len() >= MAX_ENTRIES || self.bytes + bytes > MAX_BYTES {
                self.bytes -= self.entries.remove(0).bytes();
            }
            self.entries.push(Entry {
                value: value.into(),
                level,
                symbol: symbol.clone(),
            });
            self.bytes += bytes;
        }
        symbol
    }
}

/// The dark runs of each row.
fn symbol_of(matrix: &QrMatrix) -> QrSymbol {
    // Sides and coordinates fit a byte: version 40 is 177 modules wide.
    let byte = |n: usize| u8::try_from(n).expect("a module index fits a byte");
    let mut runs = Vec::new();
    for row in 0..matrix.size {
        let mut column = 0;
        while column < matrix.size {
            if matrix.dark(row, column) {
                let start = column;
                while column < matrix.size && matrix.dark(row, column) {
                    column += 1;
                }
                runs.push((byte(row), byte(start), byte(column - start)));
            } else {
                column += 1;
            }
        }
    }
    QrSymbol {
        modules: matrix.size,
        runs: runs.into(),
    }
}

thread_local! {
    static CACHE: RefCell<Cache> = const { RefCell::new(Cache::new()) };
}

/// The symbol for `value` at `level`, encoded once while it stays cached, or
/// `None` when the value does not fit.
pub(crate) fn symbol(value: &[u8], level: QrErrorCorrection) -> Option<QrSymbol> {
    CACHE.with_borrow_mut(|cache| cache.symbol(value, level))
}

#[cfg(test)]
pub(crate) mod test_support {
    /// Encodes performed by the cache of the calling thread.
    pub fn encodes() -> usize {
        super::CACHE.with_borrow(|cache| cache.encodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: [QrErrorCorrection; 4] = [
        QrErrorCorrection::L,
        QrErrorCorrection::M,
        QrErrorCorrection::Q,
        QrErrorCorrection::H,
    ];

    /// What the encoder says, without any cache.
    fn direct(value: &[u8], level: QrErrorCorrection) -> Option<QrSymbol> {
        encode(value, level).as_ref().map(symbol_of)
    }

    fn assert_bounded(cache: &Cache) {
        assert!(
            cache.entries.len() <= MAX_ENTRIES,
            "{}",
            cache.entries.len()
        );
        assert!(cache.bytes <= MAX_BYTES, "{}", cache.bytes);
        assert_eq!(
            cache.bytes,
            cache.entries.iter().map(Entry::bytes).sum::<usize>()
        );
    }

    fn values() -> Vec<Vec<u8>> {
        let mut values: Vec<Vec<u8>> = [
            "",
            "7",
            "0123456789",
            "HTTPS://ACME-UI.NATIVE/A1",
            "https://acme-ui.native",
            "繁體中文 · 掃描",
        ]
        .iter()
        .map(|text| text.as_bytes().to_vec())
        .collect();
        // Neighbours that differ in one byte, and growing versions.
        for n in [1, 17, 18, 100, 101, 600] {
            values.push(vec![b'a'; n]);
            let mut other = vec![b'a'; n];
            other[n - 1] = b'b';
            values.push(other);
        }
        // Too long for H, then for every level.
        values.push(vec![b'x'; 1_274]);
        values.push(vec![b'x'; 2_954]);
        values
    }

    /// Cached answers equal the encoder's, on the first and on later requests,
    /// including "does not fit".
    #[test]
    fn cached_symbols_equal_direct_encodes() {
        let mut cache = Cache::new();
        let values = values();
        for _ in 0..3 {
            for value in &values {
                for level in LEVELS {
                    let expected = direct(value, level);
                    // Twice in a row: the second is a hit.
                    for _ in 0..2 {
                        assert_eq!(cache.symbol(value, level), expected, "{level:?}");
                        assert_bounded(&cache);
                    }
                }
            }
        }
        assert!(direct(&values[values.len() - 1], QrErrorCorrection::L).is_none());
    }

    /// The runs paint exactly the dark modules.
    #[test]
    fn runs_cover_exactly_the_dark_modules() {
        for value in [&b"acme"[..], &[b'z'; 2_953]] {
            let matrix = encode(value, QrErrorCorrection::L).expect("fits");
            let symbol = symbol_of(&matrix);
            let mut dark = vec![false; matrix.size * matrix.size];
            for &(row, column, len) in symbol.runs.iter() {
                for x in 0..usize::from(len) {
                    let at = usize::from(row) * matrix.size + usize::from(column) + x;
                    assert!(!std::mem::replace(&mut dark[at], true), "overlap");
                }
            }
            for row in 0..matrix.size {
                for column in 0..matrix.size {
                    assert_eq!(dark[row * matrix.size + column], matrix.dark(row, column));
                }
            }
        }
    }

    #[test]
    fn the_level_is_part_of_the_key() {
        let mut cache = Cache::new();
        let value = b"https://acme-ui.native/levels";
        let low = cache.symbol(value, QrErrorCorrection::L);
        let high = cache.symbol(value, QrErrorCorrection::H);
        assert_ne!(low, high);
        assert_eq!(cache.symbol(value, QrErrorCorrection::L), low);
        assert_eq!(cache.symbol(value, QrErrorCorrection::H), high);
        assert_eq!(cache.encodes, 2);
    }

    #[test]
    fn a_hit_shares_the_runs_and_does_not_encode_again() {
        let mut cache = Cache::new();
        let first = cache.symbol(b"shared", QrErrorCorrection::M).expect("fits");
        let second = cache.symbol(b"shared", QrErrorCorrection::M).expect("fits");
        assert!(Arc::ptr_eq(&first.runs, &second.runs));
        let too_long = vec![b'a'; 3_000];
        assert_eq!(cache.symbol(&too_long, QrErrorCorrection::M), None);
        assert_eq!(cache.symbol(&too_long, QrErrorCorrection::M), None);
        assert_eq!(cache.encodes, 2);
    }

    #[test]
    fn the_entry_count_is_bounded_and_the_least_recently_used_goes_first() {
        let mut cache = Cache::new();
        let value = |i: usize| format!("value {i}").into_bytes();
        for i in 0..MAX_ENTRIES {
            cache.symbol(&value(i), QrErrorCorrection::M);
        }
        // Touch the oldest, then add one: the second oldest leaves.
        cache.symbol(&value(0), QrErrorCorrection::M);
        cache.symbol(&value(MAX_ENTRIES), QrErrorCorrection::M);
        assert_eq!(cache.entries.len(), MAX_ENTRIES);
        assert_bounded(&cache);
        let before = cache.encodes;
        cache.symbol(&value(0), QrErrorCorrection::M);
        assert_eq!(cache.encodes, before);
        cache.symbol(&value(1), QrErrorCorrection::M);
        assert_eq!(cache.encodes, before + 1);
    }

    #[test]
    fn the_byte_total_is_bounded() {
        let mut cache = Cache::new();
        // Version 40 symbols: the byte cap binds long before the entry cap.
        for i in 0..24u8 {
            let value = vec![i; 2_900];
            assert!(cache.symbol(&value, QrErrorCorrection::L).is_some());
            assert_bounded(&cache);
        }
        assert!(cache.entries.len() < 24, "{}", cache.entries.len());
        assert!(cache.entries.len() > 1, "{}", cache.entries.len());

        // A value too big to keep is answered and evicts nothing.
        let (entries, bytes) = (cache.entries.len(), cache.bytes);
        let huge = vec![b'a'; MAX_ENTRY_BYTES + 1];
        assert_eq!(cache.symbol(&huge, QrErrorCorrection::L), None);
        assert_eq!((cache.entries.len(), cache.bytes), (entries, bytes));
    }
}
