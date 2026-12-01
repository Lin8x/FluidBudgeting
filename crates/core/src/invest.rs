//! Investments, account by account: what you own, how it's mixed, what it costs, a plan
//! built from your profile, ideas to improve it, and headlines about what you own.
//!
//! Nothing here is financial advice. The plan follows common rules of thumb (age-based stock
//! share, low-cost index funds, the usual order of saving) and says so.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{json, Value};

use crate::brief::{bad, cents, good};
use crate::date;
use crate::econ;
use crate::ledger::Ledger;
use crate::model::*;

pub const DISCLAIMER: &str =
    "General education based on common rules of thumb, not financial advice. Consider a fee-only fiduciary adviser for advice on your situation.";

/// Asset groups, in display order.
pub const ASSETS: &[(&str, &str)] = &[
    ("us_stock", "U.S. stocks"),
    ("intl_stock", "International stocks"),
    ("bond", "Bonds"),
    ("real_estate", "Real estate"),
    ("crypto", "Crypto"),
    ("cash", "Cash"),
    ("other", "Other"),
];

/// Well-known funds: (symbol, asset group, yearly expense ratio %).
const FUNDS: &[(&str, &str, f64)] = &[
    ("VTI", "us_stock", 0.03),
    ("VOO", "us_stock", 0.03),
    ("SPY", "us_stock", 0.0945),
    ("IVV", "us_stock", 0.03),
    ("SPLG", "us_stock", 0.02),
    ("ITOT", "us_stock", 0.03),
    ("SCHB", "us_stock", 0.03),
    ("SCHX", "us_stock", 0.03),
    ("FSKAX", "us_stock", 0.015),
    ("FXAIX", "us_stock", 0.015),
    ("FZROX", "us_stock", 0.0),
    ("SWTSX", "us_stock", 0.03),
    ("SWPPX", "us_stock", 0.02),
    ("VTSAX", "us_stock", 0.04),
    ("VFIAX", "us_stock", 0.04),
    ("QQQ", "us_stock", 0.20),
    ("QQQM", "us_stock", 0.15),
    ("VUG", "us_stock", 0.04),
    ("VTV", "us_stock", 0.04),
    ("SCHD", "us_stock", 0.06),
    ("VIG", "us_stock", 0.05),
    ("VYM", "us_stock", 0.06),
    ("IWM", "us_stock", 0.19),
    ("VB", "us_stock", 0.05),
    ("VO", "us_stock", 0.04),
    ("DIA", "us_stock", 0.16),
    ("RSP", "us_stock", 0.20),
    ("VGT", "us_stock", 0.09),
    ("XLK", "us_stock", 0.08),
    ("SMH", "us_stock", 0.35),
    ("SOXX", "us_stock", 0.35),
    ("ARKK", "us_stock", 0.75),
    ("JEPI", "us_stock", 0.35),
    ("VXUS", "intl_stock", 0.05),
    ("VEA", "intl_stock", 0.05),
    ("VWO", "intl_stock", 0.07),
    ("IXUS", "intl_stock", 0.07),
    ("IEFA", "intl_stock", 0.07),
    ("IEMG", "intl_stock", 0.09),
    ("EFA", "intl_stock", 0.32),
    ("EEM", "intl_stock", 0.70),
    ("SCHF", "intl_stock", 0.03),
    ("SPDW", "intl_stock", 0.03),
    ("FTIHX", "intl_stock", 0.06),
    ("FZILX", "intl_stock", 0.0),
    ("VTIAX", "intl_stock", 0.09),
    ("BND", "bond", 0.03),
    ("AGG", "bond", 0.03),
    ("BNDX", "bond", 0.07),
    ("SCHZ", "bond", 0.03),
    ("VBTLX", "bond", 0.04),
    ("FXNAX", "bond", 0.025),
    ("TLT", "bond", 0.15),
    ("IEF", "bond", 0.15),
    ("SHY", "bond", 0.15),
    ("VGSH", "bond", 0.04),
    ("TIP", "bond", 0.18),
    ("VTIP", "bond", 0.04),
    ("MUB", "bond", 0.05),
    ("LQD", "bond", 0.14),
    ("HYG", "bond", 0.49),
    ("JNK", "bond", 0.40),
    ("SGOV", "cash", 0.09),
    ("BIL", "cash", 0.1356),
    ("SPAXX", "cash", 0.0),
    ("FDRXX", "cash", 0.0),
    ("VMFXX", "cash", 0.0),
    ("SWVXX", "cash", 0.0),
    ("VNQ", "real_estate", 0.13),
    ("SCHH", "real_estate", 0.07),
    ("IBIT", "crypto", 0.25),
    ("FBTC", "crypto", 0.25),
    ("GBTC", "crypto", 1.50),
    ("ETHA", "crypto", 0.25),
];

/// Cheaper funds that track the same thing: (expensive, cheaper, cheaper's expense ratio).
const CHEAPER: &[(&str, &str, f64)] = &[
    ("SPY", "VOO", 0.03),
    ("QQQ", "QQQM", 0.15),
    ("EFA", "IEFA", 0.07),
    ("EEM", "IEMG", 0.09),
    ("GBTC", "IBIT", 0.25),
    ("HYG", "USHY", 0.08),
    ("DIA", "VOO", 0.03),
    ("VTSAX", "VTI", 0.03),
    ("VFIAX", "VOO", 0.03),
    ("VTIAX", "VXUS", 0.05),
];

/// (symbol, name, expense ratio %).
type PlanFund = (&'static str, &'static str, f64);

