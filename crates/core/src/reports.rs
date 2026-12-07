//! Reports: net worth, spending, biggest payments, budgets, recurring charges, forecasts.

use crate::date;
use crate::ledger::Ledger;
use crate::model::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct NetWorth {
    pub net: i64,
    pub assets: i64,
    pub liabilities: i64,
    pub investments: i64,
    pub cash: i64,
    pub property: i64,
    /// Money in pre-tax accounts (401(k), traditional IRA, ...): income tax is still owed on it.
    pub pre_tax: i64,
    /// What you own, split by account group, tax treatment and how fast it can be spent.
    /// Each slice lists the account ids in it. Debts are in `liabilities`.
    pub by_type: Vec<Slice>,
    pub by_tax: Vec<Slice>,
    pub by_access: Vec<Slice>,
    /// Accounts whose type was guessed and not yet confirmed.
    pub needs_type: usize,
    pub accounts: Vec<AccountValue>,
}

#[derive(Debug, Default, Serialize, PartialEq, Clone)]
pub struct Slice {
    pub key: String,
    pub value: i64,
    pub accounts: Vec<String>,
}

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct AccountValue {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// The type it counts as (confirmed, or guessed when `needs_type`).
    pub subtype: String,
    pub group: String,
    pub tax: String,
    pub access: String,
    pub purpose: String,
    pub needs_type: bool,
    pub value: i64,
    pub estimated: bool,
}

fn add_slice(v: &mut Vec<Slice>, order: &[&str], key: &str, value: i64, id: &str) {
    if !v.iter().any(|s| s.key == key) {
        v.push(Slice { key: key.into(), ..Default::default() });
        v.sort_by_key(|s| order.iter().position(|o| *o == s.key).unwrap_or(99));
    }
    let s = v.iter_mut().find(|s| s.key == key).unwrap();
    s.value += value;
    s.accounts.push(id.to_string());
}

pub fn net_worth(l: &Ledger, today: &str) -> NetWorth {
    let holdings = l.holdings_by_account();
    let mut nw = NetWorth::default();
    for a in l.accounts().into_iter().filter(|a| !a.archived) {
        if a.hidden {
            continue; // "Hide from totals"
        }
        let v = (l.account_value(&a, today, &holdings) as f64 * l.rate(&a.currency)).round() as i64;
        if a.is_liability() || v < 0 {
            nw.liabilities += -v.abs();
        } else {
            nw.assets += v;
        }
        if a.is_investment() {
            nw.investments += v;
        } else if a.is_estimated_asset() {
            nw.property += v;
        } else if !a.is_liability() {
            nw.cash += v;
        }
        let ty = crate::acct_types::effective(&a);
        let needs = crate::acct_types::needs_type(&a);
        if !a.is_liability() && v > 0 {
            add_slice(&mut nw.by_type, &["cash", "investments", "retirement", "property"], ty.group, v, &a.id);
            add_slice(&mut nw.by_tax, &["cash", "taxable", "pre_tax", "tax_free", "property"], ty.tax, v, &a.id);
            add_slice(&mut nw.by_access, &["now", "days", "retirement", "hard"], ty.access, v, &a.id);
            if ty.tax == "pre_tax" {
                nw.pre_tax += v;
            }
        }
        nw.needs_type += needs as usize;
        nw.accounts.push(AccountValue {
            estimated: a.is_estimated_asset() && a.growth_rate != 0.0,
            purpose: crate::acct_types::purpose_of(&a).into(),
            subtype: ty.id.into(),
            group: ty.group.into(),
            tax: ty.tax.into(),
            access: ty.access.into(),
            needs_type: needs,
            id: a.id,
            name: a.name,
            kind: a.kind,
            value: v,
        });
    }
    nw.net = nw.assets + nw.liabilities;
    nw.accounts.sort_by(|a, b| b.value.abs().cmp(&a.value.abs()));
    nw
}

#[derive(Debug, Default, Serialize)]
pub struct Spending {
    pub from: String,
    pub to: String,
    pub spent: i64,
    pub income: i64,
    pub net: i64,
    pub by_category: Vec<Bucket>,
    pub by_vendor: Vec<Bucket>,
    pub biggest: Vec<TxnView>,
    /// Random (one-off or unusually large) charges in the range.
    pub random: i64,
    pub random_count: u32,
    /// Whether random charges are counted in the totals above.
    pub random_included: bool,
}

