//! Realistic fake data for decoy mode and screenshots. Deterministic from a seed, so
//! the same decoy always looks the same, and it shifts with the calendar so it never
//! looks stale.

use crate::date;
use crate::ledger::{new_id, Ledger};
use crate::model::*;

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1).max(1) as u64)) as i64
    }
    pub fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[(self.next() % xs.len() as u64) as usize]
    }
}

/// Size of the fake household's finances.
#[derive(Clone, Copy)]
pub enum Profile {
    Modest,
    Comfortable,
}

/// Build a full ledger with about a year of believable activity ending `today`.
pub fn generate(node: u64, now_ms: u64, seed: u64, profile: Profile) -> Ledger {
    let mut r = Rng::new(seed);
    let mut l = Ledger::with_defaults(node, now_ms);
    let today = date::from_unix_ms(now_ms);
    let scale = match profile {
        Profile::Modest => 1.0,
        Profile::Comfortable => 2.3,
    };
    let s = |v: i64| (v as f64 * scale) as i64;
    let bank = r.pick(&["chase", "bofa", "wellsfargo", "capitalone", "ally"]).to_string();
    let broker = r.pick(&["fidelity", "schwab", "vanguard"]).to_string();
    let accounts = vec![
        Account {
            id: new_id(),
            name: "Everyday Checking".into(),
            kind: "checking".into(),
            subtype: "checking".into(),
            purpose: "spending".into(),
            apy: 0.01,
            currency: "USD".into(),
            balance: s(r.range(180_000, 640_000)),
            institution: bank.clone(),
            link: bank.clone(),
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "High-Yield Savings".into(),
            kind: "savings".into(),
            subtype: "hysa".into(),
            purpose: "emergency".into(),
            apy: 4.0,
            currency: "USD".into(),
            balance: s(r.range(800_000, 2_400_000)),
            institution: "ally".into(),
            link: "ally".into(),
            growth_rate: 4.0,
            contribution: s(25_000),
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "Rewards Card".into(),
            kind: "credit".into(),
            subtype: "credit_card".into(),
            currency: "USD".into(),
            balance: -s(r.range(40_000, 260_000)),
            institution: bank.clone(),
            link: bank.clone(),
            credit_limit: s(750_000),
            apr: 23.99,
            min_payment: s(3_500),
            due_day: 9,
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "Brokerage".into(),
            kind: "investment".into(),
            subtype: "brokerage".into(),
            currency: "USD".into(),
            balance: s(r.range(5_000, 60_000)),
            institution: broker.clone(),
            link: broker.clone(),
            source: "prices".into(),
            growth_rate: 7.0,
            contribution: s(30_000),
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "401(k)".into(),
            kind: "retirement".into(),
            subtype: "k401".into(),
            contributed: s(1_500_000),
            contributed_year: today.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0),
            contribution_pct: 8.0,
            match_pct: 4.0,
            currency: "USD".into(),
            balance: s(r.range(2_500_000, 9_000_000)),
            institution: broker.clone(),
            link: broker.clone(),
            growth_rate: 7.0,
            contribution: s(60_000),
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "Car".into(),
            kind: "vehicle".into(),
            subtype: "vehicle".into(),
            currency: "USD".into(),
            balance: s(r.range(1_200_000, 2_600_000)),
            balance_date: date::add_months(&today, -18),
            growth_rate: -12.0,
            ..Default::default()
        },
    ];
    for a in &accounts {
        l.put(now_ms, ACCOUNT, &a.id.clone(), a);
    }
    let checking = accounts[0].id.clone();
    let card = accounts[2].id.clone();
    let brokerage = accounts[3].id.clone();
    for (sym, name, qty, price, class) in [
        ("VTI", "Vanguard Total Stock Market ETF", r.range(20, 90), 29_000, "etf"),
        ("VXUS", "Vanguard Total International ETF", r.range(15, 70), 6_700, "etf"),
        ("AAPL", "Apple Inc.", r.range(5, 40), 23_000, "stock"),
        ("BND", "Vanguard Total Bond ETF", r.range(10, 60), 7_300, "etf"),
    ] {
        let qty = qty as f64 * scale;
        let price = price as f64 / 100.0 * (1.0 + (r.range(-80, 80) as f64) / 1000.0);
        let h = Holding {
            id: new_id(),
            account: brokerage.clone(),
            symbol: sym.into(),
            name: name.into(),
            quantity: qty.round(),
            price,
            price_date: today.clone(),
            cost_basis: (qty * price * 80.0) as i64,
            class: class.into(),
        };
        l.put(now_ms, HOLDING, &h.id.clone(), &h);
    }

    // The 401(k) holds index funds rather than a bare balance. Prices are fixed so the
    // random sequence (and every number after it) stays the same.
    let mut k401 = accounts[4].clone();
    let k_total = k401.balance;
    for (sym, name, share, price) in [
        ("FXAIX", "Fidelity 500 Index Fund", 60, 228.40),
        ("FTIHX", "Fidelity Total International Index Fund", 25, 16.10),
        ("FXNAX", "Fidelity U.S. Bond Index Fund", 15, 10.55),
    ] {
        let value = k_total as f64 * share as f64 / 100.0 / 100.0;
        let h = Holding {
            id: new_id(),
            account: k401.id.clone(),
            symbol: sym.into(),
            name: name.into(),
            quantity: (value / price * 1000.0).round() / 1000.0,
            price,
            price_date: today.clone(),
            cost_basis: (value * 100.0 * 0.82) as i64,
            class: "fund".into(),
        };
        l.put(now_ms, HOLDING, &h.id.clone(), &h);
    }
    k401.balance = 0;
    l.put(now_ms, ACCOUNT, &k401.id.clone(), &k401);

    // A year of activity.
    let start = date::parse(&date::add_months(&today, -12)).unwrap();
    let end = date::parse(&today).unwrap();
    let rent = s(r.range(140_000, 260_000)) / 100 * 100;
    let pay = s(r.range(210_000, 380_000)) / 100 * 100;
    let mut rows: Vec<(String, String, i64, String)> = Vec::new(); // account, date, amount, payee
    let mut push = |acc: &str, d: i64, amt: i64, p: &str| rows.push((acc.to_string(), date::format(d), amt, p.to_string()));
    let mut d = start;
    while d <= end {
        let (_, _, dom) = date::civil_from_days(d);
        let wd = date::weekday(d);
        if dom == 1 {
            push(&checking, d, -rent, "RENT PAYMENT ONLINE");
            push(&checking, d, -s(r.range(6_000, 14_000)), "PG&E WEB ONLINE");
        }
        if dom == 1 || dom == 15 {
            push(&checking, d, pay, "NORTHWIND LLC PAYROLL DIRECT DEP");
        }
        if dom == 4 {
            push(&card, d, -1549, "NETFLIX.COM");
            push(&card, d, -1199, "SPOTIFY USA");
            push(&checking, d, -s(7_999), "VERIZON WIRELESS");
        }
        if dom == 12 {
            push(&card, d, -299, "APPLE.COM/BILL ITUNES");
            push(&checking, d, -s(r.range(9_000, 16_000)), "GEICO AUTO PAY");
        }
        if dom == 20 {
            push(&checking, d, -s(r.range(30_000, 120_000)), "PAYMENT THANK YOU AUTOPAY");
        }
        if wd < 5 && r.chance(55) {
            push(&card, d, -r.range(375, 795), r.pick(&["STARBUCKS STORE 0412", "BLUE BOTTLE COFFEE", "DUNKIN #3391"]));
        }
        if r.chance(28) {
            push(&card, d, -s(r.range(2_800, 14_500)), r.pick(&["TRADER JOE'S #552", "WHOLEFDS MKT 1022", "SAFEWAY #1789", "COSTCO WHSE #0423"]));
        }
        if r.chance(22) {
            push(
                &card,
                d,
                -s(r.range(1_200, 6_800)),
                r.pick(&["CHIPOTLE 2231", "SWEETGREEN SOMA", "DOORDASH*THAI BASIL", "TST* LUCKY NOODLE", "SQ *TACO BAR"]),
            );
        }
        if r.chance(10) {
            push(&card, d, -s(r.range(1_200, 4_200)), r.pick(&["UBER *TRIP", "LYFT *RIDE", "SHELL OIL 57444", "CHEVRON 0091"]));
        }
        if r.chance(9) {
            push(&card, d, -s(r.range(1_500, 18_000)), r.pick(&["AMZN Mktp US*2K4L1", "TARGET 00012", "BEST BUY 00311", "IKEA EAST PALO ALTO"]));
        }
        if r.chance(3) {
            push(&card, d, -s(r.range(2_000, 9_000)), r.pick(&["AMC 3421 METREON", "STEAM PURCHASE", "TICKETMASTER"]));
        }
        if r.chance(2) {
            push(&card, d, -s(r.range(800, 6_000)), r.pick(&["CVS/PHARMACY #1123", "WALGREENS #4410"]));
        }
        if dom == 18 && r.chance(25) {
            push(&card, d, -s(r.range(18_000, 65_000)), r.pick(&["DELTA AIR 0062", "AIRBNB HMQ2", "MARRIOTT SAN DIEGO"]));
        }
        d += 1;
    }
    // A few recent events so Home has a story to tell: a one-off repair, money moved to
    // an account that isn't tracked here, and charges that haven't posted yet.
    push(&card, end - 6, -s(68_450), "MIDAS TIRE & AUTO REPAIR 1182");
    push(&checking, end - 4, -s(150_000), "ONLINE TRANSFER TO CREDIT UNION XXXX4410");
    push(&card, end, -s(6_499), "PROTONMAIL PREMIUM");
    let mut by_acc: std::collections::BTreeMap<String, Vec<crate::import::Imported>> = Default::default();
    for (i, (acc, dt, amt, p)) in rows.into_iter().enumerate() {
        by_acc.entry(acc).or_default().push(crate::import::Imported {
            date: dt,
            amount: amt,
            payee: p,
            memo: String::new(),
            external_id: format!("d{seed:x}-{i}"),
        });
    }
    for (acc, rows) in by_acc {
        l.import(now_ms, &acc, &rows);
    }
    let recent = date::format(end - 1);
    for mut t in l.list::<Txn>(TXN).into_iter().filter(|t| t.account == card && t.date >= recent) {
        t.pending = true;
        l.put(now_ms, TXN, &t.id.clone(), &t);
    }
    for (cat, amt) in [("groceries", 60_000), ("dining", 35_000), ("coffee", 8_000), ("shopping", 25_000), ("entertainment", 10_000), ("transport", 15_000)] {
        let b = Budget { id: new_id(), category: cat.into(), amount: s(amt), rollover: false, start: String::new() };
        l.put(now_ms, BUDGET, &b.id.clone(), &b);
    }
    // Net worth history, so the chart has a believable line.
    let nw = crate::reports::net_worth(&l, &today);
    for m in 0..12 {
        let day = date::add_months(&today, -m);
        let k = 1.0 - m as f64 * 0.012 + (r.range(-15, 15) as f64) / 1000.0;
        let snap =
            Snapshot { id: day.clone(), assets: (nw.assets as f64 * k) as i64, liabilities: nw.liabilities, investments: (nw.investments as f64 * k) as i64 };
        l.put(now_ms, SNAPSHOT, &day, &snap);
    }
    l.store.outbox.clear();
    l
}

