//! Import bank statements: CSV (any bank, columns auto-detected), OFX/QFX and QIF.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Imported {
    pub date: String,
    pub amount: i64,
    pub payee: String,
    pub memo: String,
    pub external_id: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportOptions {
    /// Dates like 03/04/2026 mean 3 April instead of March 4.
    pub day_first: bool,
    /// The file lists spending as positive numbers.
    pub negate: bool,
}

#[derive(Debug, PartialEq)]
pub enum Format {
    Csv,
    Ofx,
    Qif,
}

pub fn detect(text: &str) -> Format {
    let head: String = text.chars().take(2000).collect::<String>().to_uppercase();
    if head.contains("<OFX") || head.contains("OFXHEADER") {
        Format::Ofx
    } else if head.trim_start().starts_with("!TYPE") || head.contains("\n^") {
        Format::Qif
    } else {
        Format::Csv
    }
}

pub fn parse_any(text: &str, opts: &ImportOptions) -> Result<Vec<Imported>, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = match detect(text) {
        Format::Ofx => parse_ofx(text),
        Format::Qif => parse_qif(text, opts),
        Format::Csv => parse_csv(text, opts)?,
    };
    if opts.negate {
        for r in &mut rows {
            r.amount = -r.amount;
        }
    }
    fill_ids(&mut rows);
    Ok(rows)
}

/// Rows without a bank id get a stable content hash, so importing the same file twice
/// (or overlapping statements) never creates duplicates. Identical rows on the same day
/// are numbered so two real $5 coffees stay two transactions.
fn fill_ids(rows: &mut [Imported]) {
    use sha2::{Digest, Sha256};
    let mut seen = std::collections::HashMap::<String, u32>::new();
    for r in rows.iter_mut() {
        if !r.external_id.is_empty() {
            continue;
        }
        let base = format!("{}|{}|{}", r.date, r.amount, r.payee.to_lowercase());
        let n = seen.entry(base.clone()).or_insert(0);
        *n += 1;
        let h = Sha256::digest(format!("{base}|{n}").as_bytes());
        r.external_id = format!("h:{}", h.iter().take(10).map(|b| format!("{b:02x}")).collect::<String>());
    }
}

pub fn parse_amount(s: &str) -> Option<i64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let neg = t.starts_with('-') || (t.starts_with('(') && t.ends_with(')')) || t.ends_with("DR") || t.ends_with('-');
    let cleaned: String = t.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',').collect();
    // European decimals: "1.234,56"
    let cleaned = match (cleaned.rfind(','), cleaned.rfind('.')) {
        (Some(c), Some(d)) if c > d => cleaned.replace('.', "").replace(',', "."),
        (Some(c), None) if cleaned.len() - c == 3 => cleaned.replace(',', "."),
        _ => cleaned.replace(',', ""),
    };
    let v: f64 = cleaned.parse().ok()?;
    let minor = (v * 100.0).round() as i64;
    Some(if neg { -minor } else { minor })
}

pub fn parse_date(s: &str, day_first: bool) -> Option<String> {
    let s = s.trim().trim_matches('"');
    // YYYYMMDD (OFX)
    if s.len() >= 8 && s[..8].chars().all(|c| c.is_ascii_digit()) {
        return Some(format!("{}-{}-{}", &s[0..4], &s[4..6], &s[6..8]));
    }
    let parts: Vec<&str> = s.split(|c| c == '/' || c == '-' || c == '.' || c == ' ' || c == '\'').filter(|p| !p.is_empty()).collect();
    if parts.len() < 3 {
        return None;
    }
    let n: Vec<i64> = parts.iter().take(3).map(|p| p.parse().unwrap_or(-1)).collect();
    let (y, m, d) = if parts[0].len() == 4 {
        (n[0], n[1], n[2])
    } else if day_first {
        (n[2], n[1], n[0])
    } else {
        (n[2], n[0], n[1])
    };
    let y = if y < 100 { 2000 + y } else { y };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let delim = {
        let first = text.lines().find(|l| l.to_lowercase().contains("date")).or_else(|| text.lines().next()).unwrap_or("");
        [';', '\t', ','].into_iter().max_by_key(|d| first.matches(*d).count()).unwrap_or(',')
    };
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            c if c == delim && !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|f| !f.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

pub fn parse_csv(text: &str, opts: &ImportOptions) -> Result<Vec<Imported>, String> {
    let rows = csv_rows(text);
    // Some banks put a few lines of preamble before the header.
    let hi = rows
        .iter()
        .position(|r| r.iter().any(|c| c.to_lowercase().contains("date")))
        .ok_or("Couldn't find a header row with a date column")?;
    let header: Vec<String> = rows[hi].iter().map(|h| h.trim().to_lowercase()).collect();
    let find = |names: &[&str]| header.iter().position(|h| names.iter().any(|n| h == n)).or_else(|| header.iter().position(|h| names.iter().any(|n| h.contains(n))));
    let date = find(&["date", "posted date", "transaction date", "posting date", "booking date"]).ok_or("No date column")?;
    let amount = find(&["amount", "amount (usd)", "transaction amount", "value"]);
    let debit = find(&["debit", "withdrawal", "withdrawals", "money out", "paid out"]);
    let credit = find(&["credit", "deposit", "deposits", "money in", "paid in"]);
    let payee = find(&["description", "payee", "merchant", "name", "details", "narrative", "counterparty"]).ok_or("No description column")?;
    let memo = find(&["memo", "notes", "reference", "category"]).filter(|m| *m != payee);
    let id = find(&["transaction id", "reference number", "fitid", "id"]);
    if amount.is_none() && debit.is_none() && credit.is_none() {
        return Err("No amount, debit or credit column".into());
    }
    let get = |r: &Vec<String>, i: Option<usize>| i.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default();
    let mut out = Vec::new();
    for r in &rows[hi + 1..] {
        let Some(d) = parse_date(&get(r, Some(date)), opts.day_first) else { continue };
        let amt = match amount.and_then(|i| parse_amount(r.get(i)?)) {
            Some(a) => a,
            None => {
                let dr = debit.and_then(|i| parse_amount(r.get(i)?)).map(|v| -v.abs()).unwrap_or(0);
                let cr = credit.and_then(|i| parse_amount(r.get(i)?)).map(|v| v.abs()).unwrap_or(0);
                if dr == 0 && cr == 0 {
                    continue;
                }
                dr + cr
            }
        };
        out.push(Imported { date: d, amount: amt, payee: get(r, Some(payee)), memo: get(r, memo), external_id: get(r, id) });
    }
    Ok(out)
}

fn ofx_tag<'a>(block: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let start = block.find(&open)? + open.len();
    let rest = &block[start..];
    let end = rest.find('<').unwrap_or(rest.len());
    Some(rest[..end].trim())
}

