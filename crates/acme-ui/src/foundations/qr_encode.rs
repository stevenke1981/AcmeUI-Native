//! A QR Code Model 2 encoder: byte mode, error-correction level M, versions
//! 1 to 40 (ISO/IEC 18004). Internal to [`super::qr_code`].

/// Error-correction codewords per block at level M, by version.
const ECC_PER_BLOCK: [u8; 41] = [
    0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
];

/// Error-correction blocks at level M, by version.
const ECC_BLOCKS: [u8; 41] = [
    0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23,
    25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
];

/// Format bits for level M.
const ECL_M_FORMAT_BITS: u32 = 0;

/// A square grid of modules; `true` is dark. Indexed `[row][column]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct QrMatrix {
    pub version: usize,
    pub mask: u8,
    pub size: usize,
    modules: Vec<bool>,
}

impl QrMatrix {
    pub fn dark(&self, row: usize, column: usize) -> bool {
        self.modules[row * self.size + column]
    }
}

/// Encode `data` as bytes, or `None` when it exceeds version 40-M (2,331 bytes).
pub(crate) fn encode(data: &[u8]) -> Option<QrMatrix> {
    let version = (1..=40).find(|&v| {
        let count_bits = if v < 10 { 8 } else { 16 };
        4 + count_bits + data.len() * 8 <= data_codewords(v) * 8
    })?;
    let codewords = add_ecc_and_interleave(&data_codewords_for(data, version), version);
    let mut grid = Grid::new(version);
    grid.draw_function_patterns();
    grid.draw_codewords(&codewords);
    let mask = (0..8u8)
        .min_by_key(|&mask| {
            let mut trial = grid.clone();
            trial.apply_mask(mask);
            trial.draw_format_bits(mask);
            trial.penalty()
        })
        .expect("eight masks");
    grid.apply_mask(mask);
    grid.draw_format_bits(mask);
    Some(QrMatrix {
        version,
        mask,
        size: grid.size,
        modules: grid.modules,
    })
}

fn raw_data_modules(version: usize) -> usize {
    let mut result = (16 * version + 128) * version + 64;
    if version >= 2 {
        let align = version / 7 + 2;
        result -= (25 * align - 10) * align - 55;
        if version >= 7 {
            result -= 36;
        }
    }
    result
}

fn data_codewords(version: usize) -> usize {
    raw_data_modules(version) / 8
        - usize::from(ECC_PER_BLOCK[version]) * usize::from(ECC_BLOCKS[version])
}

fn data_codewords_for(data: &[u8], version: usize) -> Vec<u8> {
    let capacity = data_codewords(version) * 8;
    let mut bits = BitBuffer::default();
    bits.push(0b0100, 4);
    bits.push(data.len() as u32, if version < 10 { 8 } else { 16 });
    for &byte in data {
        bits.push(u32::from(byte), 8);
    }
    let terminator = (capacity - bits.len).min(4);
    bits.push(0, terminator);
    bits.push(0, (8 - bits.len % 8) % 8);
    for pad in [0xEC, 0x11].into_iter().cycle() {
        if bits.len >= capacity {
            break;
        }
        bits.push(pad, 8);
    }
    bits.bytes
}

#[derive(Default)]
struct BitBuffer {
    bytes: Vec<u8>,
    len: usize,
}

impl BitBuffer {
    fn push(&mut self, value: u32, count: usize) {
        for i in (0..count).rev() {
            if self.len.is_multiple_of(8) {
                self.bytes.push(0);
            }
            if (value >> i) & 1 == 1 {
                *self.bytes.last_mut().expect("byte") |= 0x80 >> (self.len % 8);
            }
            self.len += 1;
        }
    }
}