/// Build a decoy from your real history: the same kinds of accounts, vendors and habits,
/// with every amount scaled to a smaller, believable life. Vendors in `exclude` (vendor
/// keys) never appear. Falls back to [`generate`] when there's too little history.
pub fn from_real(real: &Ledger, node: u64, now_ms: u64, seed: u64, exclude: &[String]) -> Ledger {
    let today = date::from_unix_ms(now_ms);
    let since = date::add_months(&today, -13);
    let skip = |vendor: &str| exclude.iter().any(|e| e.eq_ignore_ascii_case(vendor) || crate::categorize::vendor_key(e) == vendor);
    let real_txns: Vec<Txn> = real.list::<Txn>(TXN).into_iter().filter(|t| t.date >= since && !skip(&t.vendor)).collect();
    if real_txns.len() < 30 {
        return generate(node, now_ms, seed, Profile::Modest);
    }
    let mut r = Rng::new(seed);
    let mut l = Ledger::with_defaults(node, now_ms);
    // One scale for the whole life, so income, spending and balances stay consistent.
    let f = r.range(30, 55) as f64 / 100.0;
    let scale = |v: i64, r: &mut Rng| ((v as f64) * f * (1.0 + r.range(-12, 12) as f64 / 100.0)).round() as i64;
    let mut ids = std::collections::HashMap::new();
    let mut counts: std::collections::HashMap<&'static str, u32> = Default::default();
    for a in real.accounts().into_iter().filter(|a| !a.archived) {
        let base: &'static str = match a.kind.as_str() {
            "checking" => "Checking",
            "savings" => "Savings",
            "credit" => "Credit Card",
            "investment" => "Brokerage",
            "retirement" => "Retirement",
            "crypto" => "Crypto",
            "loan" => "Loan",
            "mortgage" => "Mortgage",
            "property" => "Home",
            "vehicle" => "Car",
            "cash" => "Cash",
            _ => "Account",
        };
        let n = counts.entry(base).or_insert(0);
        *n += 1;
        let id = new_id();
        ids.insert(a.id.clone(), id.clone());
        let fake = Account {
            id: id.clone(),
            name: if *n > 1 { format!("{base} {n}") } else { base.to_string() },
            balance: scale(a.balance, &mut r),
            credit_limit: (scale(a.credit_limit, &mut r) / 10_000) * 10_000,
            min_payment: scale(a.min_payment, &mut r),
            contribution: scale(a.contribution, &mut r),
            contributed: scale(a.contributed, &mut r),
            external_id: String::new(),
            source: if a.source == "simplefin" { String::new() } else { a.source.clone() },
            ..a
        };
        l.put(now_ms, ACCOUNT, &id, &fake);
    }
    for h in real.list::<Holding>(HOLDING) {
        let Some(acc) = ids.get(&h.account) else { continue };
        let q = (h.quantity * f).max(1.0).round();
        let fake = Holding { id: new_id(), account: acc.clone(), quantity: q, cost_basis: (h.cost_basis as f64 * f) as i64, ..h };
        l.put(now_ms, HOLDING, &fake.id.clone(), &fake);
    }
    for t in real_txns {
        let Some(acc) = ids.get(&t.account) else { continue };
        // Small everyday amounts (coffee, subscriptions) stay as they are; they'd look odd scaled.
        let amount = if t.amount.abs() < 3_000 { t.amount } else { scale(t.amount, &mut r) };
        let fake = Txn { id: new_id(), account: acc.clone(), amount, external_id: String::new(), memo: String::new(), random: String::new(), ..t };
        l.put(now_ms, TXN, &fake.id.clone(), &fake);
    }
    for rule in real.list::<Rule>(RULE).into_iter().filter(|x| !skip(&x.id)) {
        l.put(now_ms, RULE, &rule.id.clone(), &rule);
    }
    for b in real.list::<Budget>(BUDGET) {
        let fake = Budget { id: new_id(), amount: (scale(b.amount, &mut r) / 1_000).max(1) * 1_000, ..b };
        l.put(now_ms, BUDGET, &fake.id.clone(), &fake);
    }
    for sn in real.list::<Snapshot>(SNAPSHOT) {
        let fake = Snapshot { assets: scale(sn.assets, &mut r), liabilities: scale(sn.liabilities, &mut r), investments: scale(sn.investments, &mut r), ..sn };
        l.put(now_ms, SNAPSHOT, &fake.id.clone(), &fake);
    }
    if let Some(mut p) = real.setting("profile") {
        if let Some(inc) = p.get("income").and_then(|v| v.as_i64()) {
            p["income"] = serde_json::json!((inc as f64 * f).round() as i64);
        }
        l.set_setting(now_ms, "profile", p);
    }
    for k in ["base_currency", "include_random", "inflation_assumptions", "standards"] {
        if let Some(v) = real.setting(k) {
            l.set_setting(now_ms, k, v);
        }
    }
    l.store.outbox.clear();
    l
}

