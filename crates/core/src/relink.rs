//! Keeping an account when its bank connection is set up again.
//!
//! Bank and broker services give an account a new id when a connection is deleted and added
//! back. Without this, the next sync would add a second, untyped copy and leave the one you
//! set up (type, purpose, limits, history) frozen at its last balance.

use crate::import::Imported;
use crate::ledger::Ledger;
use crate::model::*;
use serde_json::{json, Map};
use std::collections::HashSet;

/// An account as the service describes it.
pub struct Remote<'a> {
    pub external_id: &'a str,
    pub name: &'a str,
    pub institution: &'a str,
    pub currency: &'a str,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn matches(a: &Account, r: &Remote) -> bool {
    !r.name.trim().is_empty()
        && same(&a.name, r.name)
        && (a.institution.is_empty() || r.institution.is_empty() || same(&a.institution, r.institution))
        && (a.currency.is_empty() || r.currency.is_empty() || same(&a.currency, r.currency))
}

/// Point existing accounts at their new ids. An account moves only when the service no longer
/// reports its old id and exactly one new account has the same name, bank and currency;
/// anything less certain is left alone and comes in as a new account.
pub fn relink(l: &mut Ledger, now_ms: u64, source: &str, remotes: &[Remote]) {
    let reported: HashSet<&str> = remotes.iter().map(|r| r.external_id).collect();
    let accounts: Vec<Account> = l.accounts().into_iter().filter(|a| a.source == source).collect();
    let known: HashSet<&str> = accounts.iter().map(|a| a.external_id.as_str()).collect();
    for r in remotes.iter().filter(|r| !known.contains(r.external_id)) {
        let old: Vec<&Account> = accounts.iter().filter(|a| matches(a, r)).collect();
        let [a] = old[..] else { continue };
        if a.archived || reported.contains(a.external_id.as_str()) || remotes.iter().filter(|x| matches(a, x)).count() != 1 {
            continue;
        }
        let mut m = Map::new();
        m.insert("external_id".into(), json!(r.external_id));
        l.patch(now_ms, ACCOUNT, &a.id, &m);
    }
}

/// After a reconnect, transactions can come back under new ids too. Give the ones already here
/// their new id, so importing `rows` doesn't add them twice. Only for an account just relinked:
/// otherwise two equal purchases on one day are two purchases.
pub fn adopt_transactions(l: &mut Ledger, now_ms: u64, account: &str, rows: &[Imported]) {
    let incoming: HashSet<&str> = rows.iter().map(|r| r.external_id.as_str()).collect();
    let mine: Vec<Txn> = l.list::<Txn>(TXN).into_iter().filter(|t| t.account == account).collect();
    let known: HashSet<&str> = mine.iter().map(|t| t.external_id.as_str()).collect();
    let mut free: Vec<&Txn> = mine.iter().filter(|t| !incoming.contains(t.external_id.as_str())).collect();
    for r in rows.iter().filter(|r| !known.contains(r.external_id.as_str())) {
        if let Some(i) = free.iter().position(|t| t.date == r.date && t.amount == r.amount && t.payee == r.payee) {
            let t = free.swap_remove(i);
            let mut m = Map::new();
            m.insert("external_id".into(), json!(r.external_id));
            l.patch(now_ms, TXN, &t.id, &m);
        }
    }
}
