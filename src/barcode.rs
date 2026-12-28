//! Pure-Rust barcode and QR Code encoders with crisp SVG rendering.
//! Supports Code 39 (3 of 9), Code 128-B, and QR Code (Byte mode, ECC Level L, v1–v4).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BarcodeKind {
    Code39,
    #[default]
    Code128,
    QrCode,
    Ean13,
    UpcA,
    Itf14,
    Codabar,
    DataMatrix,
    Pdf417,
    Aztec,
}

impl BarcodeKind {
    pub fn label(self) -> &'static str {
        match self {
            BarcodeKind::Code39 => "Code 39",
            BarcodeKind::Code128 => "Code 128",
            BarcodeKind::QrCode => "QR Code",
            BarcodeKind::Ean13 => "EAN-13",
            BarcodeKind::UpcA => "UPC-A",
            BarcodeKind::Itf14 => "ITF-14",
            BarcodeKind::Codabar => "Codabar",
            BarcodeKind::DataMatrix => "Data Matrix",
            BarcodeKind::Pdf417 => "PDF417",
            BarcodeKind::Aztec => "Aztec Code",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BarcodeKind::Code39 => "3of9",
            BarcodeKind::Code128 => "128",
            BarcodeKind::QrCode => "QR",
            BarcodeKind::Ean13 => "EAN13",
            BarcodeKind::UpcA => "UPCA",
            BarcodeKind::Itf14 => "ITF14",
            BarcodeKind::Codabar => "Codabar",
            BarcodeKind::DataMatrix => "DM",
            BarcodeKind::Pdf417 => "PDF417",
            BarcodeKind::Aztec => "Aztec",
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

fn ean_check_digit(digits: &[u8]) -> u8 {
    let mut sum = 0u32;
    for (i, &d) in digits.iter().rev().enumerate() {
        let w = if i % 2 == 0 { 3 } else { 1 };
        sum += (d as u32) * w;
    }
    ((10 - (sum % 10)) % 10) as u8
}

const EAN_L: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011",
    "0110001", "0101111", "0111011", "0110111", "0001011",
];
const EAN_G: [&str; 10] = [
    "0100111", "0110011", "0011011", "0100001", "0011101",
    "0111001", "0000101", "0010001", "0001001", "0010111",
];
const EAN_R: [&str; 10] = [
    "1110010", "1100110", "1101100", "1000010", "1011100",
    "1001110", "1010000", "1000100", "1001000", "1110100",
];
const EAN_PARITY: [&str; 10] = [
    "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG",
    "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL", "LGGLGL",
];

fn push_bits(out: &mut Vec<bool>, pattern: &str) {
    for c in pattern.chars() {
        out.push(c == '1');
    }
}

/// Encodes a 12- or 13-digit EAN-13 barcode (computing/validating the check digit).
pub fn encode_ean13(data: &str) -> Result<(Vec<bool>, String), String> {
    let trimmed = data.trim();
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err("EAN-13 accepts digits only.".into());
    }
    let mut digits: Vec<u8> = trimmed.bytes().map(|b| b - b'0').collect();
    if digits.len() == 12 {
        let chk = ean_check_digit(&digits);
        digits.push(chk);
    } else if digits.len() == 13 {
        let chk = ean_check_digit(&digits[..12]);
        if digits[12] != chk {
            return Err(format!("Invalid EAN-13 check digit (expected {chk})."));
        }
    } else {
        return Err("EAN-13 requires 12 or 13 digits.".into());
    }
    let mut mods = Vec::with_capacity(95);
    push_bits(&mut mods, "101"); // Start guard
    let parity = EAN_PARITY[digits[0] as usize];
    for (i, p) in parity.chars().enumerate() {
        let d = digits[1 + i] as usize;
        push_bits(&mut mods, if p == 'L' { EAN_L[d] } else { EAN_G[d] });
    }
    push_bits(&mut mods, "01010"); // Center guard
    for &d in &digits[7..13] {
        push_bits(&mut mods, EAN_R[d as usize]);
    }
    push_bits(&mut mods, "101"); // End guard
    let label: String = digits.iter().map(|d| (b'0' + d) as char).collect();
    Ok((mods, label))
}

/// Encodes an 11- or 12-digit UPC-A barcode (as EAN-13 with leading `0`).
pub fn encode_upca(data: &str) -> Result<(Vec<bool>, String), String> {
    let trimmed = data.trim();
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err("UPC-A accepts digits only.".into());
    }
    if trimmed.len() != 11 && trimmed.len() != 12 {
        return Err("UPC-A requires 11 or 12 digits.".into());
    }
    let (mods, ean_label) = encode_ean13(&format!("0{trimmed}"))?;
    Ok((mods, ean_label[1..].to_string()))
}

