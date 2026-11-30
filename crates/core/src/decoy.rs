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
            currency: "USD".into(),
            balance: -s(r.range(40_000, 260_000)),
            institution: bank.clone(),
            link: bank.clone(),
            ..Default::default()
        },
        Account {
            id: new_id(),
            name: "Brokerage".into(),
            kind: "investment".into(),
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
}
