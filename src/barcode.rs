//! Pure-Rust barcode and QR Code encoders with crisp SVG rendering.
//! Supports Code 39 (3 of 9), Code 128-B, and QR Code (Byte mode, ECC Level L, v1–v4).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BarcodeKind {
    Code39,
    #[default]
    Code128,
    QrCode,
}

impl BarcodeKind {
    pub fn label(self) -> &'static str {
        match self {
            BarcodeKind::Code39 => "Code 39",
            BarcodeKind::Code128 => "Code 128",
            BarcodeKind::QrCode => "QR Code",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BarcodeKind::Code39 => "3of9",
            BarcodeKind::Code128 => "128",
            BarcodeKind::QrCode => "QR",
        }
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Code 39 (3 of 9) bar/space widths: 9 elements (5 bars, 4 spaces) where `'w'`=3, `'n'`=1.
fn code39_pattern(ch: char) -> Option<&'static str> {
    Some(match ch {
        '0' => "nnnwwnwnn",
        '1' => "wnnwnnnnw",
        '2' => "nnwwnnnnw",
        '3' => "wnwwnnnnn",
        '4' => "nnnwwnnnw",
        '5' => "wnnwwnnnn",
        '6' => "nnwwwnnnn",
        '7' => "nnnwnnwnw",
        '8' => "wnnwnnwnn",
        '9' => "nnwwnnwnn",
        'A' => "wnnnnwnnw",
        'B' => "nnwnnwnnw",
        'C' => "wnwnnwnnn",
        'D' => "nnnnwwnnw",
        'E' => "wnnnwwnnn",
        'F' => "nnwnwwnnn",
        'G' => "nnnnnwwnw",
        'H' => "wnnnnwwnn",
        'I' => "nnwnnwwnn",
        'J' => "nnnnwwwnn",
        'K' => "wnnnnnnww",
        'L' => "nnwnnnnww",
        'M' => "wnwnnnnwn",
        'N' => "nnnnwnnww",
        'O' => "wnnnwnnwn",
        'P' => "nnwnwnnwn",
        'Q' => "nnnnnnwww",
        'R' => "wnnnnnwwn",
        'S' => "nnwnnnwwn",
        'T' => "nnnnwnwwn",
        'U' => "wwnnnnnnw",
        'V' => "nwwnnnnnw",
        'W' => "wwwnnnnnn",
        'X' => "nwnnwnnnw",
        'Y' => "wwnnwnnnn",
        'Z' => "nwwnwnnnn",
        '-' => "nwnnnnwnw",
        '.' => "wwnnnnwnn",
        ' ' => "nwwnnnwnn",
        '$' => "nwnwnwnnn",
        '/' => "nwnwnnnwn",
        '+' => "nwnnnwnwn",
        '%' => "nnnwnwnwn",
        '*' => "nwnnwnwnn",
        _ => return None,
    })
}

/// Encodes `data` as a sequence of dark/light unit modules using Code 39 (with `*` delimiters).
pub fn encode_code39(data: &str) -> Result<Vec<bool>, String> {
    let trimmed = data.trim().to_ascii_uppercase();
    if trimmed.is_empty() {
        return Err("Code 39 input cannot be empty.".into());
    }
    let mut modules = Vec::new();
    let full = format!("*{trimmed}*");
    for (idx, ch) in full.chars().enumerate() {
        let pat = code39_pattern(ch)
            .ok_or_else(|| format!("Unsupported Code 39 character: '{ch}'"))?;
        if idx > 0 {
            modules.push(false);
        }
        for (i, w) in pat.chars().enumerate() {
            let dark = i % 2 == 0;
            let width = if w == 'w' { 3 } else { 1 };
            for _ in 0..width {
                modules.push(dark);
            }
        }
    }
    Ok(modules)
}

