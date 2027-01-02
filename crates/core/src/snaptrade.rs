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
use crate::relink::{relink, Remote};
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
            matches!(path, "/api/v1/accounts" | "/api/v1/authorizations")
                || path
                    .strip_prefix("/api/v1/accounts/")
                    .and_then(|r| r.strip_suffix("/positions/all"))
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

/// A brokerage connection that stopped working until you sign in to the brokerage again.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Broken {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct SyncResult {
    pub accounts: u32,
    pub holdings: u32,
    pub removed: u32,
    pub broken: Vec<Broken>,
    /// Accounts whose positions couldn't be read this time; they keep their last values.
    pub stale: Vec<String>,
}

/// Disabled connections in `GET /authorizations`. SnapTrade keeps answering for them with the
/// last data it had, so nothing else shows that an account stopped updating.
fn broken(body: &str) -> Vec<Broken> {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    list(&v)
        .iter()
        .filter(|c| c["disabled"].as_bool() == Some(true))
        .map(|c| Broken { id: str_at(c, &[&["id"]]).into(), name: str_at(c, &[&["brokerage", "display_name"], &["brokerage", "name"], &["name"]]).into() })
        .collect()
}

/// Merge `GET /accounts`, each account's `GET /accounts/{id}/positions/all` and
/// `GET /authorizations` into the ledger. `positions` maps SnapTrade account ids to response
/// bodies; an account whose request failed is missing or null.
pub fn apply(l: &mut Ledger, now_ms: u64, accounts_body: &str, positions: &serde_json::Map<String, Value>, connections: &str) -> Result<SyncResult, String> {
    let accounts: Value = serde_json::from_str(accounts_body).map_err(|e| format!("SnapTrade sent an unexpected response: {e}"))?;
    let today = crate::date::from_unix_ms(now_ms);
    let mut res = SyncResult { broken: broken(connections), ..Default::default() };
    struct Item {
        raw: Value,
        sid: String,
        ext: String,
        inst: String,
        name: String,
        currency: String,
    }
    let items: Vec<Item> = list(&accounts)
        .into_iter()
        .filter_map(|a| {
            let sid = str_at(&a, &[&["id"]]).to_string();
            if sid.is_empty() {
                return None;
            }
            let inst = str_at(&a, &[&["institution_name"], &["brokerage_authorization", "brokerage", "name"], &["meta", "institution_name"]]).to_string();
            let name = str_at(&a, &[&["name"]]);
            let name = if inst.is_empty() || name.to_lowercase().contains(&inst.to_lowercase()) { name.to_string() } else { format!("{inst} {name}") };
            let currency = str_at(&a, &[&["balance", "total", "currency"]]).to_string();
            Some(Item { ext: format!("st:{sid}"), raw: a, sid, inst, name, currency })
        })
        .collect();
    let remotes: Vec<Remote> = items.iter().map(|i| Remote { external_id: &i.ext, name: &i.name, institution: &i.inst, currency: &i.currency }).collect();
    relink(l, now_ms, "snaptrade", &remotes);
    let existing = l.accounts();
    for Item { raw: a, sid, ext, inst, name, currency } in items {
        let known = existing.iter().find(|x| x.external_id == ext);
        let total = Some(&a["balance"]["total"]["amount"]).filter(|t| !t.is_null()).map(minor);
        // When SnapTrade last heard from the broker, which can be days before today.
        let as_of = str_at(&a, &[&["sync_status", "holdings", "last_successful_sync"]])
            .get(..10)
            .filter(|d| crate::date::parse(d).is_some())
            .unwrap_or(&today)
            .to_string();
        let current: Vec<Holding> = known.map_or(vec![], |k| l.list::<Holding>(HOLDING).into_iter().filter(|x| x.account == k.id).collect());
        let found: Option<Vec<Value>> = positions
            .get(&sid)
            .and_then(|b| b.as_str())
            .and_then(|b| serde_json::from_str::<Value>(b).ok())
            .filter(|v| v.is_array() || v["results"].is_array())
            .map(|v| list(&v));
        if found.is_none() {
            res.stale.push(name.clone());
            // The total covers the holdings too, so writing it next to them would count them twice.
            if !current.is_empty() {
                continue;
            }
        }
        let id = known.map_or_else(new_id, |k| k.id.clone());
        let mut holds = Vec::new();
        for p in found.iter().flatten() {
            let ins = &p["instrument"];
            let class = match str_at(ins, &[&["kind"]]) {
                "etf" => "etf",
                "crypto" => "crypto",
                "mutualfund" | "cef" => "fund",
                "bond" => "bond",
                "stock" | "adr" | "preferred_stock" | "other" => "stock",
                // Options, futures and the like have no price here; they stay part of the balance.
                _ => continue,
            };
            let symbol = str_at(ins, &[&["symbol"], &["raw_symbol"]]).to_string();
            let desc = str_at(ins, &[&["description"]]).to_string();
            let units = num(&p["units"]);
            if units == 0.0 || p["price"].is_null() || p["cash_equivalent"].as_bool() == Some(true) || (symbol.is_empty() && desc.is_empty()) {
                continue;
            }
            let hid = current.iter().find(|x| x.symbol == symbol && (!symbol.is_empty() || x.name == desc)).map_or_else(new_id, |x| x.id.clone());
            holds.push(Holding {
                id: hid,
                account: id.clone(),
                name: if desc.is_empty() { symbol.clone() } else { desc },
                symbol,
                quantity: units,
                price: num(&p["price"]),
                price_date: as_of.clone(),
                cost_basis: (num(&p["cost_basis"]) * units * 100.0).round() as i64,
                class: class.into(),
            });
        }
        // The account's own balance is whatever the holdings don't cover: mostly cash.
        let held: i64 = holds.iter().map(|h| h.value_minor()).sum();
        let balance = total.map(|t| t - held);
        match known {
            Some(x) => {
                let mut p = serde_json::Map::new();
                if let Some(b) = balance {
                    p.insert("balance".into(), json!(b));
                }
                p.insert("balance_date".into(), json!(as_of));
                l.patch(now_ms, ACCOUNT, &x.id, &p);
            }
            None => {
                let acct = Account {
                    id: id.clone(),
                    name,
                    kind: kind_for(&a).into(),
                    currency: if currency.len() == 3 { currency } else { "USD".into() },
                    balance: balance.unwrap_or(0),
                    balance_date: as_of,
                    link: link_for(&inst),
                    institution: inst,
                    source: "snaptrade".into(),
                    external_id: ext,
                    growth_rate: 6.0,
                    ..Default::default()
                };
                l.put(now_ms, ACCOUNT, &id, &acct);
            }
        }
        res.accounts += 1;
        // Positions you sold are gone from the broker; take them off here too.
        for x in current.iter().filter(|x| holds.iter().all(|h| h.id != x.id)) {
            l.delete(now_ms, HOLDING, &x.id);
            res.removed += 1;
        }
        for h in &holds {
            l.put(now_ms, HOLDING, &h.id, h);
            res.holdings += 1;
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
        assert!(sign("CID", "KEY", "GET", "/api/v1/accounts/abc-123/positions/all", None, 1).is_ok());
        assert!(sign("CID", "KEY", "GET", "/api/v1/accounts/../x/positions/all", None, 1).is_err());
        assert_eq!(canonical(&json!({"b": 1, "a": {"d": [1, {"z": 0, "y": "x"}], "c": null}})), r#"{"a":{"c":null,"d":[1,{"y":"x","z":0}]},"b":1}"#);
    }

    const ACCOUNTS: &str = r#"[{"id":"a1","name":"Individual","institution_name":"Robinhood","meta":{"type":"Margin"},"balance":{"total":{"amount":1234.5,"currency":"USD"}},
            "sync_status":{"holdings":{"last_successful_sync":"2026-11-20T10:00:00Z"}}},
        {"id":"a2","name":"Roth IRA","institution_name":"Fidelity","balance":{"total":{"amount":5000,"currency":"USD"}}}]"#;
    const VTI: &str = r#"{"results":[
        {"instrument":{"kind":"etf","symbol":"VTI","description":"Vanguard Total Stock Market ETF"},"units":"4","price":"300","cost_basis":"250"},
        {"instrument":{"kind":"option","symbol":"AAPL  261218C00240000"},"units":"1","price":"0.10"},
        {"instrument":{"kind":"stock","symbol":"AAPL","description":"Apple"},"units":"0","price":"200"}],"data_freshness":{}}"#;
    const NOW: u64 = 1_796_000_000_000;

    fn bodies(a1: &str) -> serde_json::Map<String, Value> {
        json!({"a1": a1, "a2": r#"{"results":[]}"#}).as_object().unwrap().clone()
    }

    fn value(l: &Ledger, ext: &str) -> i64 {
        let a = l.accounts().into_iter().find(|a| a.external_id == ext).unwrap();
        l.account_value(&a, "2026-11-30", &l.holdings_by_account())
    }

    #[test]
    fn applies_accounts_and_positions() {
        let mut l = Ledger::with_defaults(1, 1);
        let r = apply(&mut l, NOW, ACCOUNTS, &bodies(VTI), "[]").unwrap();
        assert_eq!((r.accounts, r.holdings, r.stale.len()), (2, 1, 0));
        let accts = l.accounts();
        let rh = accts.iter().find(|a| a.external_id == "st:a1").unwrap();
        assert_eq!((rh.name.as_str(), rh.kind.as_str(), rh.link.as_str(), rh.balance), ("Robinhood Individual", "investment", "robinhood", 3_450));
        assert_eq!(rh.balance_date, "2026-11-20", "the day the broker last answered, not today");
        let ira = accts.iter().find(|a| a.external_id == "st:a2").unwrap();
        assert_eq!((ira.kind.as_str(), ira.balance), ("retirement", 500_000));
        let hs = l.list::<Holding>(HOLDING);
        assert_eq!((hs[0].symbol.as_str(), hs[0].value_minor(), hs[0].cost_basis, hs[0].class.as_str()), ("VTI", 120_000, 100_000, "etf"));
        assert_eq!(value(&l, "st:a1"), 123_450);

        // Sold VTI, bought BND: VTI goes away; accounts aren't duplicated.
        let bnd = r#"{"results":[{"instrument":{"kind":"etf","symbol":"BND"},"units":"1","price":"70"}]}"#;
        let r = apply(&mut l, NOW + 1, ACCOUNTS, &bodies(bnd), "[]").unwrap();
        assert_eq!(r.removed, 1);
        let hs = l.list::<Holding>(HOLDING);
        assert_eq!((hs.len(), hs[0].symbol.as_str()), (1, "BND"));
        assert_eq!(l.accounts().len(), 2);

        // Sold everything: only the total is left.
        apply(&mut l, NOW + 2, ACCOUNTS, &bodies(r#"{"results":[]}"#), "[]").unwrap();
        assert!(l.list::<Holding>(HOLDING).is_empty());
        assert_eq!(value(&l, "st:a1"), 123_450);
    }

    #[test]
    fn failed_positions_keep_the_last_values() {
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, NOW, ACCOUNTS, &bodies(VTI), "[]").unwrap();
        for bad in ["null", r#"{"detail":"Gone"}"#, "<html>"] {
            let r = apply(&mut l, NOW + 1, ACCOUNTS, &bodies(bad), "").unwrap();
            assert_eq!(r.stale, ["Robinhood Individual"]);
            assert_eq!(value(&l, "st:a1"), 123_450, "not counted twice");
        }
    }

    #[test]
    fn reconnected_broker_keeps_the_account_and_its_type() {
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, NOW, ACCOUNTS, &bodies(VTI), "[]").unwrap();
        let id = l.accounts().into_iter().find(|a| a.external_id == "st:a2").unwrap().id;
        l.patch(NOW, ACCOUNT, &id, json!({"subtype": "roth_ira"}).as_object().unwrap());
        let conns = r#"[{"id":"c1","disabled":true,"brokerage":{"name":"Robinhood"}},{"id":"c2","disabled":false,"brokerage":{"name":"Fidelity"}}]"#;
        let r = apply(&mut l, NOW + 1, &ACCOUNTS.replace("\"a2\"", "\"b7\""), &bodies(VTI), conns).unwrap();
        assert_eq!(r.broken, [Broken { id: "c1".into(), name: "Robinhood".into() }]);
        assert_eq!(l.accounts().len(), 2);
        let ira: Account = l.get(ACCOUNT, &id).unwrap();
        assert_eq!((ira.external_id.as_str(), ira.subtype.as_str()), ("st:b7", "roth_ira"));
    }
}