#[derive(Debug, Default, Serialize, Clone)]
pub struct Bucket {
    pub id: String,
    pub name: String,
    pub amount: i64,
    pub count: u32,
    pub color: String,
    pub category: String,
}

#[derive(Debug, Default, Serialize, Clone)]
pub struct TxnView {
    #[serde(flatten)]
    pub txn: Txn,
    pub category_final: String,
    pub vendor_name: String,
    #[serde(default)]
    pub is_random: bool,
}

/// Whether random charges count toward spending (Settings toggle, on by default).
pub fn include_random(l: &Ledger) -> bool {
    !crate::feature(l, "random_detection") || l.setting("include_random").and_then(|v| v.as_bool()).unwrap_or(true)
}

/// Charges that don't fit your pattern: a one-time vendor with a large amount, or a usual
/// vendor at several times its normal amount. A transaction's `random` field overrides.
pub fn random_ids(l: &Ledger) -> std::collections::HashSet<String> {
    // Reports call this many times per screen; cache it until the data changes.
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(String, std::collections::HashSet<String>)>> = const { std::cell::RefCell::new(None) };
    }
    let key = format!(
        "{}:{:?}:{}:{}",
        l.store.node,
        l.store.clock,
        l.store.entities.get(TXN).map_or(0, |m| m.len()),
        l.store.entities.get(RULE).map_or(0, |m| m.len())
    );
    if let Some(hit) = CACHE.with(|c| c.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| v.clone())) {
        return hit;
    }
    let out = if crate::feature(l, "random_detection") {
        compute_random_ids(l)
    } else {
        l.list::<Txn>(TXN).into_iter().filter(|t| t.random == "yes").map(|t| t.id).collect()
    };
    CACHE.with(|c| *c.borrow_mut() = Some((key, out.clone())));
    out
}

fn compute_random_ids(l: &Ledger) -> std::collections::HashSet<String> {
    let rules = l.rules();
    let txns: Vec<Txn> = l.list::<Txn>(TXN).into_iter().filter(|t| t.amount < 0 && !t.transfer).collect();
    let mut amounts: Vec<i64> = txns.iter().map(|t| -t.amount).collect();
    amounts.sort_unstable();
    let median_all = amounts.get(amounts.len() / 2).copied().unwrap_or(0);
    let mut by_vendor: HashMap<&str, Vec<&Txn>> = HashMap::new();
    for t in &txns {
        by_vendor.entry(t.vendor.as_str()).or_default().push(t);
    }
    let mut out = std::collections::HashSet::new();
    for t in &txns {
        match t.random.as_str() {
            "yes" => {
                out.insert(t.id.clone());
                continue;
            }
            "no" => continue,
            _ => {}
        }
        let amt = -t.amount;
        let cat = l.category_of(t, &rules);
        if amt < 4_000 || matches!(cat.as_str(), "housing" | "taxes" | "transfers" | "income" | "insurance" | "utilities" | "debt" | "childcare") {
            continue;
        }
        let near: Vec<i64> = by_vendor[t.vendor.as_str()]
            .iter()
            .filter(|o| o.id != t.id && date::parse(&o.date).zip(date::parse(&t.date)).is_some_and(|(a, b)| (a - b).abs() <= 365))
            .map(|o| -o.amount)
            .collect();
        let random = if near.is_empty() {
            amt >= (median_all * 2).max(7_500)
        } else if near.len() >= 3 {
            let mut v = near.clone();
            v.sort_unstable();
            amt >= v[v.len() / 2] * 3 && amt - v[v.len() / 2] >= 5_000
        } else {
            false
        };
        if random {
            out.insert(t.id.clone());
        }
    }
    out
}

fn in_range(d: &str, from: &str, to: &str) -> bool {
    d >= from && d <= to
}

/// Spending between two dates (inclusive). Transfers are excluded; refunds reduce spending.
/// Spending per day (same rules as `spending`: no income, transfers or hidden accounts).
pub fn daily_spend(l: &Ledger, from: &str, to: &str) -> BTreeMap<String, i64> {
    let rules = l.rules();
    let cats: HashMap<String, Category> = l.list::<Category>(CATEGORY).into_iter().map(|c| (c.id.clone(), c)).collect();
    let hidden: std::collections::HashSet<String> = l.accounts().into_iter().filter(|a| a.hidden).map(|a| a.id).collect();
    let randoms = random_ids(l);
    let with_random = include_random(l);
    let mut out = BTreeMap::new();
    for t in l.list::<Txn>(TXN) {
        if !in_range(&t.date, from, to) || hidden.contains(&t.account) || (!with_random && randoms.contains(&t.id)) {
            continue;
        }
        let c = cats.get(&l.category_of(&t, &rules));
        if c.is_some_and(|c| c.excluded || c.income) {
            continue;
        }
        *out.entry(t.date.clone()).or_insert(0) += -t.amount;
    }
    out
}

