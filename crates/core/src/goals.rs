//! Goals (save, spend less, pay off, grow net worth), period comparisons with +/- and %
//! change, and the core money stats.

use crate::date;
use crate::ledger::Ledger;
use crate::reports;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const GOAL: &str = "goal";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Goal {
    pub id: String,
    pub name: String,
    /// save | spend_less | pay_off | net_worth | invest
    pub kind: String,
    /// Target in minor units: amount to reach (save, net_worth, invest) or monthly cap (spend_less).
    pub target: i64,
    /// spend_less: a category id, or "" for all spending.
    pub category: String,
    /// save / pay_off / invest: the account it tracks ("" means all liquid or all debt).
    pub account: String,
    /// spend_less alternative: cut by this percent versus your 3-month average.
    pub cut_pct: f64,
    /// Target date, YYYY-MM-DD ("" for none).
    pub due: String,
    pub created: String,
    /// Starting amount when the goal was created (pay_off: the debt then).
    pub start: i64,
    pub archived: bool,
}

#[derive(Debug, Serialize)]
pub struct GoalStatus {
    #[serde(flatten)]
    pub goal: Goal,
    pub current: i64,
    pub target: i64,
    pub progress: f64,
    pub status: &'static str,
    /// Monthly amount needed to hit the target by the due date.
    pub per_month: Option<i64>,
    pub detail: String,
}

fn months_between(a: &str, b: &str) -> f64 {
    match (date::parse(a), date::parse(b)) {
        (Some(x), Some(y)) => ((y - x) as f64 / 30.44).max(0.0),
        _ => 0.0,
    }
}

fn liquid_or_account(l: &Ledger, account: &str, today: &str) -> i64 {
    let holdings = l.holdings_by_account();
    if account.is_empty() {
        crate::advice::liquid(l)
    } else {
        l.accounts().into_iter().find(|a| a.id == account).map_or(0, |a| l.account_value(&a, today, &holdings))
    }
}

pub fn status(l: &Ledger, g: &Goal, today: &str) -> GoalStatus {
    let month = date::month_of(today);
    let first = format!("{month}-01");
    let (current, target, progress, detail, per_month, met);
    match g.kind.as_str() {
        "spend_less" => {
            let s = reports::spending(l, &first, today, 0);
            let spent = if g.category.is_empty() { s.spent } else { s.by_category.iter().find(|b| b.category == g.category).map_or(0, |b| b.amount) };
            let cap = if g.target > 0 {
                g.target
            } else {
                // Cut by a percent against the 3 months before this one.
                let m = reports::monthly(l, today, 4);
                let f = format!("{}-01", m[0].month);
                let t = date::format(date::parse(&first).unwrap_or(0) - 1);
                let prev = reports::spending(l, &f, &t, 0);
                let base =
                    if g.category.is_empty() { prev.spent } else { prev.by_category.iter().find(|b| b.category == g.category).map_or(0, |b| b.amount) } / 3;
                (base as f64 * (1.0 - g.cut_pct / 100.0)) as i64
            };
            let (y, mo, _) = date::civil_from_days(date::parse(today).unwrap_or(0));
            let dim = date::days_in_month(y, mo) as f64;
            let day = today[8..10].parse::<f64>().unwrap_or(1.0);
            let pace = (cap as f64 * day / dim) as i64;
            current = spent;
            target = cap;
            progress = if cap > 0 { (spent as f64 / cap as f64 * 100.0).min(999.0) } else { 0.0 };
            met = spent <= pace;
            per_month = None;
            detail = if spent > cap {
                format!("Over by {}", crate::advice_money(spent - cap))
            } else {
                format!("{} left this month; {} by today keeps you on pace", crate::advice_money(cap - spent), crate::advice_money(pace))
            };
        }
        "pay_off" => {
            let debt: i64 = l.accounts().iter().filter(|a| a.is_liability() && (g.account.is_empty() || a.id == g.account)).map(|a| (-a.balance).max(0)).sum();
            let start = g.start.max(debt).max(1);
            current = start - debt;
            target = start;
            progress = (current as f64 / start as f64 * 100.0).clamp(0.0, 100.0);
            met = debt == 0;
            let m = months_between(today, &g.due);
            per_month = if !g.due.is_empty() && m > 0.0 { Some((debt as f64 / m).ceil() as i64) } else { None };
            detail = if debt == 0 { "Paid off!".into() } else { format!("{} left to pay", crate::advice_money(debt)) };
        }
        _ => {
            current = match g.kind.as_str() {
                "net_worth" => reports::net_worth(l, today).net,
                "invest" => {
                    if g.account.is_empty() {
                        reports::net_worth(l, today).investments
                    } else {
                        liquid_or_account(l, &g.account, today)
                    }
                }
                _ => liquid_or_account(l, &g.account, today),
            };
            target = g.target;
            progress = if target > 0 { (current as f64 / target as f64 * 100.0).clamp(0.0, 100.0) } else { 0.0 };
            met = current >= target;
            let m = months_between(today, &g.due);
            per_month = if !g.due.is_empty() && m > 0.0 && current < target { Some(((target - current) as f64 / m).ceil() as i64) } else { None };
            detail = if met { "Reached!".into() } else { format!("{} to go", crate::advice_money(target - current)) };
        }
    }
    // Behind if the time elapsed outpaces progress on dated goals.
    let st = if met {
        if g.kind == "spend_less" {
            "on_track"
        } else {
            "done"
        }
    } else if g.kind == "spend_less" {
        if current > target {
            "over"
        } else {
            "behind"
        }
    } else if !g.due.is_empty() && !g.created.is_empty() {
        let total = months_between(&g.created, &g.due).max(0.1);
        let gone = months_between(&g.created, today);
        if progress + 5.0 >= gone / total * 100.0 {
            "on_track"
        } else {
            "behind"
        }
    } else {
        "on_track"
    };
    GoalStatus { goal: g.clone(), current, target, progress: progress.round(), status: st, per_month, detail }
}

