//! SnapTrade: read-only brokerage sync (Robinhood, Fidelity, Schwab, Vanguard and others).
//!
//! Uses a SnapTrade *Personal* API key, which is free for your own accounts. You create it
//! in the SnapTrade dashboard and paste the client id and consumer key here; both stay in
//! the encrypted vault. Like SimpleFIN, the host platform does the HTTP calls: the core
//! signs each request ([`sign`]) and merges the responses ([`apply`]).
//!
//! Signing (docs.snaptrade.com/docs/request-signatures): add `clientId` and `timestamp` to
//! the query, HMAC-SHA256 the canonical JSON `{"content":…,"path":…,"query":…}` with the
//! consumer key, base64 it, send it as the `Signature` header.

use crate::ledger::{new_id, Ledger};
use crate::model::*;
use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const BASE: &str = "https://api.snaptrade.com";

pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(k.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>());
    inner.update(msg);
    let ih = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(k.iter().map(|b| b ^ 0x5c).collect::<Vec<u8>>());
    outer.update(ih);
    outer.finalize().into()
}

/// Canonical JSON: keys sorted at every level, no whitespace.
fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys.iter().map(|k| format!("{}:{}", serde_json::to_string(k).unwrap_or_default(), canonical(&m[*k]))).collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

#[derive(Debug, PartialEq)]
pub struct Signed {
    pub method: String,
    pub url: String,
    pub signature: String,
    pub body: Option<String>,
}

/// Paths the app is allowed to call. Read-only, plus the connection portal link.
fn allowed(method: &str, path: &str) -> bool {
    match method {
        "GET" => {
            path == "/api/v1/accounts"
                || path
                    .strip_prefix("/api/v1/accounts/")
                    .and_then(|r| r.strip_suffix("/holdings"))
                    .is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        }
        "POST" => path == "/api/v1/snapTrade/login",
        _ => false,
    }
}

pub fn sign(client_id: &str, consumer_key: &str, method: &str, path: &str, body: Option<&Value>, now_s: u64) -> Result<Signed, String> {
    if client_id.is_empty() || consumer_key.is_empty() {
        return Err("SnapTrade isn't connected".into());
    }
    if !allowed(method, path) {
        return Err("That SnapTrade request isn't allowed".into());
    }
    let enc: String = client_id.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).collect();
    let query = format!("clientId={enc}&timestamp={now_s}");
    let content = match body {
        None => Value::Null,
        Some(b) if b.as_object().is_some_and(|o| o.is_empty()) => Value::Null,
        Some(b) => b.clone(),
    };
    let msg = canonical(&json!({"content": content, "path": path, "query": query}));
    let sig = base64::engine::general_purpose::STANDARD.encode(hmac_sha256(consumer_key.as_bytes(), msg.as_bytes()));
    Ok(Signed { method: method.into(), url: format!("{BASE}{path}?{query}"), signature: sig, body: body.map(canonical) })
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn minor(v: &Value) -> i64 {
    (num(v) * 100.0).round() as i64
}

fn str_at<'a>(v: &'a Value, paths: &[&[&str]]) -> &'a str {
    for p in paths {
        let mut cur = v;
        for k in *p {
            cur = &cur[*k];
        }
        if let Some(s) = cur.as_str().filter(|s| !s.is_empty()) {
            return s;
        }
    }
    ""
}

fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().or_else(|| v["results"].as_array().cloned()).unwrap_or_default()
}

fn kind_for(a: &Value) -> &'static str {
    let t = format!("{} {} {}", str_at(a, &[&["meta", "type"], &["raw_type"]]), str_at(a, &[&["name"]]), str_at(a, &[&["meta", "institution_name"]]))
        .to_lowercase();
    if ["ira", "401", "403", "roth", "rrsp", "tfsa", "hsa", "retirement", "pension", "sep"].iter().any(|k| t.contains(k)) {
        "retirement"
    } else if t.contains("crypto") {
        "crypto"
    } else {
        "investment"
    }
}

fn link_for(inst: &str) -> String {
    let i = inst.to_lowercase();
    ["robinhood", "fidelity", "schwab", "vanguard", "etrade", "webull", "ibkr"]
        .into_iter()
        .find(|k| i.replace(['*', ' ', '-'], "").contains(k) || (*k == "ibkr" && i.contains("interactive")))
        .unwrap_or("")
        .to_string()
}

#[derive(Debug, Default, serde::Serialize)]
pub struct SyncResult {
    pub accounts: u32,
    pub holdings: u32,
    pub removed: u32,
}