pub fn spending(l: &Ledger, from: &str, to: &str, top: usize) -> Spending {
    spending_where(l, from, to, top, &|_| true)
}

/// `spending`, counting only the transactions `keep` accepts (e.g. posted or pending only).
pub fn spending_where(l: &Ledger, from: &str, to: &str, top: usize, keep: &dyn Fn(&Txn) -> bool) -> Spending {
    let rules = l.rules();
    let cats: HashMap<String, Category> = l.list::<Category>(CATEGORY).into_iter().map(|c| (c.id.clone(), c)).collect();
    let mut s = Spending { from: from.into(), to: to.into(), ..Default::default() };
    let mut by_cat: BTreeMap<String, Bucket> = BTreeMap::new();
    let mut by_vendor: BTreeMap<String, Bucket> = BTreeMap::new();
    let mut outflows = Vec::new();
    let hidden: std::collections::HashSet<String> = l.accounts().into_iter().filter(|a| a.hidden).map(|a| a.id).collect();
    let randoms = random_ids(l);
    s.random_included = include_random(l);
    for t in l.list::<Txn>(TXN) {
        if !in_range(&t.date, from, to) || hidden.contains(&t.account) || !keep(&t) {
            continue;
        }
        let is_random = randoms.contains(&t.id);
        if is_random {
            s.random += -t.amount;
            s.random_count += 1;
            if !s.random_included {
                continue;
            }
        }
        let cid = l.category_of(&t, &rules);
        let c = cats.get(&cid);
        if c.is_some_and(|c| c.excluded) {
            continue;
        }
        if c.is_some_and(|c| c.income) {
            s.income += t.amount;
            continue;
        }
        let amt = -t.amount; // spending is positive in reports
        s.spent += amt;
        let b = by_cat.entry(cid.clone()).or_insert_with(|| Bucket {
            id: cid.clone(),
            name: c.map(|c| c.name.clone()).unwrap_or_else(|| cid.clone()),
            color: c.map(|c| c.color.clone()).unwrap_or_default(),
            category: cid.clone(),
            ..Default::default()
        });
        b.amount += amt;
        b.count += 1;
        let v = by_vendor.entry(t.vendor.clone()).or_insert_with(|| Bucket {
            id: t.vendor.clone(),
            name: crate::categorize::display_name(&t.vendor),
            category: cid.clone(),
            color: c.map(|c| c.color.clone()).unwrap_or_default(),
            ..Default::default()
        });
        v.amount += amt;
        v.count += 1;
        if t.amount < 0 {
            outflows.push(TxnView { vendor_name: crate::categorize::display_name(&t.vendor), category_final: cid, is_random, txn: t });
        }
    }
    s.net = s.income - s.spent;
    s.by_category = by_cat.into_values().filter(|b| b.amount != 0).collect();
    s.by_category.sort_by(|a, b| b.amount.cmp(&a.amount));
    s.by_vendor = by_vendor.into_values().filter(|b| b.amount > 0).collect();
    s.by_vendor.sort_by(|a, b| b.amount.cmp(&a.amount));
    s.by_vendor.truncate(top.max(10));
    outflows.sort_by_key(|a| a.txn.amount);
    outflows.truncate(top);
    s.biggest = outflows;
    s
}

#[derive(Debug, Default, Serialize)]
pub struct MonthPoint {
    pub month: String,
    pub spent: i64,
    pub income: i64,
}

/// Spending and income per month for the last `n` months up to `today`.
pub fn monthly(l: &Ledger, today: &str, n: i32) -> Vec<MonthPoint> {
    (0..n)
        .rev()
        .map(|i| {
            let first = format!("{}-01", date::month_of(&date::add_months(&format!("{}-01", date::month_of(today)), -i)));
            let last = date::format(date::parse(&date::add_months(&first, 1)).unwrap() - 1);
            let s = spending(l, &first, &last, 0);
            MonthPoint { month: date::month_of(&first).into(), spent: s.spent, income: s.income }
        })
        .collect()
}