/// Funds the plan points to for each asset group.
const PLAN_FUNDS: &[(&str, &[PlanFund])] = &[
    (
        "us_stock",
        &[
            ("VTI", "Vanguard Total Stock Market ETF", 0.03),
            ("ITOT", "iShares Core S&P Total U.S. Stock Market ETF", 0.03),
            ("FSKAX", "Fidelity Total Market Index Fund", 0.015),
        ],
    ),
    (
        "intl_stock",
        &[
            ("VXUS", "Vanguard Total International Stock ETF", 0.05),
            ("IXUS", "iShares Core MSCI Total International Stock ETF", 0.07),
            ("FTIHX", "Fidelity Total International Index Fund", 0.06),
        ],
    ),
    (
        "bond",
        &[
            ("BND", "Vanguard Total Bond Market ETF", 0.03),
            ("AGG", "iShares Core U.S. Aggregate Bond ETF", 0.03),
            ("FXNAX", "Fidelity U.S. Bond Index Fund", 0.025),
        ],
    ),
    ("cash", &[("SGOV", "iShares 0-3 Month Treasury Bond ETF", 0.09), ("VMFXX", "Vanguard Federal Money Market Fund", 0.11)]),
];

/// Expected long-run yearly returns after inflation, by asset group. Deliberately modest.
fn real_return(asset: &str) -> f64 {
    match asset {
        "us_stock" | "intl_stock" => 5.0,
        "real_estate" => 4.0,
        "bond" => 2.0,
        "crypto" => 0.0,
        _ => 0.5,
    }
}

fn fund(sym: &str) -> Option<&'static (&'static str, &'static str, f64)> {
    FUNDS.iter().find(|f| f.0.eq_ignore_ascii_case(sym))
}

/// The asset group of a holding: known funds first, then the holding's own class.
pub fn asset_of(h: &Holding) -> &'static str {
    if let Some(f) = fund(&h.symbol) {
        return f.1;
    }
    if crate::prices::CRYPTO.iter().any(|(s, _)| s.eq_ignore_ascii_case(&h.symbol)) {
        return "crypto";
    }
    let name = h.name.to_lowercase();
    match h.class.as_str() {
        "crypto" => "crypto",
        "bond" => "bond",
        "cash" => "cash",
        _ if name.contains("bond") || name.contains("treasury") => "bond",
        _ if name.contains("international") || name.contains("intl") || name.contains("emerging") || name.contains("developed") => "intl_stock",
        _ if name.contains("money market") => "cash",
        _ if name.contains("real estate") || name.contains("reit") => "real_estate",
        _ => "us_stock",
    }
}

fn asset_name(id: &str) -> &'static str {
    ASSETS.iter().find(|a| a.0 == id).map_or("Other", |a| a.1)
}

/// A single company rather than a fund.
fn is_single_stock(h: &Holding) -> bool {
    h.class == "stock" && fund(&h.symbol).is_none()
}

fn pct1(x: f64) -> String {
    if x.abs() < 10.0 {
        format!("{x:.1}%")
    } else {
        format!("{x:.0}%")
    }
}

/// "International stocks" -> "international stocks", keeping "U.S." as it is.
fn lower(s: &str) -> String {
    if s.starts_with("U.S.") {
        s.to_string()
    } else {
        s.to_lowercase()
    }
}

fn whole(minor: i64) -> String {
    let c = cents(minor.abs() / 100 * 100);
    let c = c.trim_end_matches(".00").to_string();
    if minor < 0 {
        format!("−{c}")
    } else {
        c
    }
}

/// Investment accounts, optionally only the chosen ones.
fn chosen_accounts(l: &Ledger, ids: &[String]) -> Vec<Account> {
    let holding_accounts: HashSet<String> = l.list::<Holding>(HOLDING).into_iter().map(|h| h.account).collect();
    l.accounts()
        .into_iter()
        .filter(|a| !a.archived && (a.is_investment() || holding_accounts.contains(&a.id)))
        .filter(|a| ids.is_empty() || ids.contains(&a.id))
        .collect()
}

#[derive(Clone, Debug, Default)]
struct Mix {
    by: BTreeMap<&'static str, i64>,
    total: i64,
}

impl Mix {
    fn add(&mut self, asset: &'static str, v: i64) {
        *self.by.entry(asset).or_insert(0) += v;
        self.total += v;
    }
    fn pct(&self, asset: &str) -> f64 {
        if self.total <= 0 {
            0.0
        } else {
            *self.by.get(asset).unwrap_or(&0) as f64 / self.total as f64 * 100.0
        }
    }
    fn json(&self) -> Vec<Value> {
        ASSETS
            .iter()
            .filter(|a| self.by.get(a.0).is_some_and(|v| *v != 0))
            .map(|a| json!({"asset": a.0, "name": a.1, "value": self.by[a.0], "pct": (self.pct(a.0) * 10.0).round() / 10.0}))
            .collect()
    }
}

