//! The ledger: typed operations on top of the replicated store.

use crate::categorize::{builtin_category, default_categories, default_links, display_name, vendor_key};
use crate::import::Imported;
use crate::model::*;
use crate::store::{Op, Store};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

pub const SCHEMA_VERSION: u32 = 2;

#[derive(Clone, Debug, Default, Serialize, serde::Deserialize)]
pub struct Ledger {
    pub schema: u32,
    pub store: Store,
}

fn to_map<T: Serialize>(v: &T) -> Map<String, Value> {
    match serde_json::to_value(v) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

pub fn new_id() -> String {
    crate::rand_hex(8)
}

impl Ledger {
    pub fn new(node: u64) -> Self {
        Ledger { schema: SCHEMA_VERSION, store: Store::new(node) }
    }

    /// A fresh ledger with default categories and linked-app presets.
    pub fn with_defaults(node: u64, now_ms: u64) -> Self {
        let mut l = Ledger::new(node);
        for c in default_categories() {
            l.put(now_ms, CATEGORY, &c.id.clone(), &c);
        }
        for k in default_links() {
            l.put(now_ms, LINK, &k.id.clone(), &k);
        }
        l
    }

    /// Bring data written by an older version up to date. Each step is idempotent.
    pub fn migrate(&mut self, now_ms: u64) {
        // v1 seeded the first categories; v2 added Legal, Government, Childcare, Home, Loan
        // payments and Fitness. Categories someone deleted or renamed keep their state.
        if self.schema < 2 {
            for c in default_categories() {
                if self.store.get(CATEGORY, &c.id).is_none() {
                    self.put(now_ms, CATEGORY, &c.id.clone(), &c);
                }
            }
        }
        self.schema = SCHEMA_VERSION;
    }

    pub fn list<T: DeserializeOwned>(&self, kind: &str) -> Vec<T> {
        self.store.list_json(kind).into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
    }

    pub fn get<T: DeserializeOwned>(&self, kind: &str, id: &str) -> Option<T> {
        let e = self.store.get(kind, id)?;
        if !e.is_live() {
            return None;
        }
        serde_json::from_value(e.to_json(id)).ok()
    }

    /// Insert or update; only changed fields are written (and synced).
    pub fn put<T: Serialize>(&mut self, now_ms: u64, kind: &str, id: &str, v: &T) -> Vec<Op> {
        let mut m = to_map(v);
        m.remove("id");
        // Store only non-default fields for new entities to keep sync small.
        if self.store.get(kind, id).is_none() {
            m.retain(|_, v| {
                !matches!(v, Value::Null | Value::Bool(false))
                    && v != &Value::String(String::new())
                    && v != &serde_json::json!(0)
                    && v != &serde_json::json!(0.0)
            });
            if m.is_empty() {
                m.insert("_".into(), Value::Bool(true));
            }
        }
        self.store.set(now_ms, kind, id, &m)
    }

    pub fn patch(&mut self, now_ms: u64, kind: &str, id: &str, patch: &Map<String, Value>) -> Vec<Op> {
        self.store.set(now_ms, kind, id, patch)
    }

    pub fn delete(&mut self, now_ms: u64, kind: &str, id: &str) -> Op {
        self.store.delete(now_ms, kind, id)
    }

    pub fn setting(&self, key: &str) -> Option<Value> {
        self.store.get(SETTING, key).filter(|e| e.is_live()).and_then(|e| e.fields.get("value")).map(|f| f.value.clone())
    }

    pub fn set_setting(&mut self, now_ms: u64, key: &str, value: Value) {
        let mut m = Map::new();
        m.insert("value".into(), value);
        self.store.set(now_ms, SETTING, key, &m);
    }

    pub fn rules(&self) -> HashMap<String, String> {
        self.list::<Rule>(RULE).into_iter().map(|r| (r.id, r.category)).collect()
    }

    /// Final category of a transaction (override, then vendor rule, then dictionary).
    pub fn category_of(&self, t: &Txn, rules: &HashMap<String, String>) -> String {
        if !t.category.is_empty() {
            return t.category.clone();
        }
        if t.transfer {
            return "transfers".into();
        }
        if let Some(c) = rules.get(&t.vendor) {
            return c.clone();
        }
        if let Some(c) = builtin_category(&t.vendor) {
            // Money in from a shop is a refund, still that shop's category.
            return c.into();
        }
        let smart = crate::feature(self, "smart_categories");
        if let Some(c) = crate::categorize::guess_category(&t.payee, &t.memo, t.amount).filter(|_| smart) {
            return c.into();
        }
        // A vendor whose first word matches a vendor you've already sorted ("joe's pizza
        // downtown" after "joe's pizza") follows that rule.
        if let Some(first) = t.vendor.split(' ').next().filter(|w| smart && w.len() >= 4) {
            if let Some((_, c)) = rules.iter().find(|(k, _)| k.split(' ').next() == Some(first)) {
                return c.clone();
            }
        }
        if t.amount > 0 {
            "income".into()
        } else {
            "other".into()
        }
    }

    /// Move a vendor to a category. Every transaction from that vendor follows, past and
    /// future, except ones with their own override.
    pub fn move_vendor(&mut self, now_ms: u64, vendor: &str, category: &str) -> Vec<Op> {
        let r = Rule { id: vendor.into(), category: category.into(), name: display_name(vendor) };
        self.put(now_ms, RULE, vendor, &r)
    }

    /// Import rows into an account, skipping ones already present. Returns how many were new.
    pub fn import(&mut self, now_ms: u64, account: &str, rows: &[Imported]) -> usize {
        let existing: std::collections::HashSet<String> = self.list::<Txn>(TXN).into_iter().filter(|t| t.account == account).map(|t| t.external_id).collect();
        let mut n = 0;
        for r in rows {
            if existing.contains(&r.external_id) {
                continue;
            }
            let t = Txn {
                id: new_id(),
                account: account.into(),
                date: r.date.clone(),
                amount: r.amount,
                vendor: vendor_key(&r.payee),
                payee: r.payee.clone(),
                memo: r.memo.clone(),
                external_id: r.external_id.clone(),
                ..Default::default()
            };
            self.put(now_ms, TXN, &t.id.clone(), &t);
            n += 1;
        }
        n
    }

    pub fn accounts(&self) -> Vec<Account> {
        self.list(ACCOUNT)
    }

    /// Current value of an account: holdings for investment accounts, an estimate for
    /// property and vehicles, otherwise the last known balance.
    pub fn account_value(&self, a: &Account, today: &str, holdings: &BTreeMap<String, i64>) -> i64 {
        // The bank's own balance is authoritative for synced accounts.
        if a.source == "simplefin" {
            return a.balance;
        }
        // Investment accounts: holdings at current prices, plus any cash balance.
        if let Some(h) = holdings.get(&a.id) {
            return *h + a.balance;
        }
        if a.is_estimated_asset() && a.growth_rate != 0.0 && !a.balance_date.is_empty() {
            let days = crate::date::parse(today).unwrap_or(0) - crate::date::parse(&a.balance_date).unwrap_or(0);
            let years = days.max(0) as f64 / 365.25;
            return (a.balance as f64 * (1.0 + a.growth_rate / 100.0).powf(years)).round() as i64;
        }
        a.balance
    }

    pub fn holdings_by_account(&self) -> BTreeMap<String, i64> {
        let mut m = BTreeMap::new();
        for h in self.list::<Holding>(HOLDING) {
            *m.entry(h.account.clone()).or_insert(0) += h.value_minor();
        }
        m
    }

    /// Exchange rate to the base currency (1.0 if unknown or same).
    pub fn rate(&self, currency: &str) -> f64 {
        let base = self.base_currency();
        if currency.is_empty() || currency == base {
            return 1.0;
        }
        self.store.get(RATE, currency).and_then(|e| e.fields.get("value")).and_then(|v| v.value.as_f64()).unwrap_or(1.0)
    }

    pub fn base_currency(&self) -> String {
        self.setting("currency").and_then(|v| v.as_str().map(String::from)).unwrap_or_else(|| "USD".into())
    }

    /// Record today's net worth for the history chart (one point per day).
    pub fn snapshot(&mut self, now_ms: u64) {
        let today = crate::date::from_unix_ms(now_ms);
        let nw = crate::reports::net_worth(self, &today);
        let s = Snapshot { id: today.clone(), assets: nw.assets, liabilities: nw.liabilities, investments: nw.investments };
        if self.get::<Snapshot>(SNAPSHOT, &today).as_ref() != Some(&s) {
            self.put(now_ms, SNAPSHOT, &today, &s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_a_vendor_recategorizes_history() {
        let mut l = Ledger::with_defaults(1, 1000);
        let rows = crate::import::parse_any(
            "Date,Description,Amount\n2026-11-01,JOE'S DINER 1234 AUSTIN TX,-20.00\n2026-11-08,Joe's Diner 9981,-30.00\n2026-11-09,STARBUCKS 1,-5.00\n",
            &Default::default(),
        )
        .unwrap();
        assert_eq!(l.import(1000, "acc", &rows), 3);
        assert_eq!(l.import(1001, "acc", &rows), 0, "re-import adds nothing");
        let rules = l.rules();
        let txns: Vec<Txn> = l.list(TXN);
        // Smart categories guess "diner" is dining before any rule exists.
        assert!(txns.iter().filter(|t| t.vendor == "joe's diner").all(|t| l.category_of(t, &rules) == "dining"));
        l.move_vendor(2000, "joe's diner", "travel");
        let rules = l.rules();
        assert!(txns.iter().filter(|t| t.vendor == "joe's diner").all(|t| l.category_of(t, &rules) == "travel"));
        assert!(txns.iter().filter(|t| t.vendor == "starbucks").all(|t| l.category_of(t, &rules) == "coffee"));
        // With smart categories off, unknown vendors fall back to "other".
        l.set_setting(3000, "features", serde_json::json!({"smart_categories": false}));
        let unknown = Txn { vendor: "zq holdings".into(), payee: "ZQ HOLDINGS DINER".into(), amount: -100, ..Default::default() };
        assert_eq!(l.category_of(&unknown, &Default::default()), "other");
    }

    #[test]
    fn migration_adds_new_categories_but_keeps_deleted_ones_gone() {
        let mut l = Ledger::new(1);
        l.schema = 1;
        l.migrate(1000);
        assert!(l.get::<Category>(CATEGORY, "legal").is_some(), "v1 data gets the new categories");
        let mut l = Ledger::with_defaults(1, 1000);
        l.store.delete(2000, CATEGORY, "legal");
        l.schema = 1;
        l.migrate(3000);
        assert!(l.get::<Category>(CATEGORY, "legal").is_none(), "a deleted category stays deleted");
    }
}