#[derive(Debug, Default, Serialize)]
pub struct BudgetStatus {
    pub id: String,
    pub category: String,
    pub name: String,
    pub color: String,
    pub limit: i64,
    pub carried: i64,
    pub spent: i64,
    pub remaining: i64,
    /// Expected spend by now at an even pace, to flag "ahead of pace".
    pub pace: i64,
    pub over: bool,
}

fn month_bounds(month: &str) -> (String, String) {
    let first = format!("{month}-01");
    let last = date::format(date::parse(&date::add_months(&first, 1)).unwrap() - 1);
    (first, last)
}

pub fn budgets(l: &Ledger, month: &str, today: &str) -> Vec<BudgetStatus> {
    let (first, last) = month_bounds(month);
    let s = spending(l, &first, &last, 0);
    let spent: HashMap<&str, i64> = s.by_category.iter().map(|b| (b.id.as_str(), b.amount)).collect();
    let cats: HashMap<String, Category> = l.list::<Category>(CATEGORY).into_iter().map(|c| (c.id.clone(), c)).collect();
    let dim = (date::parse(&last).unwrap() - date::parse(&first).unwrap() + 1) as f64;
    let elapsed = if today >= last.as_str() {
        dim
    } else if today < first.as_str() {
        0.0
    } else {
        (date::parse(today).unwrap() - date::parse(&first).unwrap() + 1) as f64
    };
    let mut out: Vec<BudgetStatus> = l
        .list::<Budget>(BUDGET)
        .into_iter()
        .filter(|b| b.start.is_empty() || b.start.as_str() <= month)
        .map(|b| {
            // Rollover: unspent (or overspent) amounts from previous months carry forward, up to 12 months.
            let mut carried = 0;
            if b.rollover {
                for i in 1..=12 {
                    let m = date::month_of(&date::add_months(&first, -i)).to_string();
                    if !b.start.is_empty() && m < b.start {
                        break;
                    }
                    let (f, t) = month_bounds(&m);
                    let sp = spending(l, &f, &t, 0).by_category.iter().find(|x| x.id == b.category).map_or(0, |x| x.amount);
                    carried += b.amount - sp;
                }
            }
            let sp = *spent.get(b.category.as_str()).unwrap_or(&0);
            let c = cats.get(&b.category);
            let limit = b.amount + carried;
            BudgetStatus {
                name: c.map(|c| c.name.clone()).unwrap_or_else(|| b.category.clone()),
                color: c.map(|c| c.color.clone()).unwrap_or_default(),
                category: b.category,
                id: b.id,
                limit: b.amount,
                carried,
                spent: sp,
                remaining: limit - sp,
                pace: (limit as f64 * elapsed / dim).round() as i64,
                over: sp > limit,
            }
        })
        .collect();
    out.sort_by(|a, b| (b.spent as f64 / b.limit.max(1) as f64).total_cmp(&(a.spent as f64 / a.limit.max(1) as f64)));
    out
}

#[derive(Debug, Default, Serialize, Clone)]
pub struct Recurring {
    pub vendor: String,
    pub name: String,
    pub amount: i64,
    pub every_days: i64,
    pub last: String,
    pub next: String,
    pub yearly: i64,
    pub category: String,
}