pub fn parse_ofx(text: &str) -> Vec<Imported> {
    let upper = text.to_string();
    upper
        .split("<STMTTRN>")
        .skip(1)
        .filter_map(|b| {
            let b = b.split("</STMTTRN>").next()?;
            let date = parse_date(ofx_tag(b, "DTPOSTED")?, false)?;
            let amount = parse_amount(ofx_tag(b, "TRNAMT")?)?;
            let payee = ofx_tag(b, "NAME").or_else(|| ofx_tag(b, "PAYEE")).unwrap_or("").to_string();
            Some(Imported {
                date,
                amount,
                payee,
                memo: ofx_tag(b, "MEMO").unwrap_or("").to_string(),
                external_id: ofx_tag(b, "FITID").map(|f| format!("ofx:{f}")).unwrap_or_default(),
            })
        })
        .collect()
}

pub fn parse_qif(text: &str, opts: &ImportOptions) -> Vec<Imported> {
    let mut out = Vec::new();
    let mut cur = Imported::default();
    let mut has = false;
    for line in text.lines() {
        let line = line.trim_end();
        let (k, v) = line.split_at(line.len().min(1));
        match k {
            "D" => {
                cur.date = parse_date(&v.replace('\'', "/"), opts.day_first).unwrap_or_default();
                has = true;
            }
            "T" | "U" => cur.amount = parse_amount(v).unwrap_or(0),
            "P" => cur.payee = v.to_string(),
            "M" => cur.memo = v.to_string(),
            "N" => cur.external_id = if v.is_empty() { String::new() } else { format!("qif:{v}") },
            "^" => {
                if has && !cur.date.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                cur = Imported::default();
                has = false;
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_with_debit_credit_and_preamble() {
        let csv = "Account: ****1234\n\nTransaction Date,Description,Debit,Credit\n11/02/2026,\"STARBUCKS, #12\",4.50,\n11/03/2026,PAYROLL ACME,,\"2,500.00\"\n";
        let r = parse_any(csv, &ImportOptions::default()).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].amount, -450);
        assert_eq!(r[0].payee, "STARBUCKS, #12");
        assert_eq!(r[1].amount, 250_000);
        assert_eq!(r[1].date, "2026-11-03");
        assert!(r[0].external_id.starts_with("h:"));
    }

    #[test]
    fn duplicate_rows_get_distinct_ids_but_reimport_is_stable() {
        let csv = "Date,Description,Amount\n2026-11-02,Coffee,-5.00\n2026-11-02,Coffee,-5.00\n";
        let a = parse_any(csv, &ImportOptions::default()).unwrap();
        let b = parse_any(csv, &ImportOptions::default()).unwrap();
        assert_ne!(a[0].external_id, a[1].external_id);
        assert_eq!(a, b);
    }

    #[test]
    fn ofx_and_qif() {
        let ofx = "OFXHEADER:100\n<OFX><BANKTRANLIST><STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261105120000<TRNAMT>-23.10<FITID>abc1<NAME>SHELL OIL 123</STMTTRN></BANKTRANLIST></OFX>";
        let r = parse_any(ofx, &ImportOptions::default()).unwrap();
        assert_eq!(r[0], Imported { date: "2026-11-05".into(), amount: -2310, payee: "SHELL OIL 123".into(), memo: "".into(), external_id: "ofx:abc1".into() });
        let qif = "!Type:Bank\nD11/06'26\nT-1,200.00\nPRent\n^\n";
        let r = parse_any(qif, &ImportOptions::default()).unwrap();
        assert_eq!(r[0].date, "2026-11-06");
        assert_eq!(r[0].amount, -120_000);
    }

    #[test]
    fn amounts() {
        assert_eq!(parse_amount("$1,234.56"), Some(123_456));
        assert_eq!(parse_amount("(12.00)"), Some(-1200));
        assert_eq!(parse_amount("1.234,56"), Some(123_456));
        assert_eq!(parse_amount("-0,99"), Some(-99));
        assert_eq!(parse_date("03/04/2026", true).unwrap(), "2026-04-03");
    }
}
