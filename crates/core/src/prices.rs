//! Automatic investment prices. The host fetches the URLs; this module builds them and
//! parses the answers. Only ticker symbols are sent, never quantities or balances.
//!
//! * Stocks, ETFs and funds: Stooq's free CSV quotes (no API key).
//! * Crypto: CoinGecko's free simple-price API (no API key).

use crate::ledger::Ledger;
use crate::model::*;
use serde_json::Value;

pub const CRYPTO: &[(&str, &str)] = &[
    ("BTC", "bitcoin"),
    ("ETH", "ethereum"),
    ("SOL", "solana"),
    ("ADA", "cardano"),
    ("XRP", "ripple"),
    ("DOGE", "dogecoin"),
    ("LTC", "litecoin"),
    ("DOT", "polkadot"),
    ("AVAX", "avalanche-2"),
    ("LINK", "chainlink"),
    ("USDC", "usd-coin"),
    ("USDT", "tether"),
    ("MATIC", "matic-network"),
    ("XLM", "stellar"),
    ("ATOM", "cosmos"),
];

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct QuoteRequest {
    pub url: String,
    pub provider: String,
}

fn crypto_id(sym: &str) -> Option<&'static str> {
    CRYPTO.iter().find(|(s, _)| s.eq_ignore_ascii_case(sym)).map(|(_, id)| *id)
}

/// Symbols that need prices, de-duplicated. Holdings synced from SimpleFIN already carry
/// the broker's market value, so they're skipped.
pub fn symbols(l: &Ledger) -> Vec<(String, String)> {
    let synced: std::collections::HashSet<String> = l.accounts().into_iter().filter(|a| a.source == "simplefin").map(|a| a.id).collect();
    let mut v: Vec<(String, String)> = l
        .list::<Holding>(HOLDING)
        .into_iter()
        .filter(|h| !h.symbol.is_empty() && !synced.contains(&h.account) && h.class != "cash")
        .map(|h| (h.symbol.to_uppercase(), h.class))
        .collect();
    v.sort();
    v.dedup();
    v
}

pub fn requests(l: &Ledger) -> Vec<QuoteRequest> {
    let syms = symbols(l);
    let mut out = Vec::new();
    let crypto: Vec<&str> =
        syms.iter().filter(|(s, c)| c == "crypto" || (crypto_id(s).is_some() && c != "stock" && c != "etf")).filter_map(|(s, _)| crypto_id(s)).collect();
    if !crypto.is_empty() {
        out.push(QuoteRequest {
            url: format!("https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd", crypto.join(",")),
            provider: "coingecko".into(),
        });
    }
    let stocks: Vec<String> = syms
        .iter()
        .filter(|(s, c)| c != "crypto" && crypto_id(s).is_none_or(|_| c == "stock" || c == "etf"))
        .map(|(s, _)| if s.contains('.') { s.to_lowercase() } else { format!("{}.us", s.to_lowercase()) })
        .collect();
    for chunk in stocks.chunks(40) {
        out.push(QuoteRequest { url: format!("https://stooq.com/q/l/?s={}&f=sd2c&h&e=csv", chunk.join("+")), provider: "stooq".into() });
    }
    out
}

/// Parse a provider response into (SYMBOL, price, date).
pub fn parse(provider: &str, body: &str) -> Vec<(String, f64, String)> {
    match provider {
        "coingecko" => {
            let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
            CRYPTO.iter().filter_map(|(sym, id)| Some((sym.to_string(), v.get(id)?.get("usd")?.as_f64()?, String::new()))).collect()
        }
        _ => crate::import::csv_rows(body)
            .into_iter()
            .skip(1)
            .filter_map(|r| {
                let sym = r.first()?.trim().to_uppercase();
                let sym = sym.strip_suffix(".US").unwrap_or(&sym).to_string();
                let price: f64 = r.get(2)?.trim().parse().ok()?;
                Some((sym, price, r.get(1).cloned().unwrap_or_default()))
            })
            .collect(),
    }
}

/// Write fetched prices into matching holdings. Returns how many holdings changed.
pub fn apply(l: &mut Ledger, now_ms: u64, quotes: &[(String, f64, String)]) -> usize {
    let today = crate::date::from_unix_ms(now_ms);
    let mut n = 0;
    for h in l.list::<Holding>(HOLDING) {
        if let Some((_, p, d)) = quotes.iter().find(|(s, _, _)| s.eq_ignore_ascii_case(&h.symbol)) {
            if *p > 0.0 && (h.price - p).abs() > f64::EPSILON {
                let mut m = serde_json::Map::new();
                m.insert("price".into(), Value::from(*p));
                m.insert("price_date".into(), Value::from(if d.len() == 10 { d.clone() } else { today.clone() }));
                l.patch(now_ms, HOLDING, &h.id, &m);
                n += 1;
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_and_parses() {
        let mut l = Ledger::new(1);
        for (s, c) in [("VTI", "etf"), ("BTC", "crypto"), ("AAPL", "stock")] {
            l.put(
                1,
                HOLDING,
                s,
                &Holding { id: s.into(), account: "a".into(), symbol: s.into(), quantity: 2.0, price: 1.0, class: c.into(), ..Default::default() },
            );
        }
        let r = requests(&l);
        assert_eq!(r.len(), 2);
        assert!(r[0].url.contains("ids=bitcoin"));
        assert!(r[1].url.contains("aapl.us+vti.us"));
        let q = parse("stooq", "Symbol,Date,Close\nAAPL.US,2026-11-27,231.5\nVTI.US,2026-11-27,290.1\n");
        let q2 = parse("coingecko", r#"{"bitcoin":{"usd":91000.5}}"#);
        assert_eq!(apply(&mut l, 1000, &[q, q2].concat()), 3);
        assert_eq!(l.get::<Holding>(HOLDING, "AAPL").unwrap().value_minor(), 46_300);
    }
}
