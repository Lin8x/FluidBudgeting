//! SimpleFIN Bridge: automatic bank, card and brokerage sync (https://www.simplefin.org).
//!
//! The protocol is two HTTP calls, done by the host platform:
//! 1. `claim_url(setup_token)` -> POST it with an empty body. The response body is the
//!    access URL (`https://user:pass@host/path`). Store it inside the encrypted vault.
//! 2. `accounts_request(access_url, since)` -> GET with HTTP Basic auth. Feed the JSON
//!    body to [`apply`].

use crate::ledger::{new_id, Ledger};
use crate::model::*;
use crate::relink::{adopt_transactions, relink, Remote};
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;

pub fn claim_url(setup_token: &str) -> Result<String, String> {
    let t = setup_token.trim();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(t)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(t))
        .map_err(|_| "That doesn't look like a SimpleFIN setup token")?;
    let url = String::from_utf8(bytes).map_err(|_| "Invalid setup token")?;
    if !url.starts_with("https://") {
        return Err("The setup token must point to an https:// address".into());
    }
    Ok(url)
}

pub struct Request {
    pub url: String,
    /// `Authorization` header value.
    pub auth: String,
}

/// Split the access URL's credentials into a Basic auth header (never put them in logs).
pub fn accounts_request(access_url: &str, since_unix: i64) -> Result<Request, String> {
    let rest = access_url.strip_prefix("https://").ok_or("Access URL must be https")?;
    let (creds, host) = rest.split_once('@').ok_or("Access URL has no credentials")?;
    let auth = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(creds));
    let host = host.trim_end_matches('/');
    Ok(Request { url: format!("https://{host}/accounts?start-date={since_unix}&pending=1"), auth })
}

/// SimpleFIN serves at most 90 days of history per request.
const MAX_DAYS: i64 = 89;

