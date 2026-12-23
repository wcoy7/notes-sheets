use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QfxTransaction {
    pub date: String,
    pub trn_type: String,
    pub amount: f64,
    pub fitid: String,
    pub check_num: String,
    pub payee: String,
    pub memo: String,
}

#[derive(Clone, Debug, Default)]
pub struct QfxStatement {
    pub transactions: Vec<QfxTransaction>,
    pub ledger_balance: Option<f64>,
}

/// Parse both OFX 1.x SGML (unclosed tags) and OFX 2.x XML (closed tags) `.qfx` / `.ofx` files.
pub fn parse_qfx(input: &str) -> QfxStatement {
    let mut stmt = QfxStatement::default();

    if let Some(bal_str) = extract_tag_value(input, "BALAMT") {
        if let Ok(bal) = bal_str.replace(',', "").parse::<f64>() {
            if bal.is_finite() {
                stmt.ledger_balance = Some(bal);
            }
        }
    }

    let upper = input.to_ascii_uppercase();
    let mut search_from = 0;

    while let Some(rel_start) = upper[search_from..].find("<STMTTRN>") {
        let start = search_from + rel_start + "<STMTTRN>".len();
        let next_open = upper[start..].find("<STMTTRN>");
        let next_close = upper[start..].find("</STMTTRN>");
        let end = match (next_open, next_close) {
            (Some(o), Some(c)) => start + o.min(c),
            (Some(o), None) => start + o,
            (None, Some(c)) => start + c,
            (None, None) => input.len(),
        };
        let block = &input[start..end];

        let raw_date = extract_tag_value(block, "DTPOSTED").unwrap_or_default();
        let date = format_ofx_date(&raw_date);
        let trn_type = extract_tag_value(block, "TRNTYPE").unwrap_or_default();
        let amount = extract_tag_value(block, "TRNAMT")
            .and_then(|s| s.replace(',', "").trim().parse::<f64>().ok())
            .unwrap_or(0.0);
        let fitid = extract_tag_value(block, "FITID").unwrap_or_default();
        let check_num = extract_tag_value(block, "CHECKNUM").unwrap_or_default();
        let payee_raw = extract_tag_value(block, "NAME").unwrap_or_default();
        let memo_raw = extract_tag_value(block, "MEMO").unwrap_or_default();

        let payee = if payee_raw.is_empty() {
            memo_raw.clone()
        } else {
            payee_raw
        };

        if !date.is_empty() || !payee.is_empty() || amount != 0.0 {
            stmt.transactions.push(QfxTransaction {
                date,
                trn_type,
                amount,
                fitid,
                check_num,
                payee,
                memo: memo_raw,
            });
        }

        search_from = end;
        if search_from >= input.len() {
            break;
        }
    }

    // Sort chronologically ascending so running balance flows forward naturally
    stmt.transactions.sort_by(|a, b| a.date.cmp(&b.date));
    stmt
}

fn extract_tag_value(block: &str, tag: &str) -> Option<String> {
    let needle = format!("<{}>", tag.to_ascii_uppercase());
    let upper = block.to_ascii_uppercase();
    let idx = upper.find(&needle)?;
    let val_start = idx + needle.len();
    let rest = &block[val_start..];
    let end = rest
        .find(|c| c == '<' || c == '\r' || c == '\n')
        .unwrap_or(rest.len());
    let decoded = decode_xml_entities(rest[..end].trim());
    Some(decoded)
}

fn decode_xml_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

fn format_ofx_date(raw: &str) -> String {
    let digits: String = raw.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 8 {
        format!("{}-{}-{}", &digits[0..4], &digits[4..6], &digits[6..8])
    } else {
        raw.trim().to_string()
    }
}