/// Holdings and cash for a set of accounts, with mix, costs, performance and insights.
///
/// `ids` empty means every investment account.
pub fn analyze(l: &Ledger, today: &str, ids: &[String]) -> Value {
    let accounts = chosen_accounts(l, ids);
    let acc_ids: HashSet<String> = accounts.iter().map(|a| a.id.clone()).collect();
    let names: HashMap<String, String> = accounts.iter().map(|a| (a.id.clone(), a.name.clone())).collect();
    let holdings: Vec<Holding> = l.list::<Holding>(HOLDING).into_iter().filter(|h| acc_ids.contains(&h.account)).collect();
    let by_acc = l.holdings_by_account();

    let mut mix = Mix::default();
    let (mut cost, mut cost_known_value) = (0i64, 0i64);
    let (mut fee_value, mut fee_weighted) = (0i64, 0.0f64);
    let mut rows = Vec::new();
    let mut unknown = Vec::new();
    for h in &holdings {
        let v = h.value_minor();
        let asset = asset_of(h);
        mix.add(asset, v);
        if h.cost_basis > 0 {
            cost += h.cost_basis;
            cost_known_value += v;
        }
        let er = fund(&h.symbol).map(|f| f.2);
        if let Some(er) = er {
            fee_value += v;
            fee_weighted += er * v as f64;
        } else if !is_single_stock(h) && asset != "crypto" && asset != "cash" && h.class != "stock" {
            unknown.push(h.symbol.clone());
        }
        let gain = if h.cost_basis > 0 { Some(v - h.cost_basis) } else { None };
        rows.push(json!({
            "id": h.id, "account": h.account, "account_name": names.get(&h.account).cloned().unwrap_or_default(),
            "symbol": h.symbol, "name": h.name, "class": h.class, "asset": asset, "asset_name": asset_name(asset),
            "quantity": h.quantity, "price": h.price, "value": v, "cost_basis": h.cost_basis,
            "gain": gain, "gain_pct": gain.map(|g| (g as f64 / h.cost_basis as f64 * 1000.0).round() / 10.0),
            "expense_ratio": er, "single_stock": is_single_stock(h),
        }));
    }
    // Cash sitting in the accounts, and accounts whose holdings aren't listed.
    let mut acc_rows = Vec::new();
    let mut unlisted = Vec::new();
    for a in &accounts {
        let held = *by_acc.get(&a.id).unwrap_or(&0);
        let value = l.account_value(a, today, &by_acc);
        let cash = if held > 0 { value - held } else { 0 };
        if held > 0 && cash != 0 {
            mix.add("cash", cash);
        } else if held == 0 && value != 0 {
            mix.add("other", value);
            unlisted.push(a.name.clone());
        }
        let hs: Vec<&Holding> = holdings.iter().filter(|h| h.account == a.id).collect();
        let a_cost: i64 = hs.iter().filter(|h| h.cost_basis > 0).map(|h| h.cost_basis).sum();
        let a_known: i64 = hs.iter().filter(|h| h.cost_basis > 0).map(|h| h.value_minor()).sum();
        let top = hs.iter().max_by_key(|h| h.value_minor()).map(|h| h.symbol.clone());
        acc_rows.push(json!({
            "id": a.id, "name": a.name, "kind": a.kind, "institution": a.institution, "source": a.source,
            "value": value, "cash": cash, "holdings": hs.len(), "top": top,
            "gain": if a_cost > 0 { Some(a_known - a_cost) } else { None },
            "gain_pct": if a_cost > 0 { Some(((a_known - a_cost) as f64 / a_cost as f64 * 1000.0).round() / 10.0) } else { None },
        }));
    }
    let total = mix.total;
    for r in acc_rows.iter_mut() {
        let v = r["value"].as_i64().unwrap_or(0);
        r["share"] = json!(if total > 0 { (v as f64 / total as f64 * 1000.0).round() / 10.0 } else { 0.0 });
    }
    for r in rows.iter_mut() {
        let v = r["value"].as_i64().unwrap_or(0);
        r["weight"] = json!(if total > 0 { (v as f64 / total as f64 * 1000.0).round() / 10.0 } else { 0.0 });
    }
    rows.sort_by_key(|r| -r["value"].as_i64().unwrap_or(0));
    acc_rows.sort_by_key(|r| -r["value"].as_i64().unwrap_or(0));

    let gain = if cost > 0 { Some(cost_known_value - cost) } else { None };
    let fee = if fee_value > 0 { Some(fee_weighted / fee_value as f64) } else { None };
    let fee_yearly = fee.map(|f| (total as f64 * f / 100.0).round() as i64);
    let single: i64 = holdings.iter().filter(|h| is_single_stock(h)).map(|h| h.value_minor()).sum();
    let top = rows.first().cloned();

    // What stands out, in plain sentences.
    let mut insights: Vec<String> = Vec::new();
    let scope = if ids.is_empty() || accounts.len() > 1 { "these accounts".to_string() } else { accounts.first().map(|a| a.name.clone()).unwrap_or_default() };
    if total > 0 {
        let g = match gain {
            Some(g) if g > 0 => format!(", {} on what you paid", good(&format!("up **{}** ({})", whole(g), pct1(g as f64 / cost as f64 * 100.0)))),
            Some(g) if g < 0 => format!(", {} on what you paid", bad(&format!("down **{}** ({})", whole(-g), pct1(-g as f64 / cost as f64 * 100.0)))),
            _ => String::new(),
        };
        let n = accounts.len();
        let what = if n == 1 { scope.clone() } else { format!("Your {n} accounts") };
        insights.push(format!("{what} hold **{}**{g}.", whole(total)));
        let stocks = mix.pct("us_stock") + mix.pct("intl_stock");
        let bonds = mix.pct("bond");
        let cashp = mix.pct("cash");
        let mut parts = vec![format!("**{}** stocks", pct1(stocks))];
        if bonds > 0.5 {
            parts.push(format!("**{}** bonds", pct1(bonds)));
        }
        if cashp > 0.5 {
            parts.push(format!("**{}** cash", pct1(cashp)));
        }
        if mix.pct("crypto") > 0.5 {
            parts.push(format!("**{}** crypto", pct1(mix.pct("crypto"))));
        }
        insights.push(format!("The mix is {}.", crate::brief::join_and(&parts)));
        if let Some(t) = &top {
            let w = t["weight"].as_f64().unwrap_or(0.0);
            let s = t["symbol"].as_str().unwrap_or("");
            if t["single_stock"].as_bool() == Some(true) && w >= 10.0 {
                insights.push(format!(
                    "{s} is the biggest holding at {}; a single company that large can swing the whole portfolio.",
                    bad(&format!("**{}**", pct1(w)))
                ));
            } else if !s.is_empty() {
                insights.push(format!("{s} is the biggest holding at **{}**.", pct1(w)));
            }
        }
        if let (Some(f), Some(y)) = (fee, fee_yearly) {
            let txt = format!("**{f:.2}%** a year (about **{}**)", whole(y));
            insights.push(format!(
                "Fund fees average {}.",
                if f <= 0.1 {
                    good(&txt)
                } else if f >= 0.4 {
                    bad(&txt)
                } else {
                    txt
                }
            ));
        }
        if !unlisted.is_empty() {
            insights.push(format!(
                "{} {} no holdings listed, so {} counted as \"Other\". Add them to see the full mix.",
                crate::brief::join_and(&unlisted),
                if unlisted.len() == 1 { "has" } else { "have" },
                if unlisted.len() == 1 { "it's" } else { "they're" }
            ));
        }
        // Best and worst performers with a known cost.
        let perf: Vec<&Value> = rows.iter().filter(|r| r["gain_pct"].is_number()).collect();
        if perf.len() >= 2 {
            let best = perf.iter().max_by(|a, b| a["gain_pct"].as_f64().partial_cmp(&b["gain_pct"].as_f64()).unwrap()).unwrap();
            let worst = perf.iter().min_by(|a, b| a["gain_pct"].as_f64().partial_cmp(&b["gain_pct"].as_f64()).unwrap()).unwrap();
            let fmt = |r: &Value| {
                let p = r["gain_pct"].as_f64().unwrap_or(0.0);
                let t = format!("{} {}{}", r["symbol"].as_str().unwrap_or(""), if p >= 0.0 { "+" } else { "−" }, pct1(p.abs()));
                if p >= 0.0 {
                    good(&t)
                } else {
                    bad(&t)
                }
            };
            let low = if worst["gain_pct"].as_f64().unwrap_or(0.0) >= 0.0 { "Smallest gain" } else { "Weakest" };
            insights.push(format!("Best so far: {}. {low}: {}.", fmt(best), fmt(worst)));
        }
    }

    json!({
        "accounts": acc_rows,
        "holdings": rows,
        "total": total,
        "cost": cost,
        "gain": gain,
        "gain_pct": gain.map(|g| (g as f64 / cost as f64 * 1000.0).round() / 10.0),
        "mix": mix.json(),
        "fee": fee.map(|f| (f * 1000.0).round() / 1000.0),
        "fee_yearly": fee_yearly,
        "single_stock": single,
        "unknown_funds": unknown,
        "insights": insights,
        "scope": ids,
    })
}