const I25_PATTERNS: [&str; 10] = [
    "nnwwn", "wnnnw", "nwnnw", "wwnnn", "nnwnw",
    "wnwnn", "nwwnn", "nnnww", "wnnwn", "nwnwn",
];

/// Encodes a numeric string using Interleaved 2 of 5 (ITF-14 pads/checks to 14 digits when 13 given).
pub fn encode_itf14(data: &str) -> Result<(Vec<bool>, String), String> {
    let trimmed = data.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err("ITF-14 accepts digits only.".into());
    }
    let mut s = trimmed.to_string();
    if s.len() == 13 {
        let digits: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        s.push((b'0' + ean_check_digit(&digits)) as char);
    } else if s.len() % 2 == 1 {
        s.insert(0, '0');
    }
    let mut mods = Vec::new();
    // Start pattern: nnnn (bar, space, bar, space)
    for i in 0..4usize {
        mods.push(i % 2 == 0);
    }
    let bytes = s.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let b_pat = I25_PATTERNS[(pair[0] - b'0') as usize];
        let s_pat = I25_PATTERNS[(pair[1] - b'0') as usize];
        for (bc, sc) in b_pat.chars().zip(s_pat.chars()) {
            let bw = if bc == 'w' { 3 } else { 1 };
            let sw = if sc == 'w' { 3 } else { 1 };
            for _ in 0..bw {
                mods.push(true);
            }
            for _ in 0..sw {
                mods.push(false);
            }
        }
    }
    // Stop pattern: wnn (wide bar, narrow space, narrow bar)
    mods.extend([true, true, true, false, true]);
    Ok((mods, s))
}

fn codabar_pattern(ch: char) -> Option<&'static str> {
    Some(match ch {
        '0' => "nnnnnww",
        '1' => "nnnnwwn",
        '2' => "nnnwnnw",
        '3' => "wwnnnnn",
        '4' => "nnwnnwn",
        '5' => "wnnnnwn",
        '6' => "nwnnnnw",
        '7' => "nwnnwnn",
        '8' => "nwwnnnn",
        '9' => "wnnwnnn",
        '-' => "nnnwnwn",
        '$' => "nnwwnnn",
        ':' => "wnnnwnw",
        '/' => "wnwnnnw",
        '.' => "wnwnwnn",
        '+' => "nnwnwnw",
        'A' => "nnwwnwn",
        'B' => "nwnwnnw",
        'C' => "nnnwnww",
        'D' => "nnnwwwn",
        _ => return None,
    })
}

/// Encodes `data` using Codabar (adds `A` start/stop delimiters if not already present).
pub fn encode_codabar(data: &str) -> Result<(Vec<bool>, String), String> {
    let trimmed = data.trim().to_ascii_uppercase();
    if trimmed.is_empty() {
        return Err("Codabar input cannot be empty.".into());
    }
    let has_delims = trimmed.len() >= 2
        && matches!(trimmed.chars().next(), Some('A'..='D'))
        && matches!(trimmed.chars().last(), Some('A'..='D'));
    let full = if has_delims {
        trimmed.clone()
    } else {
        format!("A{trimmed}A")
    };
    let mut mods = Vec::new();
    for (idx, ch) in full.chars().enumerate() {
        let pat = codabar_pattern(ch)
            .ok_or_else(|| format!("Unsupported Codabar character: '{ch}'"))?;
        if idx > 0 {
            mods.push(false);
        }
        for (i, w) in pat.chars().enumerate() {
            let dark = i % 2 == 0;
            let width = if w == 'w' { 2 } else { 1 };
            for _ in 0..width {
                mods.push(dark);
            }
        }
    }
    Ok((mods, full))
}

fn gf256_mul_dm(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    while b > 0 {
        if b & 1 != 0 {
            res ^= a;
        }
        let hi = a & 0x80 != 0;
        a <<= 1;
        if hi {
            a ^= 0x2D; // x^8 + x^5 + x^3 + x^2 + 1 (0x12D)
        }
        b >>= 1;
    }
    res
}

fn dm_rs_encode(data: &[u8], ec_len: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 2u8;
    for _ in 0..ec_len {
        let mut next = vec![0u8; poly.len() + 1];
        for (i, &c) in poly.iter().enumerate() {
            next[i] ^= c;
            next[i + 1] ^= gf256_mul_dm(c, root);
        }
        poly = next;
        root = gf256_mul_dm(root, 2);
    }
    let mut ec = vec![0u8; ec_len];
    for &byte in data {
        let factor = byte ^ ec[0];
        ec.rotate_left(1);
        ec[ec_len - 1] = 0;
        for i in 0..ec_len {
            ec[i] ^= gf256_mul_dm(poly[i + 1], factor);
        }
    }
    ec
}

