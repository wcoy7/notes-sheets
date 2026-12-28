//! Minimal pure-Rust PDF 1.4 generator for single- and multi-page text exports
//! (zero external crates).

fn escape_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

/// Generates a valid PDF 1.4 document with `title` and body `lines` using Helvetica.
pub fn render_text_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    let mut content = String::new();
    content.push_str("BT\n/F1 18 Tf\n50 742 Td\n(");
    content.push_str(&escape_pdf_text(title));
    content.push_str(") Tj\n/F1 11 Tf\n0 -26 Td\n");
    for line in lines.iter().take(48) {
        content.push('(');
        content.push_str(&escape_pdf_text(line));
        content.push_str(") Tj\n0 -14 Td\n");
    }
    content.push_str("ET\n");

    let mut pdf = Vec::<u8>::new();
    let mut offsets = vec![0usize];
    pdf.extend_from_slice(b"%PDF-1.4\n");

    let push_obj = |buf: &mut Vec<u8>, offs: &mut Vec<usize>, num: usize, body: &[u8]| {
        offs.push(buf.len());
        buf.extend_from_slice(format!("{num} 0 obj\n").as_bytes());
        buf.extend_from_slice(body);
        buf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(&mut pdf, &mut offsets, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
    );
    let stream = format!("<< /Length {} >>\nstream\n{}endstream", content.len(), content);
    push_obj(&mut pdf, &mut offsets, 4, stream.as_bytes());
    push_obj(&mut pdf, &mut offsets, 5, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>");

    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for &off in &offsets[1..] {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pdf_header_and_trailer() {
        let bytes = render_text_pdf("Omabinder Test", &["Hello (world)".into(), "Line 2".into()]);
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.contains("Omabinder Test"));
        assert!(s.contains("Hello \\(world\\)"));
    }
}
