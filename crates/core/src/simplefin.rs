//! SimpleFIN Bridge: automatic bank, card and brokerage sync (https://www.simplefin.org).
//!
//! The protocol is two HTTP calls, done by the host platform:
//! 1. `claim_url(setup_token)` -> POST it with an empty body. The response body is the
//!    access URL (`https://user:pass@host/path`). Store it inside the encrypted vault.
//! 2. `accounts_request(access_url, since)` -> GET with HTTP Basic auth. Feed the JSON
//!    body to [`apply`].

use crate::ledger::{new_id, Ledger};
use crate::model::*;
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

#[derive(Deserialize, Default)]
#[serde(default)]
struct Resp {
    errors: Vec<String>,
    accounts: Vec<SfAccount>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SfAccount {
    id: String,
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
    let mut res = SyncResult { errors: resp.errors, ..Default::default() };
    let existing = l.accounts();
    for sa in resp.accounts {
        let ext = format!("sf:{}", sa.id);
        let balance = crate::import::parse_amount(&sa.balance).unwrap_or(0);
        let bdate = crate::date::from_unix_ms((sa.balance_date.max(0) as u64) * 1000);
        let id = match existing.iter().find(|a| a.external_id == ext) {
            Some(a) => {
                let mut p = serde_json::Map::new();
                p.insert("balance".into(), Value::from(balance));
                p.insert("balance_date".into(), Value::from(bdate));
                l.patch(now_ms, ACCOUNT, &a.id, &p);
                a.id.clone()
            }
            None => {
                let a = Account {
                    id: new_id(),
                    name: sa.name.clone(),
                    kind: guess_kind(&sa.name).into(),
                    currency: if sa.currency.len() == 3 { sa.currency.clone() } else { "USD".into() },
                    balance,
                    balance_date: bdate,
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
            for sh in &sa.holdings {
                let qty: f64 = sh.shares.parse().unwrap_or(0.0);
                let mv = crate::import::parse_amount(&sh.market_value).unwrap_or(0);
                let price = if qty != 0.0 { mv as f64 / 100.0 / qty } else { 0.0 };
                let hid = current
                    .iter()
                    .find(|h| (!sh.symbol.is_empty() && h.symbol == sh.symbol) || (sh.symbol.is_empty() && h.name == sh.description))
                    .map(|h| h.id.clone())
                    .unwrap_or_else(new_id);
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
        }
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