fn add_ecc_and_interleave(data: &[u8], version: usize) -> Vec<u8> {
    let blocks = usize::from(ECC_BLOCKS[version]);
    let ecc_len = usize::from(ECC_PER_BLOCK[version]);
    let raw = raw_data_modules(version) / 8;
    let short_blocks = blocks - raw % blocks;
    let short_len = raw / blocks;
    let divisor = reed_solomon_divisor(ecc_len);
    let mut all = Vec::with_capacity(blocks);
    let mut start = 0;
    for i in 0..blocks {
        let len = short_len - ecc_len + usize::from(i >= short_blocks);
        let mut block = data[start..start + len].to_vec();
        start += len;
        let ecc = reed_solomon_remainder(&block, &divisor);
        if i < short_blocks {
            block.push(0);
        }
        block.extend(ecc);
        all.push(block);
    }
    let mut result = Vec::with_capacity(raw);
    for i in 0..all[0].len() {
        for (j, block) in all.iter().enumerate() {
            if i != short_len - ecc_len || j >= short_blocks {
                result.push(block[i]);
            }
        }
    }
    result
}

fn gf_multiply(x: u8, y: u8) -> u8 {
    let mut z: u32 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x11D);
        z ^= ((u32::from(y) >> i) & 1) * u32::from(x);
    }
    z as u8
}

fn reed_solomon_divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree];
    result[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = gf_multiply(result[j], root);
            if j + 1 < degree {
                result[j] ^= result[j + 1];
            }
        }
        root = gf_multiply(root, 0x02);
    }
    result
}

fn reed_solomon_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len()];
    for &byte in data {
        let factor = byte ^ result.remove(0);
        result.push(0);
        for (r, &coef) in result.iter_mut().zip(divisor) {
            *r ^= gf_multiply(coef, factor);
        }
    }
    result
}

#[derive(Clone)]
struct Grid {
    version: usize,
    size: usize,
    modules: Vec<bool>,
    function: Vec<bool>,
}

impl Grid {
    fn new(version: usize) -> Self {
        let size = version * 4 + 17;
        Self {
            version,
            size,
            modules: vec![false; size * size],
            function: vec![false; size * size],
        }
    }

    fn get(&self, x: usize, y: usize) -> bool {
        self.modules[y * self.size + x]
    }

    fn set_function(&mut self, x: usize, y: usize, dark: bool) {
        self.modules[y * self.size + x] = dark;
        self.function[y * self.size + x] = true;
    }

    fn alignment_positions(&self) -> Vec<usize> {
        if self.version == 1 {
            return Vec::new();
        }
        let count = self.version / 7 + 2;
        let step = if self.version == 32 {
            26
        } else {
            (self.version * 4 + count * 2 + 1) / (count * 2 - 2) * 2
        };
        let mut positions: Vec<usize> = (0..count - 1).map(|i| self.size - 7 - i * step).collect();
        positions.push(6);
        positions.reverse();
        positions
    }

    fn draw_function_patterns(&mut self) {
        for i in 0..self.size {
            self.set_function(6, i, i % 2 == 0);
            self.set_function(i, 6, i % 2 == 0);
        }
        let far = self.size - 4;
        for (x, y) in [(3, 3), (far, 3), (3, far)] {
            self.draw_finder(x, y);
        }
        let positions = self.alignment_positions();
        let last = positions.len().saturating_sub(1);
        for (i, &x) in positions.iter().enumerate() {
            for (j, &y) in positions.iter().enumerate() {
                let corner = (i == 0 && (j == 0 || j == last)) || (i == last && j == 0);
                if !corner {
                    self.draw_alignment(x, y);
                }
            }
        }
        self.draw_format_bits(0);
        self.draw_version();
    }