pub fn all(l: &Ledger, today: &str) -> Vec<GoalStatus> {
    l.list::<Goal>(GOAL).into_iter().filter(|g| !g.archived).map(|g| status(l, &g, today)).collect()
}

// ---------------------------------------------------------------------------------------
// Comparisons
// ---------------------------------------------------------------------------------------

fn change(now: i64, then: i64) -> Value {
    let diff = now - then;
    let pct = if then != 0 { Some((diff as f64 / then.abs() as f64 * 1000.0).round() / 10.0) } else { None };
    json!({"now": now, "then": then, "diff": diff, "pct": pct})
}

pub(crate) fn period(kind: &str, today: &str) -> ((String, String), (String, String), String) {
    let month = date::month_of(today).to_string();
    let day: i64 = today[8..10].parse().unwrap_or(1);
    let first = format!("{month}-01");
    let same_day = |m: &str| {
        let (y, mo) = (m[..4].parse::<i64>().unwrap_or(2000), m[5..7].parse::<u32>().unwrap_or(1));
        format!("{m}-{:02}", (day as u32).min(date::days_in_month(y, mo)))
    };
    match kind {
        // This month so far vs the same days last month.
        "month" => {
            let pm = date::month_of(&date::add_months(&first, -1)).to_string();
            ((first, today.to_string()), (format!("{pm}-01"), same_day(&pm)), "vs the same days last month".into())
        }
        // Last full month vs the one before.
        "last_month" => {
            let a = date::add_months(&first, -1);
            let b = date::add_months(&first, -2);
            let end = |f: &str| date::format(date::parse(&date::add_months(f, 1)).unwrap_or(0) - 1);
            ((a.clone(), end(&a)), (b.clone(), end(&b)), "last month vs the month before".into())
        }
        // This month so far vs the same days a year ago.
        "month_yoy" => {
            let ly = date::month_of(&date::add_months(&first, -12)).to_string();
            ((first, today.to_string()), (format!("{ly}-01"), same_day(&ly)), "vs the same days last year".into())
        }
        // The last 30 or 90 days vs the 30 or 90 before.
        "30d" | "3m" => {
            let n = if kind == "30d" { 30 } else { 91 };
            let t = date::parse(today).unwrap_or(0);
            let label = if kind == "30d" { "last 30 days vs the 30 before" } else { "last 3 months vs the 3 before" };
            ((date::format(t - n + 1), today.to_string()), (date::format(t - 2 * n + 1), date::format(t - n)), label.into())
        }
        // Year to date vs the same span last year.
        _ => {
            let y: i32 = today[..4].parse().unwrap_or(2000);
            let ly_today = format!("{}-{}", y - 1, &today[5..]);
            let ly_today = if ly_today.ends_with("02-29") { format!("{}-02-28", y - 1) } else { ly_today };
            ((format!("{y}-01-01"), today.to_string()), (format!("{}-01-01", y - 1), ly_today), "year to date vs the same time last year".into())
        }
    }
}