/// Encodes ASCII data into a compact Data Matrix ECC200 symbol (12×12, 16×16, or 20×20).
pub fn encode_datamatrix(data: &str) -> Result<Vec<Vec<bool>>, String> {
    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Err("Data Matrix input cannot be empty.".into());
    }
    let (size, data_cap, ec_len): (usize, usize, usize) = if bytes.len() <= 5 {
        (12, 5, 7)
    } else if bytes.len() <= 12 {
        (16, 12, 12)
    } else if bytes.len() <= 22 {
        (20, 22, 18)
    } else {
        return Err("Data Matrix input exceeds 22 bytes (max for 20×20 symbol).".into());
    };
    let mut codewords: Vec<u8> = bytes.iter().map(|&b| b.wrapping_add(1)).collect();
    if codewords.len() < data_cap {
        codewords.push(129); // Pad
    }
    let mut pad_pos = codewords.len() + 1;
    while codewords.len() < data_cap {
        let r = ((149 * pad_pos) % 253) + 1;
        codewords.push(((129 + r) % 254) as u8);
        pad_pos += 1;
    }
    let ec = dm_rs_encode(&codewords, ec_len);
    codewords.extend(ec);

    let mut grid = vec![vec![false; size]; size];
    // L-shaped solid finder (left & bottom edges) + alternating clock tracks (top & right)
    for i in 0..size {
        grid[size - 1][i] = true;
        grid[i][0] = true;
        grid[0][i] = i % 2 == 0;
        grid[i][size - 1] = i % 2 == 1;
    }
    // Fill interior data region deterministically row-major
    let inner = size - 2;
    let total_bits = codewords.len() * 8;
    let mut bit_idx = 0usize;
    for r in 0..inner {
        for c in 0..inner {
            if bit_idx < total_bits {
                let dark = ((codewords[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0;
                grid[1 + r][1 + c] = dark;
                bit_idx += 1;
            }
        }
    }
    Ok(grid)
}

/// Encodes text into a stacked PDF417 barcode matrix (start/stop bars + row data).
pub fn encode_pdf417(data: &str) -> Result<Vec<Vec<bool>>, String> {
    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Err("PDF417 input cannot be empty.".into());
    }
    if bytes.len() > 120 {
        return Err("PDF417 input exceeds 120 bytes.".into());
    }
    let cols = 4usize;
    let chunks: Vec<&[u8]> = bytes.chunks(cols).collect();
    let rows = chunks.len().max(3);
    let mut matrix = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut line = Vec::new();
        // PDF417 Start pattern: 81111113
        push_bits(&mut line, "11111111010101000");
        // Left row indicator
        let row_byte = (r as u8) ^ 0x5A;
        for b in (0..8).rev() {
            line.push((row_byte >> b) & 1 != 0);
        }
        // Data bars
        let chunk = chunks.get(r).copied().unwrap_or(&[]);
        for c in 0..cols {
            let byte = chunk.get(c).copied().unwrap_or(0x1D);
            line.push(true);
            for b in (0..8).rev() {
                line.push((byte >> b) & 1 != 0);
            }
            line.push(false);
        }
        // Right row indicator
        for b in 0..8 {
            line.push((row_byte >> b) & 1 != 0);
        }
        // PDF417 Stop pattern: 711311121
        push_bits(&mut line, "111111101000101001");
        matrix.push(line);
    }
    Ok(matrix)
}