/// Merge `GET /accounts` and each account's `GET /accounts/{id}/holdings` into the ledger.
/// `holdings` maps SnapTrade account ids to response bodies.
pub fn apply(l: &mut Ledger, now_ms: u64, accounts_body: &str, holdings: &serde_json::Map<String, Value>) -> Result<SyncResult, String> {
    let accounts: Value = serde_json::from_str(accounts_body).map_err(|e| format!("SnapTrade sent an unexpected response: {e}"))?;
    let today = crate::date::from_unix_ms(now_ms);
    let existing = l.accounts();
    let mut res = SyncResult::default();
    for a in list(&accounts) {
        let sid = str_at(&a, &[&["id"]]).to_string();
        if sid.is_empty() {
            continue;
        }
        let ext = format!("st:{sid}");
        let inst = str_at(&a, &[&["institution_name"], &["brokerage_authorization", "brokerage", "name"], &["meta", "institution_name"]]).to_string();
        let total = minor(&a["balance"]["total"]["amount"]);
        let currency = str_at(&a, &[&["balance", "total", "currency"]]).to_string();
        let h: Value = holdings.get(&sid).and_then(|b| b.as_str()).and_then(|b| serde_json::from_str(b).ok()).unwrap_or(Value::Null);
        let positions = if h["positions"].is_array() { list(&h["positions"]) } else { list(&h) };
        let cash: i64 = h["balances"].as_array().map(|b| b.iter().map(|x| minor(&x["cash"])).sum()).unwrap_or(0);
        let h_total = minor(&h["total_value"]["value"]);
        let has_positions = !positions.is_empty();
        // With positions, the account's own balance is the cash; holdings carry the rest.
        let balance = if has_positions {
            cash
        } else if h_total != 0 {
            h_total
        } else {
            total
        };
        let id = match existing.iter().find(|x| x.external_id == ext) {
            Some(x) => {
                let mut p = serde_json::Map::new();
                p.insert("balance".into(), json!(balance));
                p.insert("balance_date".into(), json!(today));
                l.patch(now_ms, ACCOUNT, &x.id, &p);
                x.id.clone()
            }
            None => {
                let name = str_at(&a, &[&["name"]]);
                let acct = Account {
                    id: new_id(),
                    name: if inst.is_empty() || name.to_lowercase().contains(&inst.to_lowercase()) { name.to_string() } else { format!("{inst} {name}") },
                    kind: kind_for(&a).into(),
                    currency: if currency.len() == 3 { currency.clone() } else { "USD".into() },
                    balance,
                    balance_date: today.clone(),
                    institution: inst.clone(),
                    link: link_for(&inst),
                    source: "snaptrade".into(),
                    external_id: ext,
                    growth_rate: 6.0,
                    ..Default::default()
                };
                l.put(now_ms, ACCOUNT, &acct.id.clone(), &acct);
                acct.id
            }
        };
        res.accounts += 1;
        if !has_positions {
            continue;
        }
        let current: Vec<Holding> = l.list::<Holding>(HOLDING).into_iter().filter(|x| x.account == id).collect();
        let mut seen = std::collections::HashSet::new();
        for p in &positions {
            let symbol = str_at(
                p,
                &[
                    &["symbol", "symbol", "symbol"],
                    &["symbol", "symbol", "raw_symbol"],
                    &["instrument", "symbol"],
                    &["symbol", "raw_symbol"],
                    &["symbol", "symbol"],
                ],
            )
            .to_string();
            let desc = str_at(p, &[&["symbol", "symbol", "description"], &["instrument", "description"], &["instrument", "name"], &["symbol", "description"]])
                .to_string();
            let units = num(&p["units"]).max(num(&p["fractional_units"]));
            if units == 0.0 || (symbol.is_empty() && desc.is_empty()) {
                continue;
            }
            let price = num(&p["price"]);
            let avg = num(&p["average_purchase_price"]);
            let typ = str_at(p, &[&["symbol", "symbol", "type", "code"], &["instrument", "kind"]]).to_lowercase();
            let class = match typ.as_str() {
                "et" | "etf" => "etf",
                "crypto" | "crypto_currency" => "crypto",
                "oef" | "cef" | "mutual_fund" | "fund" => "fund",
                "bnd" | "bond" => "bond",
                _ => "stock",
            };
            let hid = current
                .iter()
                .find(|x| x.symbol == symbol && (symbol.is_empty() && x.name == desc || !symbol.is_empty()))
                .map(|x| x.id.clone())
                .unwrap_or_else(new_id);
            seen.insert(hid.clone());
            let hold = Holding {
                id: hid.clone(),
                account: id.clone(),
                symbol: symbol.clone(),
                name: if desc.is_empty() { symbol.clone() } else { desc },
                quantity: units,
                price,
                price_date: today.clone(),
                cost_basis: (avg * units * 100.0).round() as i64,
                class: class.into(),
            };
            l.put(now_ms, HOLDING, &hid, &hold);
            res.holdings += 1;
        }
        // Positions you sold are gone from the broker; take them off here too.
        for x in current.into_iter().filter(|x| !seen.contains(&x.id)) {
            l.delete(now_ms, HOLDING, &x.id);
            res.removed += 1;
        }
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_matches_rfc4231() {
        // RFC 4231 test case 2.
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        let hex: String = mac.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }

    #[test]
    fn signs_like_the_docs() {
        let s = sign("CID", "KEY", "GET", "/api/v1/accounts", None, 1715123456).unwrap();
        assert_eq!(s.url, "https://api.snaptrade.com/api/v1/accounts?clientId=CID&timestamp=1715123456");
        let msg = r#"{"content":null,"path":"/api/v1/accounts","query":"clientId=CID&timestamp=1715123456"}"#;
        assert_eq!(s.signature, base64::engine::general_purpose::STANDARD.encode(hmac_sha256(b"KEY", msg.as_bytes())));
        assert!(sign("CID", "KEY", "DELETE", "/api/v1/accounts", None, 1).is_err());
        assert!(sign("CID", "KEY", "POST", "/api/v1/trade/place", None, 1).is_err());
        assert!(sign("CID", "KEY", "GET", "/api/v1/accounts/abc-123/holdings", None, 1).is_ok());
        assert!(sign("CID", "KEY", "GET", "/api/v1/accounts/../x/holdings", None, 1).is_err());
        assert_eq!(canonical(&json!({"b": 1, "a": {"d": [1, {"z": 0, "y": "x"}], "c": null}})), r#"{"a":{"c":null,"d":[1,{"y":"x","z":0}]},"b":1}"#);
    }

    #[test]
    fn applies_accounts_and_holdings() {
        let mut l = Ledger::with_defaults(1, 1);
        let accounts = r#"[{"id":"a1","name":"Individual","institution_name":"Robinhood","meta":{"type":"Margin"},"balance":{"total":{"amount":1234.5,"currency":"USD"}}},
                           {"id":"a2","name":"Roth IRA","institution_name":"Fidelity","balance":{"total":{"amount":5000,"currency":"USD"}}}]"#;
        let mut h = serde_json::Map::new();
        h.insert(
            "a1".into(),
            json!(r#"{"balances":[{"currency":{"code":"USD"},"cash":34.5}],"positions":[
                {"symbol":{"symbol":{"symbol":"VTI","description":"Vanguard Total Stock Market ETF","type":{"code":"et"}}},"units":4,"price":300,"average_purchase_price":250},
                {"symbol":{"symbol":{"symbol":"AAPL","description":"Apple"}},"units":0,"price":200}],"total_value":{"value":1234.5}}"#),
        );
        let r = apply(&mut l, 1_796_000_000_000, accounts, &h).unwrap();
        assert_eq!((r.accounts, r.holdings), (2, 1));
        let accts = l.accounts();
        let rh = accts.iter().find(|a| a.external_id == "st:a1").unwrap();
        assert_eq!((rh.name.as_str(), rh.kind.as_str(), rh.link.as_str(), rh.balance), ("Robinhood Individual", "investment", "robinhood", 3_450));
        let ira = accts.iter().find(|a| a.external_id == "st:a2").unwrap();
        assert_eq!((ira.kind.as_str(), ira.balance), ("retirement", 500_000));
        let hs = l.list::<Holding>(HOLDING);
        assert_eq!((hs[0].symbol.as_str(), hs[0].value_minor(), hs[0].cost_basis, hs[0].class.as_str()), ("VTI", 120_000, 100_000, "etf"));
        let holdings = l.holdings_by_account();
        assert_eq!(l.account_value(rh, "2026-11-30", &holdings), 123_450);

        // Sold VTI, bought BND: VTI goes away; accounts aren't duplicated.
        h.insert("a1".into(), json!(r#"{"balances":[{"cash":1234.5}],"positions":[{"symbol":{"symbol":{"symbol":"BND"}},"units":1,"price":70}]}"#));
        let r = apply(&mut l, 1_796_000_100_000, accounts, &h).unwrap();
        assert_eq!(r.removed, 1);
        let hs = l.list::<Holding>(HOLDING);
        assert_eq!((hs.len(), hs[0].symbol.as_str()), (1, "BND"));
        assert_eq!(l.accounts().len(), 2);
    }
}