/// Compare spending and income between two periods, overall and by category.
pub fn compare(l: &Ledger, today: &str, kind: &str) -> Value {
    let ((af, at), (bf, bt), label) = period(kind, today);
    // Without data for the whole earlier period a percent change means nothing.
    let complete = first_txn_date(l).is_some_and(|d| d <= bf);
    let change = |now: i64, then: i64| if complete { change(now, then) } else { json!({"now": now, "then": then, "diff": now - then, "pct": null}) };
    let a = reports::spending(l, &af, &at, 0);
    let b = reports::spending(l, &bf, &bt, 0);
    let mut cats: BTreeMap<String, (String, String, i64, i64)> = BTreeMap::new();
    for x in &a.by_category {
        cats.entry(x.category.clone()).or_insert((x.name.clone(), x.color.clone(), 0, 0)).2 = x.amount;
    }
    for x in &b.by_category {
        cats.entry(x.category.clone()).or_insert((x.name.clone(), x.color.clone(), 0, 0)).3 = x.amount;
    }
    let mut rows: Vec<Value> =
        cats.into_iter().map(|(id, (name, color, now, then))| json!({"category": id, "name": name, "color": color, "change": change(now, then)})).collect();
    rows.sort_by_key(|r| -(r["change"]["diff"].as_i64().unwrap_or(0)).abs());
    json!({
        "kind": kind,
        "label": label,
        "complete": complete,
        "now": {"from": af, "to": at},
        "then": {"from": bf, "to": bt},
        "spent": change(a.spent, b.spent),
        "income": change(a.income, b.income),
        "net": change(a.net, b.net),
        "categories": rows,
    })
}

/// Running spending total, day by day, for a period and the one it's compared with. For
/// "this month" the earlier series runs to the end of last month, so you can see where it ended.
pub fn pace(l: &Ledger, today: &str, kind: &str) -> Value {
    let ((af, at), (bf, bt), label) = period(kind, today);
    let bt_full = if kind == "month" || kind == "month_yoy" {
        let next = date::add_months(&bf, 1);
        date::format(date::parse(&next).unwrap_or(0) - 1)
    } else {
        bt.clone()
    };
    let series = |from: &str, to: &str| -> Vec<Value> {
        let daily = reports::daily_spend(l, from, to);
        let (a, b) = (date::parse(from).unwrap_or(0), date::parse(to).unwrap_or(0));
        let mut run = 0i64;
        (a..=b)
            .enumerate()
            .map(|(i, d)| {
                let ds = date::format(d);
                let spent = daily.get(&ds).copied().unwrap_or(0);
                run += spent;
                json!({"i": i + 1, "date": ds, "spent": spent, "total": run})
            })
            .collect()
    };
    let now = series(&af, &at);
    let then = series(&bf, &bt_full);
    let at_point = then.get(now.len().saturating_sub(1)).and_then(|x| x["total"].as_i64()).unwrap_or(0);
    json!({
        "kind": kind,
        "label": label,
        "now": now,
        "then": then,
        "now_from": af, "now_to": at, "then_from": bf, "then_to": bt_full,
        "complete": first_txn_date(l).is_some_and(|d| d <= bf),
        "then_at_same_point": at_point,
    })
}

/// Date of the oldest transaction, if any.
pub fn first_txn_date(l: &Ledger) -> Option<String> {
    l.list::<crate::model::Txn>(crate::model::TXN).into_iter().map(|t| t.date).filter(|d| !d.is_empty()).min()
}

// ---------------------------------------------------------------------------------------
// Stats
// ---------------------------------------------------------------------------------------