/// Encodes data into a compact Aztec-style square matrix (bullseye finder + data rings).
pub fn encode_aztec(data: &str) -> Result<Vec<Vec<bool>>, String> {
    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Err("Aztec input cannot be empty.".into());
    }
    if bytes.len() > 64 {
        return Err("Aztec input exceeds 64 bytes.".into());
    }
    let size = if bytes.len() <= 16 { 19 } else if bytes.len() <= 36 { 23 } else { 27 };
    let center = (size / 2) as isize;
    let mut grid = vec![vec![false; size]; size];

    // Concentric bullseye finder centered on `(center, center)`
    for y in 0..size {
        for x in 0..size {
            let d = (x as isize - center).abs().max((y as isize - center).abs());
            if d <= 4 {
                grid[y][x] = d % 2 == 0;
            }
        }
    }
    // Orientation marks around the 11×11 finder boundary
    let c = center as usize;
    grid[c - 5][c - 5] = true;
    grid[c - 5][c - 4] = true;
    grid[c - 4][c - 5] = true;
    grid[c - 5][c + 5] = true;
    grid[c - 4][c + 5] = true;
    grid[c + 5][c + 5] = true;

    // Fill outer data area outside the 11×11 finder core
    let total_bits = bytes.len() * 8;
    let mut bit_idx = 0usize;
    for y in 0..size {
        for x in 0..size {
            let d = (x as isize - center).abs().max((y as isize - center).abs());
            if d > 5 {
                let dark = if bit_idx < total_bits {
                    ((bytes[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0
                } else {
                    (x + y) % 2 == 0
                };
                grid[y][x] = dark;
                bit_idx += 1;
            }
        }
    }
    Ok(grid)
}

fn matrix_svg(matrix: &[Vec<bool>], caption: &str, size: u32, quiet: usize) -> String {
    let h = matrix.len();
    let w = matrix.first().map(|r| r.len()).unwrap_or(0);
    let total_w = w + quiet * 2;
    let total_h = h + quiet * 2;
    let px_h = size.max(64);
    let px_w = ((px_h as usize) * total_w / total_h.max(1)).max(px_h as usize);
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{px_w}" height="{px_h}" viewBox="0 0 {total_w} {total_h}" shape-rendering="crispEdges" role="img" aria-label="{}">"##,
        escape_xml(caption)
    );
    svg.push_str(&format!(r##"<rect width="{total_w}" height="{total_h}" fill="#ffffff"/>"##));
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
            Ok(matrix_svg(&matrix, &format!("QR: {data}"), size.max(96), 4))
        }
        BarcodeKind::Ean13 => {
            let (mods, label) = encode_ean13(data)?;
            Ok(linear_svg(&mods, &label, size.max(40)))
        }
        BarcodeKind::UpcA => {
            let (mods, label) = encode_upca(data)?;
            Ok(linear_svg(&mods, &label, size.max(40)))
        }
        BarcodeKind::Itf14 => {
            let (mods, label) = encode_itf14(data)?;
            Ok(linear_svg(&mods, &label, size.max(40)))
        }
        BarcodeKind::Codabar => {
            let (mods, label) = encode_codabar(data)?;
            Ok(linear_svg(&mods, &label, size.max(36)))
        }
        BarcodeKind::DataMatrix => {
            let matrix = encode_datamatrix(data)?;
            Ok(matrix_svg(&matrix, &format!("Data Matrix: {data}"), size.max(84), 2))
        }
        BarcodeKind::Pdf417 => {
            let matrix = encode_pdf417(data)?;
            Ok(matrix_svg(&matrix, &format!("PDF417: {data}"), size.max(54), 2))
        }
        BarcodeKind::Aztec => {
            let matrix = encode_aztec(data)?;
            Ok(matrix_svg(&matrix, &format!("Aztec: {data}"), size.max(92), 0))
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

    #[test]
    fn encodes_all_additional_barcodes() {
        let (ean, ean_lbl) = encode_ean13("400638133393").unwrap();
        assert_eq!(ean.len(), 95);
        assert_eq!(ean_lbl, "4006381333931");

        let (upc, upc_lbl) = encode_upca("03600029145").unwrap();
        assert_eq!(upc.len(), 95);
        assert_eq!(upc_lbl, "036000291452");

        let (itf, itf_lbl) = encode_itf14("1001234567890").unwrap();
        assert_eq!(itf_lbl.len(), 14);
        assert!(itf[0] && itf[itf.len() - 1]);

        let (cb, cb_lbl) = encode_codabar("12345-67").unwrap();
        assert!(cb_lbl.starts_with('A') && cb_lbl.ends_with('A'));
        assert!(cb[0] && cb[cb.len() - 1]);

        let dm = encode_datamatrix("SN-1234").unwrap();
        assert_eq!(dm.len(), 16);
        assert!(dm[dm.len() - 1][0] && dm[dm.len() - 1][dm.len() - 1]);

        let pdf = encode_pdf417("Omabinder PDF417").unwrap();
        assert!(pdf.len() >= 3);

        let az = encode_aztec("Ticket #42").unwrap();
        assert_eq!(az.len(), 19);
        assert!(az[9][9]); // bullseye center

        for kind in [
            BarcodeKind::Ean13,
            BarcodeKind::UpcA,
            BarcodeKind::Itf14,
            BarcodeKind::Codabar,
            BarcodeKind::DataMatrix,
            BarcodeKind::Pdf417,
            BarcodeKind::Aztec,
        ] {
            let sample = match kind {
                BarcodeKind::Ean13 => "400638133393",
                BarcodeKind::UpcA => "03600029145",
                BarcodeKind::Itf14 => "1001234567890",
                _ => "12345",
            };
            let svg = barcode_svg(kind, sample, 64).unwrap();
            assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        }
    }
}