/// Find subscriptions and bills: a vendor charged at least 3 times at a regular interval
/// (weekly, monthly, yearly) with similar amounts.
pub fn recurring(l: &Ledger, today: &str) -> Vec<Recurring> {
    let rules = l.rules();
    let mut by_vendor: BTreeMap<String, Vec<Txn>> = BTreeMap::new();
    let since = date::add_months(today, -14);
    for t in l.list::<Txn>(TXN) {
        if t.amount < 0 && t.date >= since && !t.transfer {
            by_vendor.entry(t.vendor.clone()).or_default().push(t);
        }
    }
    let mut out = Vec::new();
    for (vendor, mut ts) in by_vendor {
        if ts.len() < 3 {
            continue;
        }
        ts.sort_by(|a, b| a.date.cmp(&b.date));
        let days: Vec<i64> = ts.iter().map(|t| date::parse(&t.date).unwrap_or(0)).collect();
        let mut gaps: Vec<i64> = days.windows(2).map(|w| w[1] - w[0]).collect();
        gaps.sort();
        let median = gaps[gaps.len() / 2];
        let period = [7, 14, 30, 91, 365].into_iter().find(|p| (median - p).abs() <= p / 7 + 2);
        let Some(period) = period else { continue };
        let regular = gaps.iter().filter(|g| (**g - period).abs() <= period / 7 + 3).count() * 3 >= gaps.len() * 2;
        let mut amts: Vec<i64> = ts.iter().map(|t| -t.amount).collect();
        amts.sort();
        let typical = amts[amts.len() / 2];
        let similar = amts.iter().filter(|a| (**a - typical).abs() * 5 <= typical).count() * 3 >= amts.len() * 2;
        if !regular || !similar {
            continue;
        }
        let last = ts.last().unwrap();
        let next = date::format(date::parse(&last.date).unwrap() + period);
        // Stopped subscriptions aren't recurring anymore.
        if date::parse(today).unwrap() - date::parse(&last.date).unwrap() > period * 2 {
            continue;
        }
        out.push(Recurring {
            name: crate::categorize::display_name(&vendor),
            category: l.category_of(last, &rules),
            vendor,
            amount: typical,
            every_days: period,
            last: last.date.clone(),
            next,
            yearly: typical * 365 / period,
        });
    }
    out.sort_by(|a, b| b.yearly.cmp(&a.yearly));
    out
}

#[derive(Debug, Default, Serialize)]
pub struct ForecastPoint {
    pub year: i32,
    pub low: i64,
    pub expected: i64,
    pub high: i64,
}

#[derive(Debug, Default, Serialize)]
pub struct Forecast {
    pub monthly_savings: i64,
    pub points: Vec<ForecastPoint>,
}

fn default_rate(kind: &str) -> f64 {
    match kind {
        "investment" | "retirement" => 6.0,
        "crypto" => 8.0,
        "savings" => 3.0,
        "property" => 3.5,
        "vehicle" => -12.0,
        "mortgage" | "loan" | "credit" => 0.0,
        _ => 0.0,
    }
}

/// Predicted net worth for each of the next `years`, in three scenarios (growth rates
/// 3 points lower and higher). Uses each account's growth rate and monthly contribution,
/// and the average of the last 6 months' savings for cash.
pub fn forecast(l: &Ledger, today: &str, years: i32) -> Forecast {
    let holdings = l.holdings_by_account();
    let months = monthly(l, today, 7);
    let completed = &months[..months.len() - 1];
    let savings = if completed.is_empty() { 0 } else { completed.iter().map(|m| m.income - m.spent).sum::<i64>() / completed.len() as i64 };
    let contributions: i64 = l.accounts().iter().map(|a| a.contribution).sum();
    // Cash grows by what's saved and not already counted as an account contribution.
    let cash_growth = (savings - contributions).max(0);
    let accounts: Vec<(f64, f64, f64)> = l
        .accounts()
        .into_iter()
        .filter(|a| !a.archived)
        .map(|a| {
            let v = l.account_value(&a, today, &holdings) as f64 * l.rate(&a.currency);
            let r = if a.growth_rate != 0.0 { a.growth_rate } else { default_rate(&a.kind) };
            (v, r, a.contribution as f64)
        })
        .collect();
    let mut points = Vec::new();
    for y in 0..=years {
        let mut row = [0f64; 3];
        for (i, delta) in [-3.0, 0.0, 3.0].into_iter().enumerate() {
            let mut total = cash_growth as f64 * 12.0 * y as f64;
            for (v, r, c) in &accounts {
                let rate = if *r == 0.0 { 0.0 } else { r + delta };
                let m = (1.0 + rate / 100.0).powf(1.0 / 12.0) - 1.0;
                let n = (y * 12) as f64;
                let grown = v * (1.0 + m).powf(n);
                let contrib = if m.abs() < 1e-12 { c * n } else { c * (((1.0 + m).powf(n) - 1.0) / m) };
                total += grown + contrib;
            }
            row[i] = total;
        }
        points.push(ForecastPoint { year: y, low: row[0].round() as i64, expected: row[1].round() as i64, high: row[2].round() as i64 });
    }
    Forecast { monthly_savings: savings, points }
}

#[derive(Debug, Serialize)]
pub struct Insight {
    pub kind: String,
    pub text: String,
    pub amount: i64,
}