// ---------------------------------------------------------------------------------------
// A plan from your profile
// ---------------------------------------------------------------------------------------

pub const RISKS: &[(&str, &str, i32)] =
    &[("conservative", "Conservative", -20), ("balanced", "Balanced", 0), ("growth", "Growth", 10), ("aggressive", "Aggressive", 20)];

/// Target mix in whole percent: (us_stock, intl_stock, bond, cash).
pub fn target_mix(age: u32, risk: &str, horizon: u32) -> [(&'static str, i32); 4] {
    let adj = RISKS.iter().find(|r| r.0 == risk).map_or(0, |r| r.2);
    let mut stocks = (110 - age as i32).clamp(30, 95) + adj;
    if horizon > 0 && horizon < 3 {
        stocks = stocks.min(20);
    } else if horizon > 0 && horizon < 7 {
        stocks = stocks.min(50);
    }
    let stocks = (stocks.clamp(10, 100) + 2) / 5 * 5;
    let cash = if risk == "conservative" || (horizon > 0 && horizon < 3) { 10 } else { 0 };
    let intl = (stocks as f64 * 0.3 / 5.0).round() as i32 * 5;
    let bonds = (100 - stocks - cash).max(0);
    let cash = 100 - stocks - bonds;
    [("us_stock", stocks - intl), ("intl_stock", intl), ("bond", bonds), ("cash", cash)]
}

/// 2026 limits.
const IRA_LIMIT: i64 = 750_000;
const K401_LIMIT: i64 = 2_450_000;
const ROTH_SINGLE_START: i64 = 15_300_000;
const ROTH_MARRIED_START: i64 = 24_200_000;

/// A starting portfolio and the order to fund things in, from your profile and finances.
pub fn plan(l: &Ledger, today: &str, risk: Option<&str>, horizon: Option<u32>) -> Value {
    let p = econ::profile(l);
    let risk = risk.map(str::to_string).or_else(|| l.setting("risk_profile").and_then(|v| v.as_str().map(str::to_string))).unwrap_or_else(|| "balanced".into());
    let age_known = p.age > 0;
    let age = if age_known { p.age } else { 35 };
    let horizon = horizon.unwrap_or(0);
    let years_to_65 = 65u32.saturating_sub(age).max(1);
    let target = target_mix(age, &risk, horizon);
    let (gross, _) = econ::yearly_income(l, &p, today);
    let flow = crate::advice::flow(l, today);
    let debts = crate::advice::debts(l, 0);
    let liquid = crate::advice::liquid(l);
    let (months, why_months) = crate::advice::emergency_months(l, &p);
    let essentials = if flow.needs > 0 { flow.needs } else { flow.spent * 6 / 10 };
    let reserve = essentials * months as i64;
    let invested = analyze(l, today, &[]);
    let invested_total = invested["total"].as_i64().unwrap_or(0);

    // The usual order: costly debt, a starter cushion, the match, the full cushion, IRA, more.
    let mut steps = Vec::new();
    let costly: Vec<&crate::advice::Debt> = debts.debts.iter().filter(|d| d.apr >= 8.0 && d.balance > 0).collect();
    let costly_total: i64 = costly.iter().map(|d| d.balance).sum();
    steps.push(json!({
        "id": "debt", "title": "Pay off debt above 8% interest",
        "detail": if costly_total > 0 { format!("{} at up to **{:.0}%**. Paying it off is a guaranteed return no investment matches.", bad(&format!("**{}** owed", whole(costly_total))), costly.iter().map(|d| d.apr).fold(0.0, f64::max)) } else { "No costly debt. Nice.".to_string() },
        "done": costly_total == 0,
    }));
    if p.employed || p.self_employed || gross > 0 {
        steps.push(json!({
            "id": "match", "title": "Get your full employer retirement match",
            "detail": format!("If your job matches 401(k) or 403(b) contributions, put in at least enough to get all of it. That's free money. The 2026 limit is **{}** a year.", whole(K401_LIMIT)),
            "done": Value::Null,
        }));
    }
    steps.push(json!({
        "id": "cushion", "title": format!("Keep {months} months of essentials in savings"),
        "detail": format!("About **{}** ({why_months}). You have **{}** in checking and savings.", whole(reserve), whole(liquid)),
        "done": reserve > 0 && liquid >= reserve,
    }));
    let roth_start = if p.filing == "married" { ROTH_MARRIED_START } else { ROTH_SINGLE_START };
    steps.push(json!({
        "id": "ira", "title": if gross > 0 && gross >= roth_start { "Fund an IRA (look into a backdoor Roth)" } else { "Fund a Roth IRA" },
        "detail": format!("Up to **{}** a year in 2026{}. Growth in a Roth is tax-free in retirement.", whole(IRA_LIMIT), if age >= 50 { ", plus $1,100 catch-up at 50+" } else { "" }),
        "done": Value::Null,
    }));
    if !p.has_health_insurance || p.employed {
        steps.push(json!({
            "id": "hsa", "title": "Use an HSA if you have a high-deductible health plan",
            "detail": "It's tax-free going in, growing and coming out for medical costs: $4,400 for yourself or $8,750 for a family in 2026.",
            "done": Value::Null,
        }));
    }
    steps.push(json!({
        "id": "more", "title": "Invest the rest with the mix below",
        "detail": "Raise your 401(k) toward the limit, then use a regular brokerage account.",
        "done": Value::Null,
    }));

    // How much to invest each month: what you save now, less what the cushion still needs.
    let saved = flow.saved.max(0);
    let to_cushion = if liquid < reserve { ((reserve - liquid) / 12).min(saved / 2) } else { 0 };
    let to_debt = if costly_total > 0 { (saved - to_cushion) / 2 } else { 0 };
    let monthly = (saved - to_cushion - to_debt).max(0) / 1_000 * 1_000;

    let ret: f64 = target.iter().map(|(a, w)| real_return(a) * *w as f64 / 100.0).sum();
    let grow = |years: u32| -> i64 {
        let r = ret / 100.0 / 12.0;
        let n = years as f64 * 12.0;
        let g = (1.0 + r).powf(n);
        (invested_total as f64 * g + if r > 0.0 { monthly as f64 * (g - 1.0) / r } else { monthly as f64 * n }).round() as i64
    };
    let mut horizons: Vec<u32> = vec![5, 10, 20];
    if years_to_65 > 20 && !horizons.contains(&years_to_65) {
        horizons.push(years_to_65);
    }
    let projection: Vec<Value> = horizons.iter().map(|y| json!({"years": y, "age": age + y, "value": grow(*y)})).collect();

    let mix: Vec<Value> = target
        .iter()
        .filter(|(_, w)| *w > 0)
        .map(|(a, w)| {
            let funds = PLAN_FUNDS.iter().find(|f| f.0 == *a).map(|f| f.1).unwrap_or(&[]);
            json!({
                "asset": a, "name": asset_name(a), "pct": w,
                "monthly": monthly * *w as i64 / 100,
                "funds": funds.iter().map(|(s, n, e)| json!({"symbol": s, "name": n, "expense_ratio": e})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let retire_year = date::month_of(today)[..4].parse::<i64>().unwrap_or(2026) + years_to_65 as i64;
    let tdf = (retire_year + 2) / 5 * 5;
    let stocks = target[0].1 + target[1].1;
    let lead = if age_known { format!("At {age}, a") } else { "A".to_string() };
    let risk_name = RISKS.iter().find(|r| r.0 == risk).map_or("Balanced", |r| r.1).to_lowercase();
    let reach = years_to_65.min(40);
    let growth = if monthly > 0 {
        let base = if invested_total > 0 { "With what you've invested and " } else { "Investing " };
        format!(" {base}**{}** a month, you could have about **{}** in today's dollars by age {}.", whole(monthly), whole(grow(reach)), age + reach)
    } else {
        String::new()
    };
    let headline = format!(
        "{lead} **{risk_name}** plan puts **{stocks}%** in stocks and **{}%** in bonds and cash, spread across about three low-cost index funds.{growth}",
        100 - stocks
    );

    json!({
        "risk": risk,
        "risks": RISKS.iter().map(|r| json!({"id": r.0, "name": r.1})).collect::<Vec<_>>(),
        "age": age,
        "age_known": age_known,
        "horizon": horizon,
        "mix": mix,
        "target_date": {"year": tdf, "name": format!("a {tdf} target-date index fund")},
        "steps": steps,
        "monthly": monthly,
        "saved": saved,
        "expected_return": (ret * 10.0).round() / 10.0,
        "projection": projection,
        "invested": invested_total,
        "headline": headline,
        "disclaimer": DISCLAIMER,
    })
}

// ---------------------------------------------------------------------------------------
// Ideas for the accounts you picked
// ---------------------------------------------------------------------------------------

/// Concrete ideas for a set of accounts, measured against the plan's mix.
pub fn ideas(l: &Ledger, today: &str, ids: &[String]) -> Value {
    let a = analyze(l, today, ids);
    let total = a["total"].as_i64().unwrap_or(0);
    let mut out: Vec<Value> = Vec::new();
    if total <= 0 {
        return json!({"ideas": out, "disclaimer": DISCLAIMER});
    }
    let holdings = a["holdings"].as_array().cloned().unwrap_or_default();
    let mut push = |id: &str, tone: &str, title: String, detail: String, amount: i64| {
        out.push(json!({"id": id, "tone": tone, "title": title, "detail": detail, "amount": amount}));
    };

    // Single companies over 10%.
    for h in holdings.iter().filter(|h| h["single_stock"].as_bool() == Some(true) && h["weight"].as_f64().unwrap_or(0.0) >= 10.0) {
        let w = h["weight"].as_f64().unwrap_or(0.0);
        let trim = (h["value"].as_i64().unwrap_or(0) as f64 - total as f64 * 0.05).max(0.0) as i64;
        push(
            &format!("trim:{}", h["symbol"].as_str().unwrap_or("")),
            "bad",
            format!("{} is {} of {}", h["symbol"].as_str().unwrap_or(""), pct1(w), if ids.len() == 1 { "this account" } else { "these accounts" }),
            format!("Many planners keep any one company under 5–10%. Moving about **{}** into a broad index fund would bring it to 5%. In a taxable account, mind the capital gains tax.", whole(trim)),
            trim,
        );
    }
    // Pricier funds with a cheaper twin.
    for h in &holdings {
        let sym = h["symbol"].as_str().unwrap_or("");
        if let Some((_, to, er)) = CHEAPER.iter().find(|c| c.0.eq_ignore_ascii_case(sym)) {
            let from_er = h["expense_ratio"].as_f64().unwrap_or(0.0);
            let v = h["value"].as_i64().unwrap_or(0);
            let save = (v as f64 * (from_er - er) / 100.0).round() as i64;
            if save >= 500 {
                push(
                    &format!("swap:{sym}"),
                    "info",
                    format!("{sym} has a cheaper twin: {to}"),
                    format!(
                        "{to} tracks the same kind of index at **{er}%** a year versus **{from_er}%**, about **{}** a year less on your **{}**.",
                        whole(save),
                        whole(v)
                    ),
                    save,
                );
            }
        }
    }
    // Idle cash.
    let cash = a["mix"].as_array().and_then(|m| m.iter().find(|x| x["asset"] == "cash")).and_then(|x| x["value"].as_i64()).unwrap_or(0);
    if cash >= 100_000 && cash as f64 > total as f64 * 0.1 {
        push(
            "cash",
            "info",
            format!("{} is sitting in cash", whole(cash)),
            format!(
                "That's {} of these accounts. Unless you need it soon, investing it or moving it to a Treasury or money market fund puts it to work.",
                pct1(cash as f64 / total as f64 * 100.0)
            ),
            cash,
        );
    }
    // No international stocks.
    let has = |asset: &str| a["mix"].as_array().is_some_and(|m| m.iter().any(|x| x["asset"] == asset));
    if has("us_stock") && !has("intl_stock") && total >= 500_000 {
        push(
            "intl",
            "info",
            "No international stocks".into(),
            "Other countries make up about 40% of the world's stock market. A total international fund like VXUS or IXUS spreads your risk beyond the U.S."
                .into(),
            0,
        );
    }
    // Fees.
    if let (Some(f), Some(y)) = (a["fee"].as_f64(), a["fee_yearly"].as_i64()) {
        if f >= 0.3 {
            push(
                "fees",
                "bad",
                format!("Fees cost about {} a year", whole(y)),
                format!("Your funds average **{f:.2}%**. Broad index funds charge under 0.1%, which compounds into a lot over decades."),
                y,
            );
        }
    }
    // Rebalance toward the plan.
    let pl = plan(l, today, None, None);
    let mut moves = Vec::new();
    let mut off = 0.0f64;
    for m in pl["mix"].as_array().into_iter().flatten() {
        let asset = m["asset"].as_str().unwrap_or("");
        let want = m["pct"].as_f64().unwrap_or(0.0);
        let have = a["mix"].as_array().and_then(|x| x.iter().find(|y| y["asset"] == asset)).and_then(|y| y["pct"].as_f64()).unwrap_or(0.0);
        let diff = want - have;
        off = off.max(diff.abs());
        let amt = (total as f64 * diff / 100.0).round() as i64;
        if amt.abs() >= 50_000 && diff.abs() >= 3.0 {
            moves.push(format!(
                "{} **{}** {} {}",
                if amt > 0 { "add" } else { "move" },
                whole(amt.abs()),
                if amt > 0 { "to" } else { "out of" },
                lower(asset_name(asset))
            ));
        }
    }
    if off >= 5.0 && !moves.is_empty() {
        let mut first = moves.join(", ");
        first.replace_range(0..1, &first[0..1].to_uppercase());
        push(
            "rebalance",
            "info",
            format!("About {} off your {} plan", pct1(off), pl["risk"].as_str().unwrap_or("balanced")),
            format!("{first}. New contributions can do most of this without selling."),
            0,
        );
    }
    // Losses to harvest in taxable accounts.
    let taxable: HashSet<String> =
        a["accounts"].as_array().into_iter().flatten().filter(|x| x["kind"] == "investment").filter_map(|x| x["id"].as_str().map(str::to_string)).collect();
    for h in &holdings {
        let g = h["gain"].as_i64().unwrap_or(0);
        if g <= -50_000 && taxable.contains(h["account"].as_str().unwrap_or("")) {
            push(
                &format!("harvest:{}", h["symbol"].as_str().unwrap_or("")),
                "info",
                format!("{} is down {}", h["symbol"].as_str().unwrap_or(""), whole(-g)),
                "Selling at a loss in a taxable account can offset gains and up to $3,000 of income. Buy something similar but not identical to stay invested, and wait 31 days to rebuy the same fund (the wash-sale rule).".into(),
                -g,
            );
        }
    }
    let dismissed: HashSet<String> = l.setting("dismissed_tips").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    out.retain(|i| !dismissed.contains(&format!("idea:{}", i["id"].as_str().unwrap_or(""))));
    json!({"ideas": out, "disclaimer": DISCLAIMER})
}

// ---------------------------------------------------------------------------------------
// Headlines about what you own (free Google News RSS; only ticker symbols are sent)
// ---------------------------------------------------------------------------------------

/// Symbols worth following: the largest stock and fund holdings, at most eight.
pub fn news_requests(l: &Ledger) -> Vec<Value> {
    let mut by: BTreeMap<String, i64> = BTreeMap::new();
    for h in l.list::<Holding>(HOLDING) {
        if h.symbol.is_empty() || matches!(asset_of(&h), "cash" | "bond") {
            continue;
        }
        *by.entry(h.symbol.to_uppercase()).or_insert(0) += h.value_minor();
    }
    let mut syms: Vec<(String, i64)> = by.into_iter().collect();
    syms.sort_by_key(|(_, v)| -v);
    let mut out: Vec<Value> = syms
        .into_iter()
        .take(8)
        .map(|(s, _)| {
            let q = if fund(&s).is_some() { format!("{s}+ETF") } else { format!("{s}+stock") };
            json!({"symbol": s, "url": format!("https://news.google.com/rss/search?q={q}+when:7d&hl=en-US&gl=US&ceid=US:en")})
        })
        .collect();
    out.push(json!({"symbol": "", "url": "https://news.google.com/rss/search?q=stock+market+when:2d&hl=en-US&gl=US&ceid=US:en"}));
    out
}

fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let i = s.find(open)? + open.len();
    let j = s[i..].find(close)? + i;
    Some(&s[i..j])
}

fn unescape(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix("<![CDATA[").and_then(|x| x.strip_suffix("]]>")).unwrap_or(s);
    s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'")
}

/// "Tue, 01 Dec 2026 14:05:00 GMT" -> "2026-12-01".
fn rss_date(s: &str) -> String {
    let parts: Vec<&str> = s.split_whitespace().collect();
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    match parts.as_slice() {
        [_, d, m, y, ..] => match (d.parse::<u32>(), months.iter().position(|x| x == m), y.parse::<i64>()) {
            (Ok(d), Some(m), Ok(y)) => format!("{y:04}-{:02}-{d:02}", m + 1),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Words that make a headline sound upbeat or downbeat. A trailing `*` matches any ending.
const UPBEAT: &[&str] = &[
    "surg*",
    "soar*",
    "jump*",
    "rall*",
    "beat",
    "beats",
    "record high*",
    "upgrad*",
    "gain*",
    "rise",
    "rises",
    "rising",
    "rose",
    "climb*",
    "boost*",
    "strong*",
    "tops",
    "outperform*",
    "bullish",
    "raises guidance",
];
const DOWNBEAT: &[&str] = &[
    "fall",
    "falls",
    "falling",
    "fell",
    "drop*",
    "plung*",
    "slump*",
    "sink*",
    "sank",
    "miss",
    "misses",
    "missed",
    "downgrad*",
    "cut",
    "cuts",
    "lawsuit*",
    "probe*",
    "recall*",
    "weak*",
    "loss",
    "losses",
    "tumbl*",
    "slid*",
    "bearish",
    "layoff*",
    "warns",
    "selloff",
    "sell-off",
    "crash*",
];

fn has_word(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| match w.strip_suffix('*') {
        Some(stem) => text.contains(&format!(" {stem}")),
        None => text.contains(&format!(" {w} ")),
    })
}

/// A rough read of a headline: 1 upbeat, -1 downbeat, 0 neither or both.
pub fn tone_of(title: &str) -> i32 {
    let t = format!(" {} ", title.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != '-', " "));
    match (has_word(&t, UPBEAT), has_word(&t, DOWNBEAT)) {
        (true, false) => 1,
        (false, true) => -1,
        _ => 0,
    }
}

/// Parse RSS feeds into headlines grouped by symbol, with a one-line read of each.
///
/// `feeds` is `[{symbol, body}]`, the bodies of `news_requests` URLs.
pub fn news_digest(today: &str, feeds: &[Value]) -> Value {
    let cutoff = date::parse(today).map(|d| date::format(d - 7)).unwrap_or_default();
    let mut groups = Vec::new();
    let mut market = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for f in feeds {
        let sym = f["symbol"].as_str().unwrap_or("");
        let body = f["body"].as_str().unwrap_or("");
        let mut items = Vec::new();
        for chunk in body.split("<item>").skip(1) {
            let Some(title) = between(chunk, "<title>", "</title>").map(unescape) else { continue };
            let link = between(chunk, "<link>", "</link>").map(unescape).unwrap_or_default();
            let source = between(chunk, "<source", "</source>").and_then(|s| s.split_once('>')).map(|(_, x)| unescape(x)).unwrap_or_default();
            let day = between(chunk, "<pubDate>", "</pubDate>").map(rss_date).unwrap_or_default();
            if !link.starts_with("https://") || (!day.is_empty() && day < cutoff) {
                continue;
            }
            // Google appends " - Source" to titles.
            let title = if !source.is_empty() { title.strip_suffix(&format!(" - {source}")).unwrap_or(&title).to_string() } else { title };
            if !seen.insert(title.to_lowercase()) {
                continue;
            }
            items.push(json!({"title": title, "link": link, "source": source, "date": day, "tone": tone_of(&title)}));
        }
        items.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
        if sym.is_empty() {
            market.extend(items.into_iter().take(8));
            continue;
        }
        if items.is_empty() {
            continue;
        }
        let up = items.iter().filter(|i| i["tone"] == 1).count();
        let down = items.iter().filter(|i| i["tone"] == -1).count();
        let n = items.len();
        let read = if up >= 2 && up >= down * 2 {
            good(&format!("Mostly upbeat headlines about {sym} ({up} of {n})"))
        } else if down >= 2 && down >= up * 2 {
            bad(&format!("Mostly downbeat headlines about {sym} ({down} of {n})"))
        } else {
            format!("Mixed or neutral headlines about {sym} ({n} this week)")
        };
        groups.push(
            json!({"symbol": sym, "read": format!("{read}."), "up": up, "down": down, "count": n, "items": items.into_iter().take(5).collect::<Vec<_>>()}),
        );
    }
    json!({"symbols": groups, "market": market, "note": "Headlines from Google News. The upbeat or downbeat read is a simple word match, not a recommendation."})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Ledger, String) {
        let now = 1_796_000_000_000;
        (crate::decoy::generate(3, now, 11, crate::decoy::Profile::Modest), date::from_unix_ms(now))
    }

    #[test]
    fn classifies_holdings() {
        let h = |s: &str, c: &str, n: &str| Holding { symbol: s.into(), class: c.into(), name: n.into(), ..Default::default() };
        assert_eq!(asset_of(&h("VXUS", "etf", "")), "intl_stock");
        assert_eq!(asset_of(&h("AAPL", "stock", "Apple")), "us_stock");
        assert_eq!(asset_of(&h("XYZ", "fund", "Some Total Bond Index")), "bond");
        assert_eq!(asset_of(&h("BTC", "crypto", "")), "crypto");
        assert!(is_single_stock(&h("AAPL", "stock", "")));
        assert!(!is_single_stock(&h("VTI", "etf", "")));
    }

    #[test]
    fn target_mix_follows_age_and_risk() {
        let sum = |m: [(&str, i32); 4]| m.iter().map(|x| x.1).sum::<i32>();
        let young = target_mix(25, "balanced", 0);
        let old = target_mix(60, "balanced", 0);
        assert_eq!(sum(young), 100);
        assert_eq!(sum(old), 100);
        assert!(young[0].1 + young[1].1 > old[0].1 + old[1].1);
        assert!(target_mix(30, "aggressive", 0)[2].1 < target_mix(30, "conservative", 0)[2].1);
        assert!(target_mix(30, "growth", 2)[0].1 + target_mix(30, "growth", 2)[1].1 <= 20);
    }

    #[test]
    fn analyzes_accounts() {
        let (l, today) = sample();
        let all = analyze(&l, &today, &[]);
        assert!(all["total"].as_i64().unwrap() > 0);
        assert!(all["accounts"].as_array().unwrap().len() >= 2);
        let brokerage = all["accounts"].as_array().unwrap().iter().find(|a| a["name"] == "Brokerage").unwrap()["id"].as_str().unwrap().to_string();
        let one = analyze(&l, &today, std::slice::from_ref(&brokerage));
        assert_eq!(one["accounts"].as_array().unwrap().len(), 1);
        assert!(one["holdings"].as_array().unwrap().iter().all(|h| h["account"] == brokerage.as_str()));
        assert!(one["insights"][0].as_str().unwrap().starts_with("Brokerage hold"), "{}", one["insights"][0]);
        assert!(one["fee"].as_f64().unwrap() < 0.1);
        let w: f64 = one["mix"].as_array().unwrap().iter().map(|m| m["pct"].as_f64().unwrap()).sum();
        assert!((w - 100.0).abs() < 0.5, "{w}");
    }

    #[test]
    fn plan_and_ideas() {
        let (l, today) = sample();
        let p = plan(&l, &today, Some("growth"), None);
        let total: i64 = p["mix"].as_array().unwrap().iter().map(|m| m["pct"].as_i64().unwrap()).sum();
        assert_eq!(total, 100);
        assert!(p["steps"].as_array().unwrap().len() >= 4);
        assert!(p["disclaimer"].as_str().unwrap().contains("not financial advice"));
        assert!(p["headline"].as_str().unwrap().contains("growth"));
        let i = ideas(&l, &today, &[]);
        assert!(i["ideas"].is_array());
    }

    #[test]
    fn ideas_flag_concentration_and_swaps() {
        let (mut l, today) = sample();
        let acc = l.accounts().into_iter().find(|a| a.name == "Brokerage").unwrap().id;
        for (sym, class, q, price) in [("TSLA", "stock", 100.0, 400.0), ("SPY", "etf", 100.0, 600.0)] {
            let h = Holding {
                id: crate::ledger::new_id(),
                account: acc.clone(),
                symbol: sym.into(),
                class: class.into(),
                quantity: q,
                price,
                ..Default::default()
            };
            l.put(1, HOLDING, &h.id.clone(), &h);
        }
        let i = ideas(&l, &today, std::slice::from_ref(&acc));
        let ids: Vec<&str> = i["ideas"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect();
        assert!(ids.contains(&"trim:TSLA"), "{ids:?}");
        assert!(ids.contains(&"swap:SPY"), "{ids:?}");
    }

    #[test]
    fn digests_news() {
        let rss = r#"<rss><channel><item><title>Apple stock jumps after record iPhone sales - Reuters</title><link>https://news.google.com/a</link><pubDate>Mon, 30 Nov 2026 10:00:00 GMT</pubDate><source url="https://reuters.com">Reuters</source></item>
<item><title>Apple shares rally on AI news - CNBC</title><link>https://news.google.com/b</link><pubDate>Sun, 29 Nov 2026 10:00:00 GMT</pubDate><source url="https://cnbc.com">CNBC</source></item>
<item><title>Old &amp; stale - X</title><link>https://news.google.com/c</link><pubDate>Mon, 02 Nov 2026 10:00:00 GMT</pubDate><source url="https://x.com">X</source></item></channel></rss>"#;
        let d = news_digest("2026-12-01", &[json!({"symbol": "AAPL", "body": rss})]);
        let g = &d["symbols"][0];
        assert_eq!(g["count"], 2);
        assert_eq!(g["items"][0]["title"], "Apple stock jumps after record iPhone sales");
        assert_eq!(g["items"][0]["source"], "Reuters");
        assert!(g["read"].as_str().unwrap().contains("[[+Mostly upbeat"));
        assert_eq!(tone_of("Shares fall after earnings miss"), -1);
        assert_eq!(rss_date("Tue, 01 Dec 2026 14:05:00 GMT"), "2026-12-01");
    }

    #[test]
    fn news_requests_send_only_symbols() {
        let (l, _) = sample();
        let r = news_requests(&l);
        assert!(r.iter().all(|x| x["url"].as_str().unwrap().starts_with("https://news.google.com/rss/search?q=")));
        assert!(r.iter().any(|x| x["symbol"] == "VTI"));
        assert!(!r.iter().any(|x| x["symbol"] == "BND"));
    }
}