/// Lightweight heuristic categorizer for imported bank transactions.
pub fn guess_category(payee: &str, amount: f64) -> (&'static str, u32) {
    if amount > 0.0 {
        let p = payee.to_lowercase();
        if p.contains("transfer") || p.contains("xfer") {
            return ("Transfer", 0xECE7FB);
        }
        return ("Income", 0xD9F0DC);
    }
    let p = payee.to_lowercase();
    if p.contains("rent") || p.contains("mortgage") || p.contains("landlord") || p.contains("hoa") {
        ("Housing", 0xDCE7FA)
    } else if p.contains("trader")
        || p.contains("whole foods")
        || p.contains("grocery")
        || p.contains("market")
        || p.contains("safeway")
        || p.contains("kroger")
        || p.contains("aldi")
        || p.contains("costco")
    {
        ("Groceries", 0xD9F0DC)
    } else if p.contains("electric")
        || p.contains("water")
        || p.contains("gas")
        || p.contains("pg&e")
        || p.contains("comcast")
        || p.contains("verizon")
        || p.contains("at&t")
        || p.contains("utility")
        || p.contains("internet")
    {
        ("Utilities", 0xECE7FB)
    } else if p.contains("coffee")
        || p.contains("cafe")
        || p.contains("starbucks")
        || p.contains("restaurant")
        || p.contains("bistro")
        || p.contains("pizza")
        || p.contains("dining")
        || p.contains("uber eats")
        || p.contains("doordash")
    {
        ("Dining", 0xFDF2C6)
    } else if p.contains("transfer") || p.contains("xfer") || p.contains("savings") {
        ("Transfer", 0xDCF2F0)
    } else {
        ("General", 0xF1F3F1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sgml_qfx() {
        let sample = r#"
OFXHEADER:100
<OFX>
<BANKMSGSRSV1>
<STMTTRNRS>
<STMTRS>
<BANKTRANLIST>
<STMTTRN>
<TRNTYPE>DEBIT
<DTPOSTED>20261218120000
<TRNAMT>-84.50
<FITID>2026121801
<NAME>Trader Joe&apos;s
<MEMO>Groceries
<STMTTRN>
<TRNTYPE>CREDIT
<DTPOSTED>20261215
<TRNAMT>2450.00
<FITID>2026121501
<NAME>Direct Deposit - Payroll
</BANKTRANLIST>
<LEDGERBAL>
<BALAMT>4820.15
</LEDGERBAL>
</STMTRS>
</STMTTRNRS>
</BANKMSGSRSV1>
</OFX>
"#;
        let stmt = parse_qfx(sample);
        assert_eq!(stmt.ledger_balance, Some(4820.15));
        assert_eq!(stmt.transactions.len(), 2);
        // Sorted chronologically
        assert_eq!(stmt.transactions[0].date, "2026-12-15");
        assert_eq!(stmt.transactions[0].amount, 2450.0);
        assert_eq!(stmt.transactions[1].date, "2026-12-18");
        assert_eq!(stmt.transactions[1].payee, "Trader Joe's");
        assert_eq!(stmt.transactions[1].amount, -84.50);
    }

    #[test]
    fn parses_xml_ofx_with_checknum() {
        let sample = r#"
<?xml version="1.0" encoding="UTF-8"?>
<OFX>
  <STMTTRN>
    <TRNTYPE>CHECK</TRNTYPE>
    <DTPOSTED>20261201</DTPOSTED>
    <TRNAMT>-1850.00</TRNAMT>
    <FITID>CHK1042</FITID>
    <CHECKNUM>1042</CHECKNUM>
    <NAME>Oakwood Apartments &amp; Mgmt</NAME>
  </STMTTRN>
</OFX>
"#;
        let stmt = parse_qfx(sample);
        assert_eq!(stmt.transactions.len(), 1);
        assert_eq!(stmt.transactions[0].check_num, "1042");
        assert_eq!(stmt.transactions[0].payee, "Oakwood Apartments & Mgmt");
        assert_eq!(guess_category("Trader Joe's", -84.5).0, "Groceries");
        assert_eq!(guess_category("Payroll", 2450.0).0, "Income");
    }
}