/// Where the next request should start (unix seconds): a few days before the last sync, or
/// before the oldest balance when an account has fallen behind, so a bank that was
/// disconnected for a while gets the transactions it missed.
pub fn since(l: &Ledger, now_s: i64) -> i64 {
    let floor = now_s - MAX_DAYS * 86_400;
    let Some(last) = l.setting("simplefin_last").and_then(|x| x.as_i64()) else { return floor };
    let oldest = l
        .accounts()
        .iter()
        .filter(|a| a.source == "simplefin" && !a.archived)
        .filter_map(|a| crate::date::parse(&a.balance_date))
        .min()
        .map_or(last, |d| d * 86_400);
    (last.min(oldest) - 5 * 86_400).max(floor)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Resp {
    /// Protocol 1.
    errors: Vec<String>,
    /// Protocol 2, which also moves the bank's name to `connections`.
    errlist: Vec<SfError>,
    connections: Vec<SfConnection>,
    accounts: Vec<SfAccount>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfError {
    msg: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfConnection {
    conn_id: String,
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfAccount {
    id: String,
    conn_id: String,
    name: String,
    currency: String,
    balance: String,
    #[serde(rename = "balance-date")]
    balance_date: i64,
    org: Org,
    transactions: Vec<SfTxn>,
    holdings: Vec<SfHolding>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Org {
    name: String,
    domain: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfTxn {
    id: String,
    posted: i64,
    transacted_at: i64,
    amount: String,
    description: String,
    payee: String,
    memo: String,
    pending: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfHolding {
    id: String,
    symbol: String,
    description: String,
    shares: String,
    market_value: String,
    cost_basis: String,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct SyncResult {
    pub accounts: usize,
    pub new_transactions: usize,
    pub holdings: usize,
    pub errors: Vec<String>,
}

fn guess_kind(name: &str) -> &'static str {
    let n = name.to_lowercase();
    let has = |w: &[&str]| w.iter().any(|x| n.contains(x));
    if has(&["401k", "401(k)", "403b", "ira", "roth", "pension", "retirement", "tsp"]) {
        "retirement"
    } else if has(&["brokerage", "invest", "individual", "stocks", "trading"]) {
        "investment"
    } else if has(&["crypto", "bitcoin", "coinbase"]) {
        "crypto"
    } else if has(&["mortgage", "heloc"]) {
        "mortgage"
    } else if has(&["loan", "auto", "student"]) {
        "loan"
    } else if has(&["credit", "card", "visa", "mastercard", "amex", "sapphire", "freedom"]) {
        "credit"
    } else if has(&["saving", "money market", "cd "]) {
        "savings"
    } else {
        "checking"
    }
}

fn link_for(domain: &str) -> String {
    crate::categorize::default_links()
        .into_iter()
        .find(|l| !domain.is_empty() && l.web.contains(domain.trim_start_matches("www.")))
        .map(|l| l.id)
        .unwrap_or_default()
}

/// Merge a SimpleFIN `/accounts` response into the ledger.
pub fn apply(l: &mut Ledger, now_ms: u64, body: &str) -> Result<SyncResult, String> {
    let resp: Resp = serde_json::from_str(body).map_err(|e| format!("SimpleFIN sent an unexpected response: {e}"))?;
    let mut errors: Vec<String> = Vec::new();
    for e in resp.errors.into_iter().chain(resp.errlist.into_iter().map(|e| e.msg)) {
        let e = e.trim().to_string();
        if !e.is_empty() && !errors.contains(&e) {
            errors.push(e);
        }
    }
    let mut res = SyncResult { errors, ..Default::default() };
    let mut accounts = resp.accounts;
    for a in accounts.iter_mut().filter(|a| a.org.name.is_empty()) {
        if let Some(c) = resp.connections.iter().find(|c| !c.conn_id.is_empty() && c.conn_id == a.conn_id) {
            a.org.name = c.name.clone();
        }
    }
    let exts: Vec<String> = accounts.iter().map(|a| format!("sf:{}", a.id)).collect();
    let remotes: Vec<Remote> =
        accounts.iter().zip(&exts).map(|(a, e)| Remote { external_id: e, name: &a.name, institution: &a.org.name, currency: &a.currency }).collect();
    let before: std::collections::HashSet<String> = l.accounts().into_iter().map(|a| a.external_id).collect();
    relink(l, now_ms, "simplefin", &remotes);
    let existing = l.accounts();
    for (sa, ext) in accounts.into_iter().zip(exts) {
        let balance = crate::import::parse_amount(&sa.balance);
        let bdate = (sa.balance_date > 0).then(|| crate::date::from_unix_ms(sa.balance_date as u64 * 1000));
        let mut relinked = false;
        let id = match existing.iter().find(|a| a.external_id == ext) {
            Some(a) => {
                relinked = !before.contains(&ext);
                // A balance the bank left out keeps its last value instead of becoming zero.
                let mut p = serde_json::Map::new();
                if let Some(b) = balance {
                    p.insert("balance".into(), Value::from(b));
                    if let Some(d) = bdate {
                        p.insert("balance_date".into(), Value::from(d));
                    }
                }
                l.patch(now_ms, ACCOUNT, &a.id, &p);
                a.id.clone()
            }
            None => {
                let a = Account {
                    id: new_id(),
                    name: sa.name.clone(),
                    kind: guess_kind(&sa.name).into(),
                    currency: if sa.currency.len() == 3 { sa.currency.clone() } else { "USD".into() },
                    balance: balance.unwrap_or(0),
                    balance_date: bdate.unwrap_or_default(),
                    institution: sa.org.name.clone(),
                    link: link_for(&sa.org.domain),
                    source: "simplefin".into(),
                    external_id: ext,
                    ..Default::default()
                };
                l.put(now_ms, ACCOUNT, &a.id.clone(), &a);
                a.id
            }
        };
        res.accounts += 1;
        let rows: Vec<crate::import::Imported> = sa
            .transactions
            .iter()
            .map(|t| crate::import::Imported {
                date: crate::date::from_unix_ms((if t.transacted_at > 0 { t.transacted_at } else { t.posted }).max(0) as u64 * 1000),
                amount: crate::import::parse_amount(&t.amount).unwrap_or(0),
                payee: if t.payee.is_empty() { t.description.clone() } else { t.payee.clone() },
                memo: t.memo.clone(),
                external_id: format!("sf:{}", t.id),
            })
            .collect();
        if relinked {
            adopt_transactions(l, now_ms, &id, &rows);
        }
        res.new_transactions += l.import(now_ms, &id, &rows);
        // Pending flags clear once posted.
        let pending: std::collections::HashSet<String> = sa.transactions.iter().filter(|t| t.pending).map(|t| format!("sf:{}", t.id)).collect();
        for t in l.list::<Txn>(TXN).into_iter().filter(|t| t.account == id && t.external_id.starts_with("sf:")) {
            let p = pending.contains(&t.external_id);
            if t.pending != p {
                let mut m = serde_json::Map::new();
                m.insert("pending".into(), Value::Bool(p));
                l.patch(now_ms, TXN, &t.id, &m);
            }
        }
        // Holdings: replace this account's holdings with the broker's view.
        if !sa.holdings.is_empty() {
            let current: Vec<Holding> = l.list::<Holding>(HOLDING).into_iter().filter(|h| h.account == id).collect();
            let today = crate::date::from_unix_ms(now_ms);
            let mut seen = std::collections::HashSet::new();
            for sh in &sa.holdings {
                let qty: f64 = sh.shares.parse().unwrap_or(0.0);
                let mv = crate::import::parse_amount(&sh.market_value).unwrap_or(0);
                let price = if qty != 0.0 { mv as f64 / 100.0 / qty } else { 0.0 };
                let hid = current
                    .iter()
                    .find(|h| (!sh.symbol.is_empty() && h.symbol == sh.symbol) || (sh.symbol.is_empty() && h.name == sh.description))
                    .map(|h| h.id.clone())
                    .unwrap_or_else(new_id);
                seen.insert(hid.clone());
                let h = Holding {
                    id: hid.clone(),
                    account: id.clone(),
                    symbol: sh.symbol.clone(),
                    name: if sh.description.is_empty() { sh.symbol.clone() } else { sh.description.clone() },
                    quantity: qty,
                    price,
                    price_date: today.clone(),
                    cost_basis: crate::import::parse_amount(&sh.cost_basis).unwrap_or(0),
                    class: if sh.symbol.is_empty() { "fund".into() } else { "stock".into() },
                };
                l.put(now_ms, HOLDING, &hid, &h);
                res.holdings += 1;
            }
            for h in current.iter().filter(|h| !seen.contains(&h.id)) {
                l.delete(now_ms, HOLDING, &h.id);
            }
        }
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn token_and_apply() {
        let token = base64::engine::general_purpose::STANDARD.encode("https://bridge.example/simplefin/claim/abc");
        assert_eq!(claim_url(&token).unwrap(), "https://bridge.example/simplefin/claim/abc");
        let r = accounts_request("https://u:p@bridge.example/simplefin", 100).unwrap();
        assert_eq!(r.url, "https://bridge.example/simplefin/accounts?start-date=100&pending=1");
        assert_eq!(r.auth, "Basic dTpw");
        let body = r#"{"errors":[],"accounts":[{"org":{"name":"Fidelity","domain":"fidelity.com"},"id":"A1","name":"Individual Brokerage","currency":"USD","balance":"1500.00","balance-date":1796000000,
            "transactions":[{"id":"t1","posted":1795900000,"amount":"-12.50","description":"STARBUCKS 12","pending":false}],
            "holdings":[{"id":"h1","symbol":"VTI","description":"Vanguard Total","shares":"5","market_value":"1450.00","cost_basis":"1000.00"}]}]}"#;
        let mut l = Ledger::with_defaults(1, 1);
        let res = apply(&mut l, 1_796_000_000_000, body).unwrap();
        assert_eq!((res.accounts, res.new_transactions, res.holdings), (1, 1, 1));
        let a = &l.accounts()[0];
        assert_eq!(a.kind, "investment");
        assert_eq!(a.link, "fidelity");
        // Running it again changes nothing.
        let res = apply(&mut l, 1_796_000_100_000, body).unwrap();
        assert_eq!(res.new_transactions, 0);
        assert_eq!(l.list::<Holding>(HOLDING).len(), 1);
        assert_eq!(l.list::<Holding>(HOLDING)[0].value_minor(), 145_000);
    }
    const DAY: i64 = 86_400;
    const NOW: i64 = 1_796_000_000;

    fn body(id: &str, txn: &str, balance: &str, extra: &str) -> String {
        format!(
            r#"{{"accounts":[{{"org":{{"name":"Ally"}},"id":"{id}","name":"Savings","currency":"USD","balance":"{balance}","balance-date":{NOW},
            "transactions":[{{"id":"{txn}","posted":{NOW},"amount":"-12.50","description":"STARBUCKS"}}]}}{extra}]}}"#
        )
    }

    #[test]
    fn reconnecting_a_bank_keeps_the_account_and_its_type() {
        let now = NOW as u64 * 1000;
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, now, &body("old", "t1", "100.00", "")).unwrap();
        let id = l.accounts()[0].id.clone();
        l.patch(now, ACCOUNT, &id, json!({"subtype": "hysa", "purpose": "emergency"}).as_object().unwrap());

        // The bank comes back with new ids for the account and its transactions.
        let r = apply(&mut l, now + 1000, &body("new", "t9", "150.00", "")).unwrap();
        assert_eq!(r.new_transactions, 0);
        let a = l.accounts();
        assert_eq!(a.len(), 1);
        assert_eq!((a[0].id.as_str(), a[0].subtype.as_str(), a[0].purpose.as_str(), a[0].balance), (id.as_str(), "hysa", "emergency", 15_000));
        assert_eq!(l.list::<Txn>(TXN).len(), 1);
    }

    #[test]
    fn unclear_matches_are_not_relinked() {
        let now = NOW as u64 * 1000;
        // Still reported under its old id: the other one is a second account.
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, now, &body("old", "t1", "100.00", "")).unwrap();
        let second = r#",{"org":{"name":"Ally"},"id":"two","name":"Savings","currency":"USD","balance":"5.00"}"#;
        apply(&mut l, now, &body("old", "t1", "100.00", second)).unwrap();
        assert_eq!(l.accounts().len(), 2);
        // Two accounts with that name here: no way to tell which one came back.
        apply(&mut l, now, &body("new", "t9", "1.00", "")).unwrap();
        assert_eq!(l.accounts().len(), 3);
        // A new name is a new account.
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, now, &body("old", "t1", "100.00", "")).unwrap();
        apply(&mut l, now, &body("new", "t9", "1.00", "").replace("Savings", "Vacation")).unwrap();
        assert_eq!(l.accounts().len(), 2);
    }

    #[test]
    fn reports_problems_and_keeps_the_last_balance() {
        let now = NOW as u64 * 1000;
        let mut l = Ledger::with_defaults(1, 1);
        apply(&mut l, now, &body("a", "t1", "100.00", "")).unwrap();
        let r = apply(
            &mut l,
            now,
            r#"{"errors":["Reconnect Ally"],"errlist":[{"code":"con.auth","msg":"Reconnect Ally","conn_id":"c"},{"code":"gen.","msg":"Slow down"}],
                "connections":[{"conn_id":"c","name":"Ally"}],"accounts":[{"id":"a","conn_id":"c","name":"Savings","currency":"USD","balance":""}]}"#,
        )
        .unwrap();
        assert_eq!(r.errors, ["Reconnect Ally", "Slow down"]);
        assert_eq!(l.accounts()[0].balance, 10_000);
        assert_eq!(l.accounts()[0].balance_date, crate::date::from_unix_ms(now));
    }

    #[test]
    fn asks_for_the_days_an_account_missed() {
        let mut l = Ledger::with_defaults(1, 1);
        assert_eq!(since(&l, NOW), NOW - 89 * DAY);
        apply(&mut l, NOW as u64 * 1000, &body("a", "t1", "1.00", "")).unwrap();
        l.set_setting(1, "simplefin_last", json!(NOW));
        assert!(since(&l, NOW) >= NOW - 6 * DAY);
        // 30 days without an update from the bank.
        assert!(since(&l, NOW + 30 * DAY) <= NOW - 5 * DAY);
        l.set_setting(2, "simplefin_last", json!(NOW + 30 * DAY));
        assert!(since(&l, NOW + 30 * DAY) <= NOW - 5 * DAY);
        assert_eq!(since(&l, NOW + 300 * DAY), NOW + 211 * DAY);
    }
}