/// Plain-language highlights for the overview.
pub fn insights(l: &Ledger, today: &str) -> Vec<Insight> {
    let mut out = Vec::new();
    let month = date::month_of(today);
    for b in budgets(l, month, today) {
        if b.over {
            out.push(Insight { kind: "over".into(), text: format!("{} is over budget", b.name), amount: b.spent - b.limit - b.carried });
        } else if b.spent > b.pace && b.pace > 0 && b.spent * 10 > b.limit * 6 {
            out.push(Insight { kind: "pace".into(), text: format!("{} is ahead of pace", b.name), amount: b.spent - b.pace });
        }
    }
    let m = monthly(l, today, 4);
    if m.len() == 4 {
        let avg = (m[0].spent + m[1].spent + m[2].spent) / 3;
        if avg > 0 && m[3].spent > avg * 12 / 10 {
            out.push(Insight { kind: "spend".into(), text: "Spending this month is above your 3-month average".into(), amount: m[3].spent - avg });
        }
    }
    let rec = recurring(l, today);
    let yearly: i64 = rec.iter().filter(|r| r.category == "subscriptions").map(|r| r.yearly).sum();
    if yearly > 0 {
        out.push(Insight { kind: "subs".into(), text: "Subscriptions cost per year".into(), amount: yearly });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Ledger;

    fn sample() -> Ledger {
        let mut l = Ledger::with_defaults(1, 1);
        let acc = Account { id: "chk".into(), name: "Checking".into(), kind: "checking".into(), balance: 500_000, ..Default::default() };
        l.put(1, ACCOUNT, "chk", &acc);
        let card = Account { id: "cc".into(), name: "Card".into(), kind: "credit".into(), balance: -120_000, ..Default::default() };
        l.put(1, ACCOUNT, "cc", &card);
        let mut rows = Vec::new();
        for m in 1..=11 {
            rows.push(crate::import::Imported { date: format!("2026-{m:02}-03"), amount: -1599, payee: "NETFLIX.COM".into(), ..Default::default() });
            rows.push(crate::import::Imported { date: format!("2026-{m:02}-01"), amount: -200_000, payee: "Rent".into(), ..Default::default() });
            rows.push(crate::import::Imported { date: format!("2026-{m:02}-15"), amount: 450_000, payee: "ACME PAYROLL".into(), ..Default::default() });
        }
        rows.push(crate::import::Imported { date: "2026-11-10".into(), amount: -8_000, payee: "Starbucks 22".into(), ..Default::default() });
        for (i, r) in rows.iter_mut().enumerate() {
            r.external_id = format!("x{i}");
        }
        l.import(2, "chk", &rows);
        l.put(3, BUDGET, "b1", &Budget { id: "b1".into(), category: "coffee".into(), amount: 5_000, ..Default::default() });
        l
    }

    #[test]
    fn net_worth_and_spending() {
        let l = sample();
        let nw = net_worth(&l, "2026-11-30");
        assert_eq!(nw.assets, 500_000);
        assert_eq!(nw.liabilities, -120_000);
        assert_eq!(nw.net, 380_000);
        let s = spending(&l, "2026-11-01", "2026-11-30", 5);
        assert_eq!(s.income, 450_000);
        assert_eq!(s.spent, 200_000 + 1599 + 8000);
        assert_eq!(s.by_category[0].id, "housing");
        assert_eq!(s.biggest[0].txn.amount, -200_000);
    }

    #[test]
    fn budgets_and_recurring() {
        let l = sample();
        let b = budgets(&l, "2026-11", "2026-11-30");
        assert_eq!(b[0].spent, 8000);
        assert!(b[0].over);
        let r = recurring(&l, "2026-11-30");
        let netflix = r.iter().find(|r| r.vendor == "netflix").expect("netflix detected");
        assert_eq!(netflix.amount, 1599);
        assert_eq!(netflix.every_days, 30);
        assert!(insights(&l, "2026-11-30").iter().any(|i| i.kind == "over"));
    }

    #[test]
    fn forecast_grows_investments() {
        let mut l = Ledger::new(1);
        l.put(
            1,
            ACCOUNT,
            "inv",
            &Account { id: "inv".into(), kind: "investment".into(), balance: 1_000_000, growth_rate: 7.0, contribution: 50_000, ..Default::default() },
        );
        let f = forecast(&l, "2026-11-30", 10);
        let p10 = &f.points[10];
        assert!(p10.low < p10.expected && p10.expected < p10.high);
        // 10k at 7% for 10y ~ 19.7k, plus 500/mo ~ 86.5k
        assert!((p10.expected - 10_620_000).abs() < 300_000, "{}", p10.expected);
    }
}