/// Standard ISO/IEC 15417 Code 128 symbol patterns (values 0..=106).
const CODE128_PATTERNS: [&str; 107] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312",
    "132212", "221213", "221312", "231212", "112232", "122132", "122231", "113222",
    "123122", "123221", "223211", "221132", "221231", "213212", "223112", "312131",
    "311222", "321122", "321221", "312212", "322112", "322211", "212123", "212321",
    "232121", "111323", "131123", "131321", "112313", "132113", "132311", "211313",
    "231113", "231311", "112133", "112331", "132131", "113123", "113321", "133121",
    "313121", "211331", "231131", "213113", "213311", "213131", "311123", "311321",
    "331121", "312113", "312311", "332111", "314111", "221411", "431111", "111224",
    "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114",
    "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111",
    "111242", "121142", "121241", "114212", "124112", "124211", "411212", "421112",
    "421211", "212141", "214121", "412121", "111143", "111341", "131141", "114113",
    "114311", "411113", "411311", "113141", "114131", "311141", "411131", "211412",
    "211214", "211232", "2331112",
];

/// Encodes printable ASCII (`32..=126`) as dark/light unit modules using Code 128-B.
pub fn encode_code128(data: &str) -> Result<Vec<bool>, String> {
    if data.is_empty() {
        return Err("Code 128 input cannot be empty.".into());
    }
    let mut values = Vec::with_capacity(data.len() + 3);
    values.push(104usize); // Start B
    let mut checksum = 104usize;
    for (idx, ch) in data.chars().enumerate() {
        let code = ch as u32;
        if !(32..=126).contains(&code) {
            return Err(format!("Unsupported Code 128-B character: '{ch}'"));
        }
        let val = (code - 32) as usize;
        values.push(val);
        checksum += val * (idx + 1);
    }
    values.push(checksum % 103);
    values.push(106); // Stop

    let mut modules = Vec::new();
    for val in values {
        for (i, d) in CODE128_PATTERNS[val].chars().enumerate() {
            let dark = i % 2 == 0;
            let width = d.to_digit(10).unwrap_or(1);
            for _ in 0..width {
                modules.push(dark);
            }
        }
    }
    Ok(modules)
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    while b > 0 {
        if b & 1 != 0 {
            res ^= a;
        }
        let hi = a & 0x80 != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    res
}

fn rs_generator(ec_len: usize) -> Vec<u8> {
    let mut g = vec![1u8];
    let mut root = 1u8;
    for _ in 0..ec_len {
        let mut next = vec![0u8; g.len() + 1];
        for (i, &coef) in g.iter().enumerate() {
            next[i] ^= coef;
            next[i + 1] ^= gf_mul(coef, root);
        }
        g = next;
        root = gf_mul(root, 2);
    }
    g
}

fn rs_encode(data: &[u8], ec_len: usize) -> Vec<u8> {
    let poly = rs_generator(ec_len);
    let mut ec = vec![0u8; ec_len];
    for &byte in data {
        let factor = byte ^ ec[0];
        ec.rotate_left(1);
        ec[ec_len - 1] = 0;
        for i in 0..ec_len {
            ec[i] ^= gf_mul(poly[i + 1], factor);
        }
    }
    ec
}

struct BitBuf {
    bits: Vec<bool>,
}

impl BitBuf {
    fn new() -> Self {
        Self { bits: Vec::new() }
    }

    fn push(&mut self, val: u32, count: usize) {
        for i in (0..count).rev() {
            self.bits.push((val >> i) & 1 != 0);
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.bits.len().div_ceil(8));
        for chunk in self.bits.chunks(8) {
            let mut b = 0u8;
            for (i, &bit) in chunk.iter().enumerate() {
                if bit {
                    b |= 1 << (7 - i);
                }
            }
            out.push(b);
        }
        out
    }
}

/// Encodes UTF-8 bytes into a QR Code matrix (Byte mode, ECC Level L, versions 1–4).
pub fn encode_qr(data: &str) -> Result<Vec<Vec<bool>>, String> {
    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Err("QR Code input cannot be empty.".into());
    }
    // (version, size, data_codewords, ec_codewords, alignment_center)
    let (ver, size, data_cap, ec_len, align): (usize, usize, usize, usize, Option<usize>) =
        if bytes.len() <= 17 {
            (1, 21, 19, 7, None)
        } else if bytes.len() <= 32 {
            (2, 25, 34, 10, Some(18))
        } else if bytes.len() <= 53 {
            (3, 29, 55, 15, Some(22))
        } else if bytes.len() <= 78 {
            (4, 33, 80, 20, Some(26))
        } else {
            return Err("QR Code input exceeds 78 bytes (max for v4-L).".into());
        };
    let _ = ver;

    let mut bb = BitBuf::new();
    bb.push(0b0100, 4); // Byte mode
    bb.push(bytes.len() as u32, 8);
    for &b in bytes {
        bb.push(b as u32, 8);
    }
    let max_bits = data_cap * 8;
    let term = (max_bits - bb.bits.len()).min(4);
    bb.push(0, term);
    while bb.bits.len() % 8 != 0 {
        bb.bits.push(false);
    }
    let mut codewords = bb.to_bytes();
    let pads = [0xECu8, 0x11u8];
    let mut pad_idx = 0;
    while codewords.len() < data_cap {
        codewords.push(pads[pad_idx % 2]);
        pad_idx += 1;
    }
    let ec = rs_encode(&codewords, ec_len);
    codewords.extend(ec);

    let mut grid = vec![vec![false; size]; size];
    let mut reserved = vec![vec![false; size]; size];

    let set_fn = |g: &mut [Vec<bool>], r: &mut [Vec<bool>], x: usize, y: usize, dark: bool| {
        if x < size && y < size {
            g[y][x] = dark;
            r[y][x] = true;
        }
    };

    // Finder patterns + separators
    for &(ox, oy) in &[(0usize, 0usize), (size - 7, 0), (0, size - 7)] {
        for dy in 0..7usize {
            for dx in 0..7usize {
                let dark = dx == 0 || dx == 6 || dy == 0 || dy == 6 || (2..=4).contains(&dx) && (2..=4).contains(&dy);
                set_fn(&mut grid, &mut reserved, ox + dx, oy + dy, dark);
            }
        }
        for i in 0..8usize {
            let sx = if ox == 0 { 7 } else { ox - 1 };
            let sy = if oy == 0 { 7 } else { oy - 1 };
            if oy + i < size {
                set_fn(&mut grid, &mut reserved, sx, oy + i, false);
            }
            if ox + i < size {
                set_fn(&mut grid, &mut reserved, ox + i, sy, false);
            }
        }
    }

    // Alignment pattern (v2+)
    if let Some(c) = align {
        for dy in 0..5usize {
            for dx in 0..5usize {
                let dark = dx == 0 || dx == 4 || dy == 0 || dy == 4 || (dx == 2 && dy == 2);
                set_fn(&mut grid, &mut reserved, c - 2 + dx, c - 2 + dy, dark);
            }
        }
    }

    // Timing patterns
    for i in 8..(size - 8) {
        let dark = i % 2 == 0;
        if !reserved[6][i] {
            set_fn(&mut grid, &mut reserved, i, 6, dark);
        }
        if !reserved[i][6] {
            set_fn(&mut grid, &mut reserved, 6, i, dark);
        }
    }

    // Dark module & reserve format info strips
    set_fn(&mut grid, &mut reserved, 8, size - 8, true);
    for i in 0..9usize {
        if !reserved[8][i] {
            reserved[8][i] = true;
        }
        if !reserved[i][8] {
            reserved[i][8] = true;
        }
    }
    for i in 0..8usize {
        reserved[8][size - 1 - i] = true;
        reserved[size - 1 - i][8] = true;
    }

    // Place data bits in upward/downward zigzag (mask 0: (x + y) % 2 == 0)
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut x = (size - 1) as isize;
    let mut up = true;
    while x > 0 {
        if x == 6 {
            x -= 1;
        }
        for step in 0..size {
            let y = if up { size - 1 - step } else { step };
            for dx in 0..2isize {
                let cx = (x - dx) as usize;
                if !reserved[y][cx] {
                    let mut bit = if bit_idx < total_bits {
                        ((codewords[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0
                    } else {
                        false
                    };
                    bit_idx += 1;
                    if (cx + y) % 2 == 0 {
                        bit = !bit;
                    }
                    grid[y][cx] = bit;
                }
            }
        }
        x -= 2;
        up = !up;
    }

    // Format info for ECC Level L (01), Mask 0 (000) -> 0x77C4 (LSB-first masked)
    let fmt = 0x77C4u32;
    for i in 0..6usize {
        let b = (fmt >> i) & 1 != 0;
        grid[8][i] = b;
        grid[size - 1 - i][8] = b;
    }
    grid[8][7] = (fmt >> 6) & 1 != 0;
    grid[size - 7][8] = (fmt >> 6) & 1 != 0;
    grid[8][8] = (fmt >> 7) & 1 != 0;
    grid[8][size - 8] = (fmt >> 7) & 1 != 0;
    grid[7][8] = (fmt >> 8) & 1 != 0;
    grid[8][size - 7] = (fmt >> 8) & 1 != 0;
    for i in 0..6usize {
        let b = (fmt >> (9 + i)) & 1 != 0;
        grid[5 - i][8] = b;
        grid[8][size - 6 + i] = b;
    }

    Ok(grid)
}

fn linear_svg(modules: &[bool], caption: &str, bar_height: u32) -> String {
    let quiet = 10usize;
    let mod_w = 2usize;
    let total_w = (modules.len() + quiet * 2) * mod_w;
    let total_h = bar_height + 20;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{total_w}" height="{total_h}" viewBox="0 0 {total_w} {total_h}" role="img" aria-label="{}">"#,
        escape_xml(caption)
    );
    svg.push_str(&format!(r##"<rect width="{total_w}" height="{total_h}" fill="#ffffff"/>"##));
    let mut i = 0;
    while i < modules.len() {
        if modules[i] {
            let start = i;
            while i < modules.len() && modules[i] {
                i += 1;
            }
            let x = (start + quiet) * mod_w;
            let w = (i - start) * mod_w;
            svg.push_str(&format!(r##"<rect x="{x}" y="4" width="{w}" height="{bar_height}" fill="#000000"/>"##));
        } else {
            i += 1;
        }
    }
    let tx = total_w / 2;
    let ty = bar_height + 16;
    svg.push_str(&format!(
        r##"<text x="{tx}" y="{ty}" text-anchor="middle" font-family="monospace" font-size="11" fill="#111111">{}</text></svg>"##,
        escape_xml(caption)
    ));
    svg
}

pub fn barcode_svg(kind: BarcodeKind, data: &str, size: u32) -> Result<String, String> {
    match kind {
        BarcodeKind::Code39 => {
            let mods = encode_code39(data)?;
            Ok(linear_svg(&mods, &data.trim().to_ascii_uppercase(), size.max(36)))
        }
        BarcodeKind::Code128 => {
            let mods = encode_code128(data)?;
            Ok(linear_svg(&mods, data, size.max(36)))
        }
        BarcodeKind::QrCode => {
            let matrix = encode_qr(data)?;
            let n = matrix.len();
            let quiet = 4usize;
            let total = n + quiet * 2;
            let px = size.max(96);
            let mut svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{px}" viewBox="0 0 {total} {total}" shape-rendering="crispEdges" role="img" aria-label="QR: {}">"#,
                escape_xml(data)
            );
            svg.push_str(&format!(r##"<rect width="{total}" height="{total}" fill="#ffffff"/>"##));
            for (y, row) in matrix.iter().enumerate() {
                for (x, &dark) in row.iter().enumerate() {
                    if dark {
                        svg.push_str(&format!(
                            r##"<rect x="{}" y="{}" width="1" height="1" fill="#000000"/>"##,
                            x + quiet,
                            y + quiet
                        ));
                    }
                }
            }
            svg.push_str("</svg>");
            Ok(svg)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_code39_with_delimiters() {
        let mods = encode_code39("ABC-123").unwrap();
        assert!(mods.len() > 80);
        assert!(mods[0]); // starts with dark bar
        assert!(mods[mods.len() - 1]); // ends with dark bar
        let svg = barcode_svg(BarcodeKind::Code39, "ABC-123", 48).unwrap();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
    }

    #[test]
    fn encodes_code128_and_svg() {
        let mods = encode_code128("Omabinder-2026").unwrap();
        assert!(mods.len() > 100);
        assert!(mods[0] && mods[mods.len() - 1]);
        let svg = barcode_svg(BarcodeKind::Code128, "Omabinder-2026", 48).unwrap();
        assert!(svg.contains("<rect "));
    }

    #[test]
    fn encodes_qr_finder_patterns_and_svg() {
        let m = encode_qr("https://omabinder.app").unwrap();
        assert_eq!(m.len(), 25); // v2 for 21 bytes
        // Top-left finder corners
        assert!(m[0][0] && m[0][6] && m[6][0] && m[6][6] && m[3][3]);
        // Dark module
        assert!(m[m.len() - 8][8]);
        let svg = barcode_svg(BarcodeKind::QrCode, "https://omabinder.app", 128).unwrap();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
    }
}