    fn draw_finder(&mut self, x: usize, y: usize) {
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                if (0..self.size as i32).contains(&xx) && (0..self.size as i32).contains(&yy) {
                    let dist = dx.abs().max(dy.abs());
                    self.set_function(xx as usize, yy as usize, dist != 2 && dist != 4);
                }
            }
        }
    }

    fn draw_alignment(&mut self, x: usize, y: usize) {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let dark = dx.abs().max(dy.abs()) != 1;
                self.set_function((x as i32 + dx) as usize, (y as i32 + dy) as usize, dark);
            }
        }
    }

    fn draw_format_bits(&mut self, mask: u8) {
        let data = (ECL_M_FORMAT_BITS << 3) | u32::from(mask);
        let mut rem = data;
        for _ in 0..10 {
            rem = (rem << 1) ^ ((rem >> 9) * 0x537);
        }
        let bits = ((data << 10) | rem) ^ 0x5412;
        let bit = |i: usize| (bits >> i) & 1 == 1;
        for i in 0..=5 {
            self.set_function(8, i, bit(i));
        }
        self.set_function(8, 7, bit(6));
        self.set_function(8, 8, bit(7));
        self.set_function(7, 8, bit(8));
        for i in 9..15 {
            self.set_function(14 - i, 8, bit(i));
        }
        let size = self.size;
        for i in 0..8 {
            self.set_function(size - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.set_function(8, size - 15 + i, bit(i));
        }
        self.set_function(8, size - 8, true);
    }

    fn draw_version(&mut self) {
        if self.version < 7 {
            return;
        }
        let mut rem = self.version as u32;
        for _ in 0..12 {
            rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
        }
        let bits = ((self.version as u32) << 12) | rem;
        for i in 0..18 {
            let dark = (bits >> i) & 1 == 1;
            let (a, b) = (self.size - 11 + i % 3, i / 3);
            self.set_function(a, b, dark);
            self.set_function(b, a, dark);
        }
    }

    fn draw_codewords(&mut self, data: &[u8]) {
        let mut i = 0;
        let mut right = self.size as i32 - 1;
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for vert in 0..self.size {
                for j in 0..2 {
                    let x = (right - j) as usize;
                    let upward = (right + 1) & 2 == 0;
                    let y = if upward { self.size - 1 - vert } else { vert };
                    let index = y * self.size + x;
                    if !self.function[index] && i < data.len() * 8 {
                        self.modules[index] = (data[i >> 3] >> (7 - (i & 7))) & 1 == 1;
                        i += 1;
                    }
                }
            }
            right -= 2;
        }
    }

    fn apply_mask(&mut self, mask: u8) {
        for y in 0..self.size {
            for x in 0..self.size {
                let invert = match mask {
                    0 => (x + y) % 2 == 0,
                    1 => y % 2 == 0,
                    2 => x % 3 == 0,
                    3 => (x + y) % 3 == 0,
                    4 => (x / 3 + y / 2) % 2 == 0,
                    5 => x * y % 2 + x * y % 3 == 0,
                    6 => (x * y % 2 + x * y % 3) % 2 == 0,
                    _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
                };
                let index = y * self.size + x;
                if invert && !self.function[index] {
                    self.modules[index] = !self.modules[index];
                }
            }
        }
    }

    /// The ISO/IEC 18004 mask penalty: runs, 2x2 blocks, finder-like
    /// patterns and dark/light balance.
    fn penalty(&self) -> usize {
        let n = self.size;
        let mut score = 0;
        let line = |i: usize, horizontal: bool| -> Vec<bool> {
            (0..n)
                .map(|j| {
                    if horizontal {
                        self.get(j, i)
                    } else {
                        self.get(i, j)
                    }
                })
                .collect()
        };
        // A 1:1:3:1:1 dark run pattern, light before it and four light after.
        // Lines are padded with the light quiet zone, so edges count.
        const FINDER: [bool; 12] = [
            false, true, false, true, true, true, false, true, false, false, false, false,
        ];
        for horizontal in [true, false] {
            for i in 0..n {
                let modules = line(i, horizontal);
                let mut run = 1;
                for j in 1..=n {
                    if j < n && modules[j] == modules[j - 1] {
                        run += 1;
                    } else {
                        if run >= 5 {
                            score += run - 2;
                        }
                        run = 1;
                    }
                }
                let mut padded = vec![false; 4];
                padded.extend(&modules);
                padded.extend([false; 4]);
                for window in padded.windows(12) {
                    if window.iter().eq(FINDER.iter()) || window.iter().eq(FINDER.iter().rev()) {
                        score += 40;
                    }
                }
            }
        }
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let c = self.get(x, y);
                if c == self.get(x + 1, y) && c == self.get(x, y + 1) && c == self.get(x + 1, y + 1)
                {
                    score += 3;
                }
            }
        }
        let dark = self.modules.iter().filter(|&&m| m).count();
        let total = n * n;
        let k = (dark * 20)
            .abs_diff(total * 10)
            .div_ceil(total)
            .saturating_sub(1);
        score + k * 10
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    /// Decode a greyscale image with an independent decoder (`rqrr`):
    /// `(version, ecc level bits, text)` of the single code found.
    pub fn decode(width: usize, height: usize, pixels: &[u8]) -> (usize, u16, String) {
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| {
            pixels[y * width + x]
        });
        let grids = image.detect_grids();
        assert_eq!(grids.len(), 1, "exactly one code is found");
        let (meta, text) = grids[0].decode().expect("the code decodes");
        (meta.version.0, meta.ecc_level, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render with the four-module quiet zone at `scale` pixels per module.
    fn render(matrix: &QrMatrix, scale: usize) -> (usize, Vec<u8>) {
        let side = (matrix.size + 8) * scale;
        let mut pixels = vec![255u8; side * side];
        for row in 0..matrix.size {
            for column in 0..matrix.size {
                if matrix.dark(row, column) {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let (y, x) = ((row + 4) * scale + dy, (column + 4) * scale + dx);
                            pixels[y * side + x] = 0;
                        }
                    }
                }
            }
        }
        (side, pixels)
    }

    fn round_trip(text: &str) -> QrMatrix {
        let matrix = encode(text.as_bytes()).expect("fits");
        let (side, pixels) = render(&matrix, 3);
        let (version, ecc, decoded) = test_support::decode(side, side, &pixels);
        assert_eq!(decoded, text, "version {}", matrix.version);
        assert_eq!(version, matrix.version);
        assert_eq!(ecc, ECL_M_FORMAT_BITS as u16, "level M");
        matrix
    }

    /// Byte capacity of a version at level M.
    fn capacity(version: usize) -> usize {
        (data_codewords(version) * 8 - 4 - if version < 10 { 8 } else { 16 }) / 8
    }

    #[test]
    fn every_version_decodes_at_its_full_capacity() {
        for version in 1..=40 {
            let text: String = (0..capacity(version))
                .map(|i| char::from(b'!' + (i * 7 % 90) as u8))
                .collect();
            let matrix = round_trip(&text);
            assert_eq!(matrix.version, version, "the smallest version that fits");
            assert_eq!(matrix.size, version * 4 + 17);
        }
    }

    #[test]
    fn one_byte_more_than_a_version_holds_moves_to_the_next() {
        for version in 1..40 {
            let bytes = vec![b'a'; capacity(version) + 1];
            assert_eq!(encode(&bytes).expect("fits").version, version + 1);
        }
        assert_eq!(capacity(40), 2331);
        assert!(encode(&[b'a'; 2332]).is_none(), "beyond version 40-M");
    }

    #[test]
    fn utf8_urls_and_empty_values_decode() {
        for text in [
            "",
            "https://acme-ui.native",
            "繁體中文 · 掃描測試",
            "mailto:support@example.com?subject=AcmeUI",
        ] {
            round_trip(text);
        }
    }

    #[test]
    fn every_mask_decodes() {
        let text = "Mask coverage 0123456789";
        let codewords = add_ecc_and_interleave(&data_codewords_for(text.as_bytes(), 2), 2);
        for mask in 0..8 {
            let mut grid = Grid::new(2);
            grid.draw_function_patterns();
            grid.draw_codewords(&codewords);
            grid.apply_mask(mask);
            grid.draw_format_bits(mask);
            let matrix = QrMatrix {
                version: 2,
                mask,
                size: grid.size,
                modules: grid.modules,
            };
            let (side, pixels) = render(&matrix, 3);
            assert_eq!(
                test_support::decode(side, side, &pixels).2,
                text,
                "mask {mask}"
            );
        }
    }

    #[test]
    fn reed_solomon_matches_the_standard_example() {
        // ISO/IEC 18004 Annex I: "01234567" at 1-M, data and ECC codewords.
        let data = [
            0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
            0xEC, 0x11,
        ];
        let ecc = reed_solomon_remainder(&data, &reed_solomon_divisor(10));
        assert_eq!(
            ecc,
            [0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55]
        );
    }
}