/// The numbers planners look at, from your own data.
pub fn stats(l: &Ledger, today: &str) -> Value {
    let f = crate::advice::flow(l, today);
    let nw = reports::net_worth(l, today);
    let liquid = crate::advice::liquid(l);
    let months = reports::monthly(l, today, 13);
    let done = &months[..months.len() - 1];
    let incomes: Vec<i64> = done.iter().map(|m| m.income).filter(|x| *x > 0).collect();
    let spends: Vec<i64> = done.iter().map(|m| m.spent).filter(|x| *x > 0).collect();
    let avg = |v: &[i64]| if v.is_empty() { 0 } else { v.iter().sum::<i64>() / v.len() as i64 };
    let sd = |v: &[i64]| {
        if v.len() < 2 {
            return 0.0;
        }
        let m = avg(v) as f64;
        (v.iter().map(|x| (*x as f64 - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
    };
    let yearly_spend = avg(&spends) * 12;
    let debt = crate::advice::debts(l, 0);
    let first = format!("{}-01", date::month_of(today));
    let s = reports::spending(l, &first, today, 0);
    let day: i64 = today[8..10].parse().unwrap_or(1);
    let fixed: i64 = reports::recurring(l, today).iter().map(|r| r.yearly / 12).sum();
    json!({
        "avg_monthly_income": avg(&incomes),
        "avg_monthly_spending": avg(&spends),
        "savings_rate": f.savings_rate,
        "daily_spend": if day > 0 { s.spent / day } else { 0 },
        "projected_month": if day > 0 { s.spent * date::days_in_month(today[..4].parse().unwrap_or(2000), today[5..7].parse().unwrap_or(1)) as i64 / day } else { 0 },
        "runway_months": if f.spent > 0 { Some((liquid as f64 / f.spent as f64 * 10.0).round() / 10.0) } else { None },
        "fi_number": yearly_spend * 25,
        "fi_progress": if yearly_spend > 0 { (nw.investments as f64 / (yearly_spend * 25) as f64 * 1000.0).round() / 10.0 } else { 0.0 },
        "income_stability": if avg(&incomes) > 0 { Some(((1.0 - sd(&incomes) / avg(&incomes) as f64).clamp(0.0, 1.0) * 100.0).round()) } else { None },
        "fixed_costs": fixed,
        "fixed_share": if f.spent > 0 { (fixed as f64 / f.spent as f64 * 1000.0).round() / 10.0 } else { 0.0 },
        "debt_to_assets": if nw.assets > 0 { (debt.total as f64 / nw.assets as f64 * 1000.0).round() / 10.0 } else { 0.0 },
        "net_worth": nw.net,
        "liquid": liquid,
        "best_month": done.iter().filter(|m| m.income > 0 || m.spent > 0).max_by_key(|m| m.income - m.spent).map(|m| json!({"month": m.month, "saved": m.income - m.spent})),
        "worst_month": done.iter().filter(|m| m.income > 0 || m.spent > 0).min_by_key(|m| m.income - m.spent).map(|m| json!({"month": m.month, "saved": m.income - m.spent})),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::new_id;

    fn sample() -> (Ledger, String) {
        let now = 1_796_000_000_000;
        (crate::decoy::generate(3, now, 11, crate::decoy::Profile::Modest), date::from_unix_ms(now))
    }

    #[test]
    fn pace_runs_day_by_day() {
        let (l, today) = sample();
        let p = pace(&l, &today, "month");
        let now = p["now"].as_array().unwrap();
        assert_eq!(now.len() as i64, today[8..10].parse::<i64>().unwrap());
        let last = now.last().unwrap()["total"].as_i64().unwrap();
        assert_eq!(last, reports::spending(&l, &format!("{}-01", &today[..7]), &today, 0).spent, "matches the spending report");
        assert!(p["then"].as_array().unwrap().len() >= 28, "last month runs to its end");
        let c = compare(&l, &today, "30d");
        assert_eq!(c["now"]["to"], today);
        assert!(compare(&l, &today, "3m")["spent"]["now"].as_i64().unwrap() > 0);
    }

    #[test]
    fn goals_track_progress() {
        let (mut l, today) = sample();
        let save = Goal {
            id: new_id(),
            name: "Rainy day".into(),
            kind: "save".into(),
            target: 100_000_000,
            due: date::add_months(&today, 12),
            created: today.clone(),
            ..Default::default()
        };
        let spend =
            Goal { id: new_id(), name: "Less dining".into(), kind: "spend_less".into(), category: "dining".into(), cut_pct: 20.0, ..Default::default() };
        l.put(1, GOAL, &save.id.clone(), &save);
        l.put(1, GOAL, &spend.id.clone(), &spend);
        let g = all(&l, &today);
        assert_eq!(g.len(), 2);
        let s = g.iter().find(|x| x.goal.kind == "save").unwrap();
        assert!(s.per_month.unwrap() > 0 && s.progress < 100.0);
        let d = g.iter().find(|x| x.goal.kind == "spend_less").unwrap();
        assert!(d.target > 0);
    }

    #[test]
    fn comparisons_show_diff_and_pct() {
        let (l, today) = sample();
        for k in ["month", "last_month", "month_yoy", "ytd"] {
            let c = compare(&l, &today, k);
            let s = &c["spent"];
            assert_eq!(s["diff"].as_i64().unwrap(), s["now"].as_i64().unwrap() - s["then"].as_i64().unwrap(), "{k}");
        }
        let st = stats(&l, &today);
        assert!(st["fi_number"].as_i64().unwrap() > 0);
    }
}