/// Move a real-history decoy's dates forward by `days`, so it never looks stale.
pub fn shift_days(l: &mut Ledger, now_ms: u64, days: i64) {
    if days <= 0 {
        return;
    }
    let shift = |d: &str| date::parse(d).map_or_else(|| d.to_string(), |x| date::format(x + days));
    for t in l.list::<Txn>(TXN) {
        let mut m = serde_json::Map::new();
        m.insert("date".into(), serde_json::json!(shift(&t.date)));
        l.patch(now_ms, TXN, &t.id, &m);
    }
    for a in l.accounts().into_iter().filter(|a| !a.balance_date.is_empty()) {
        let mut m = serde_json::Map::new();
        m.insert("balance_date".into(), serde_json::json!(shift(&a.balance_date)));
        l.patch(now_ms, ACCOUNT, &a.id, &m);
    }
    for sn in l.list::<Snapshot>(SNAPSHOT) {
        let id = shift(&sn.id);
        l.delete(now_ms, SNAPSHOT, &sn.id);
        l.put(now_ms, SNAPSHOT, &id.clone(), &Snapshot { id, ..sn });
    }
    l.store.outbox.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decoy_is_believable() {
        let now = 1_796_000_000_000; // late 2026
        let l = generate(7, now, 42, Profile::Modest);
        let today = date::from_unix_ms(now);
        let nw = crate::reports::net_worth(&l, &today);
        assert!(nw.net > 0);
        let txns: Vec<Txn> = l.list(TXN);
        assert!(txns.len() > 300, "{}", txns.len());
        let rec = crate::reports::recurring(&l, &today);
        assert!(rec.iter().any(|r| r.vendor == "netflix"));
        let s = crate::reports::spending(&l, &date::add_months(&today, -1), &today, 5);
        assert!(s.spent > 0 && s.income > 0);
        // Same seed, same story.
        let l2 = generate(7, now, 42, Profile::Modest);
        assert_eq!(l2.list::<Txn>(TXN).len(), txns.len());
    }

    #[test]
    fn decoy_from_real_hides_excluded_vendors_and_scales() {
        let now = 1_796_000_000_000;
        let real = generate(7, now, 42, Profile::Comfortable);
        let d = from_real(&real, 7, now, 9, &["netflix".to_string(), "Trader Joe's".to_string()]);
        let txns: Vec<Txn> = d.list(TXN);
        assert!(txns.len() > 200);
        assert!(txns.iter().all(|t| t.vendor != "netflix" && t.vendor != "trader joe's"));
        assert!(txns.iter().any(|t| t.vendor == "spotify"));
        let today = date::from_unix_ms(now);
        let (rn, dn) = (crate::reports::net_worth(&real, &today).net, crate::reports::net_worth(&d, &today).net);
        assert!(dn < rn * 7 / 10 && dn > 0, "{dn} vs {rn}");
        // No real ids or account names carry over.
        let real_ids: std::collections::HashSet<String> = real.list::<Txn>(TXN).into_iter().map(|t| t.id).collect();
        assert!(txns.iter().all(|t| !real_ids.contains(&t.id)));
        assert!(d.accounts().iter().all(|a| a.name != "Everyday Checking"));
    }
}
