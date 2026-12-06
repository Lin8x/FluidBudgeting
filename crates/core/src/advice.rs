//! The dashboard brain: money standards (emergency fund, 50/30/20 and friends), debt and
//! credit cards, upcoming bills, a health score and plain-language suggestions.

use crate::date;
use crate::econ::{self, Profile};
use crate::ledger::{new_id, Ledger};
use crate::model::*;
use crate::reports;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;

// ---------------------------------------------------------------------------------------
// Cash flow basics
// ---------------------------------------------------------------------------------------

/// Averages over the last 3 complete months (fewer if that's all there is).
#[derive(Debug, Default, Serialize, Clone)]
pub struct Flow {
    pub months: i64,
    pub income: i64,
    pub spent: i64,
    pub needs: i64,
    pub wants: i64,
    pub saved: i64,
    pub savings_rate: f64,
    pub housing: i64,
}

fn group_of(l: &Ledger, cat: &str) -> String {
    l.get::<Category>(CATEGORY, cat).map(|c| c.group).unwrap_or_else(|| "Other".into())
}

pub fn flow(l: &Ledger, today: &str) -> Flow {
    let months = reports::monthly(l, today, 4);
    let done: Vec<&reports::MonthPoint> = months[..months.len() - 1].iter().filter(|m| m.income > 0 || m.spent > 0).collect();
    let n = done.len() as i64;
    if n == 0 {
        return Flow::default();
    }
    let first = format!("{}-01", done[0].month);
    let last = date::format(date::parse(&format!("{}-01", date::month_of(today))).unwrap_or(0) - 1);
    let s = reports::spending(l, &first, &last, 0);
    let (mut needs, mut wants, mut housing) = (0, 0, 0);
    for b in &s.by_category {
        let g = group_of(l, &b.category);
        if b.category == "housing" {
            housing += b.amount;
        }
        if matches!(g.as_str(), "Essentials" | "Obligations") {
            needs += b.amount;
        } else {
            wants += b.amount;
        }
    }
    let income = s.income / n;
    let spent = s.spent / n;
    let saved = income - spent;
    Flow {
        months: n,
        income,
        spent,
        needs: needs / n,
        wants: wants / n,
        saved,
        savings_rate: if income > 0 { (saved as f64 / income as f64 * 1000.0).round() / 10.0 } else { 0.0 },
        housing: housing / n,
    }
}

/// Money you could reach this week: checking, savings and cash.
pub fn liquid(l: &Ledger) -> i64 {
    l.accounts()
        .iter()
        .filter(|a| !a.archived && matches!(a.kind.as_str(), "checking" | "savings" | "cash"))
        .map(|a| (a.balance as f64 * l.rate(&a.currency)) as i64)
        .sum()
}

// ---------------------------------------------------------------------------------------
// Debt and credit cards
// ---------------------------------------------------------------------------------------

#[derive(Debug, Serialize, Clone)]
pub struct Debt {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub balance: i64,
    pub limit: i64,
    pub utilization: Option<f64>,
    pub apr: f64,
    pub min_payment: i64,
    pub monthly_interest: i64,
}

#[derive(Debug, Serialize, Default)]
pub struct DebtSummary {
    pub total: i64,
    pub cards: i64,
    pub card_limit: i64,
    pub utilization: Option<f64>,
    pub monthly_interest: i64,
    pub minimums: i64,
    pub debts: Vec<Debt>,
    /// Paying `extra` above minimums, highest rate first ("avalanche").
    pub payoff_months: Option<i64>,
    pub payoff_interest: i64,
    pub extra: i64,
}

fn default_apr(kind: &str) -> f64 {
    match kind {
        "credit" => 22.0,
        "loan" => 9.0,
        "mortgage" => 6.5,
        _ => 0.0,
    }
}

pub fn debts(l: &Ledger, extra: i64) -> DebtSummary {
    let mut out = DebtSummary { extra, ..Default::default() };
    for a in l.accounts().into_iter().filter(|a| a.is_liability() && !a.archived) {
        let bal = (-(a.balance as f64) * l.rate(&a.currency)).max(0.0) as i64;
        let apr = if a.apr > 0.0 { a.apr } else { default_apr(&a.kind) };
        let interest = (bal as f64 * apr / 100.0 / 12.0).round() as i64;
        // Typical card minimum: 1% of the balance plus interest, at least $35.
        let min = if a.min_payment > 0 {
            a.min_payment
        } else if a.kind == "credit" {
            if bal == 0 {
                0
            } else {
                (bal / 100 + interest).max(3_500).min(bal)
            }
        } else {
            0
        };
        let util = if a.kind == "credit" && a.credit_limit > 0 { Some((bal as f64 / a.credit_limit as f64 * 1000.0).round() / 10.0) } else { None };
        if a.kind == "credit" {
            out.cards += bal;
            out.card_limit += a.credit_limit.max(0);
        }
        out.total += bal;
        out.monthly_interest += interest;
        out.minimums += min;
        out.debts.push(Debt {
            id: a.id,
            name: a.name,
            kind: a.kind,
            balance: bal,
            limit: a.credit_limit,
            utilization: util,
            apr,
            min_payment: min,
            monthly_interest: interest,
        });
    }
    out.debts.sort_by(|a, b| b.apr.total_cmp(&a.apr));
    if out.card_limit > 0 {
        out.utilization = Some((out.cards as f64 / out.card_limit as f64 * 1000.0).round() / 10.0);
    }
    // Avalanche simulation, excluding mortgages (they're a 30-year plan, not a problem).
    let mut bal: Vec<(f64, f64, f64)> = out
        .debts
        .iter()
        .filter(|d| d.kind != "mortgage" && d.balance > 0)
        .map(|d| (d.balance as f64, d.apr / 1200.0, d.min_payment.max(2_500) as f64))
        .collect();
    if !bal.is_empty() {
        let budget: f64 = bal.iter().map(|b| b.2).sum::<f64>() + extra as f64;
        let mut interest = 0.0;
        let mut months = 0;
        while bal.iter().any(|b| b.0 > 0.5) && months < 600 {
            months += 1;
            let mut left = budget;
            for b in bal.iter_mut().filter(|b| b.0 > 0.0) {
                let i = b.0 * b.1;
                interest += i;
                b.0 += i;
            }
            for b in bal.iter_mut().filter(|b| b.0 > 0.0) {
                let pay = b.2.min(b.0).min(left);
                b.0 -= pay;
                left -= pay;
            }
            for b in bal.iter_mut() {
                if left <= 0.0 {
                    break;
                }
                let pay = left.min(b.0);
                b.0 -= pay;
                left -= pay;
            }
        }
        out.payoff_months = if months < 600 { Some(months) } else { None };
        out.payoff_interest = interest.round() as i64;
    }
    out
}

// ---------------------------------------------------------------------------------------
// Standards
// ---------------------------------------------------------------------------------------

#[derive(Debug, Serialize, Clone)]
pub struct Standard {
    pub id: &'static str,
    pub name: &'static str,
    pub rule: String,
    pub target: i64,
    pub current: i64,
    /// 0..=100
    pub progress: f64,
    pub status: &'static str,
    pub detail: String,
}

/// How many months of expenses the emergency fund should hold, picked from your situation
/// unless you chose a number in Settings.
pub fn emergency_months(l: &Ledger, p: &Profile) -> (u32, String) {
    if let Some(n) = l.setting("standards").and_then(|s| s.get("emergency_months").and_then(|v| v.as_u64())).filter(|n| *n > 0) {
        return (n as u32, "your choice".into());
    }
    let adults = p.household.saturating_sub(p.children).max(1);
    if p.self_employed {
        (6, "self-employed income varies".into())
    } else if p.children > 0 && adults == 1 {
        (6, "one income supports children".into())
    } else if p.children > 0 || p.homeowner {
        (5, if p.homeowner { "homes bring surprise repairs".into() } else { "you support children".into() })
    } else if adults >= 2 {
        (3, "two incomes cushion each other".into())
    } else {
        (4, "one income, no dependents".into())
    }
}

fn status(progress: f64) -> &'static str {
    if progress >= 100.0 {
        "met"
    } else if progress >= 60.0 {
        "close"
    } else {
        "behind"
    }
}

pub fn standards(l: &Ledger, today: &str, p: &Profile, f: &Flow, d: &DebtSummary, gross_yearly: i64) -> Vec<Standard> {
    let mut out = Vec::new();
    let (months, why) = emergency_months(l, p);
    let essentials = if f.needs > 0 { f.needs } else { f.spent };
    let target = essentials * months as i64;
    // The accounts you marked as your emergency fund, else all checking, savings and cash.
    let tagged = crate::mix::emergency(l, today);
    let have = if tagged.accounts.is_empty() { liquid(l).max(0) } else { tagged.held };
    let prog = if target > 0 { (have as f64 / target as f64 * 100.0).min(100.0) } else { 0.0 };
    out.push(Standard {
        id: "emergency",
        name: "Emergency fund",
        rule: format!("{months} months of essential spending ({why})"),
        target,
        current: have,
        progress: prog.round(),
        status: if target == 0 { "unknown" } else { status(prog) },
        detail: if have >= target { "Covered. Extra cash beyond this can be invested.".into() } else { format!("{} to go", money(target - have)) },
    });
    let income = f.income;
    if income > 0 {
        let needs_pct = f.needs as f64 / income as f64 * 100.0;
        let wants_pct = f.wants as f64 / income as f64 * 100.0;
        let save_pct = f.savings_rate;
        out.push(Standard {
            id: "50_30_20",
            name: "50/30/20 split",
            rule: "50% needs, 30% wants, 20% savings and debt payoff".into(),
            target: 20,
            current: save_pct.round() as i64,
            progress: (save_pct / 20.0 * 100.0).clamp(0.0, 100.0).round(),
            status: if needs_pct <= 55.0 && wants_pct <= 33.0 && save_pct >= 18.0 {
                "met"
            } else if save_pct >= 10.0 {
                "close"
            } else {
                "behind"
            },
            detail: format!("You're at {needs_pct:.0}% needs, {wants_pct:.0}% wants, {save_pct:.0}% saved."),
        });
        let rec = (income as f64 * 0.15) as i64;
        out.push(Standard {
            id: "savings_rate",
            name: "Savings rate",
            rule: "Save at least 15% of take-home pay for retirement and goals".into(),
            target: rec,
            current: f.saved.max(0),
            progress: (f.saved as f64 / rec.max(1) as f64 * 100.0).clamp(0.0, 100.0).round(),
            status: status(f.saved as f64 / rec.max(1) as f64 * 100.0),
            detail: format!("{} a month saved of {} recommended.", money(f.saved.max(0)), money(rec)),
        });
    }
    if gross_yearly > 0 {
        let gross_m = gross_yearly / 12;
        let cap = gross_m * 30 / 100;
        out.push(Standard {
            id: "housing",
            name: "Housing cost",
            rule: "Keep rent or mortgage under 30% of gross income".into(),
            target: cap,
            current: f.housing,
            progress: if f.housing <= cap { 100.0 } else { (cap as f64 / f.housing as f64 * 100.0).round() },
            status: if f.housing == 0 {
                "unknown"
            } else if f.housing <= cap {
                "met"
            } else if f.housing <= gross_m * 36 / 100 {
                "close"
            } else {
                "behind"
            },
            detail: format!("Housing is {:.0}% of gross income.", f.housing as f64 / gross_m.max(1) as f64 * 100.0),
        });
        let dti_cap = gross_m * 36 / 100;
        let payments = d.minimums + f.housing;
        out.push(Standard {
            id: "dti",
            name: "Debt-to-income",
            rule: "Monthly debt payments (housing included) under 36% of gross income".into(),
            target: dti_cap,
            current: payments,
            progress: if payments <= dti_cap { 100.0 } else { (dti_cap as f64 / payments as f64 * 100.0).round() },
            status: if payments <= dti_cap {
                "met"
            } else if payments <= gross_m * 43 / 100 {
                "close"
            } else {
                "behind"
            },
            detail: format!("{:.0}% of gross income goes to debt and housing.", payments as f64 / gross_m.max(1) as f64 * 100.0),
        });
        let age = p.age.max(25) as i64;
        // Fidelity-style retirement milestones: 1x salary by 30, 3x by 40, 6x by 50, 8x by 60.
        let multiple = match age {
            ..=29 => 0.5,
            30..=34 => 1.0,
            35..=39 => 2.0,
            40..=44 => 3.0,
            45..=49 => 4.0,
            50..=54 => 6.0,
            55..=59 => 7.0,
            _ => 8.0,
        };
        let invested: i64 = reports::net_worth(l, today).investments;
        let target = (gross_yearly as f64 * multiple) as i64;
        if p.age > 0 {
            out.push(Standard {
                id: "retirement",
                name: "Retirement on track",
                rule: format!("About {multiple}x your salary invested by age {age}"),
                target,
                current: invested,
                progress: (invested as f64 / target.max(1) as f64 * 100.0).clamp(0.0, 100.0).round(),
                status: status(invested as f64 / target.max(1) as f64 * 100.0),
                detail: format!("{} invested.", money(invested)),
            });
        }
    }
    if let Some(u) = d.utilization {
        out.push(Standard {
            id: "utilization",
            name: "Credit card utilization",
            rule: "Keep card balances under 30% of limits (under 10% is best for your score)".into(),
            target: 30,
            current: u.round() as i64,
            progress: if u <= 30.0 { 100.0 } else { (30.0 / u * 100.0).round() },
            status: if u <= 10.0 {
                "met"
            } else if u <= 30.0 {
                "close"
            } else {
                "behind"
            },
            detail: format!("{u:.0}% of {} in limits used.", money(d.card_limit)),
        });
    }
    out
}

/// Turn standards into budgets: 50/30/20 split across your categories, scaled to your
/// spending mix. Only fills categories that don't have a budget yet.
pub fn apply_standard_budgets(l: &mut Ledger, now_ms: u64, today: &str) -> usize {
    let f = flow(l, today);
    if f.income <= 0 {
        return 0;
    }
    let existing: std::collections::HashSet<String> = l.list::<Budget>(BUDGET).into_iter().map(|b| b.category).collect();
    let months = reports::monthly(l, today, 4);
    let first = format!("{}-01", months[0].month);
    let last = date::format(date::parse(&format!("{}-01", date::month_of(today))).unwrap_or(0) - 1);
    let s = reports::spending(l, &first, &last, 0);
    let n = f.months.max(1);
    let needs_total: i64 = f.needs.max(1);
    let wants_total: i64 = f.wants.max(1);
    // Follow the split you picked on the Transfers screen (50/30/20 unless you changed it).
    let (needs_pct, wants_pct, _) = crate::transfers::split_of(l);
    let needs_cap = f.income * needs_pct as i64 / 100;
    let wants_cap = f.income * wants_pct as i64 / 100;
    let mut added = 0;
    for b in &s.by_category {
        if existing.contains(&b.category) || b.amount <= 0 {
            continue;
        }
        let g = group_of(l, &b.category);
        let monthly = b.amount / n;
        let share = if matches!(g.as_str(), "Essentials" | "Obligations") {
            needs_cap as f64 * monthly as f64 / needs_total as f64
        } else {
            wants_cap as f64 * monthly as f64 / wants_total as f64
        };
        // Never budget more than you already spend; round to $5.
        let amount = ((share.min(monthly as f64) / 500.0).round() * 500.0) as i64;
        if amount < 1_000 {
            continue;
        }
        let bud = Budget { id: new_id(), category: b.category.clone(), amount, rollover: false, start: date::month_of(today).to_string() };
        l.put(now_ms, BUDGET, &bud.id.clone(), &bud);
        added += 1;
    }
    added
}

// ---------------------------------------------------------------------------------------
// Bills, score, suggestions
// ---------------------------------------------------------------------------------------

pub fn upcoming(l: &Ledger, today: &str, days: i64) -> Vec<reports::Recurring> {
    let end = date::parse(today).map(|d| date::format(d + days)).unwrap_or_default();
    let mut v: Vec<reports::Recurring> = reports::recurring(l, today).into_iter().filter(|r| r.next.as_str() >= today && r.next <= end).collect();
    v.sort_by(|a, b| a.next.cmp(&b.next));
    v
}

pub fn money(minor: i64) -> String {
    let neg = minor < 0;
    let d = (minor.abs() + 50) / 100;
    let s = d.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{}${out}", if neg { "-" } else { "" })
}

#[derive(Debug, Serialize, Clone)]
pub struct Suggestion {
    pub id: String,
    /// 1 (most important) to 3
    pub priority: u8,
    pub icon: &'static str,
    pub title: String,
    pub detail: String,
    /// A view to open, if any.
    pub action: &'static str,
    /// Estimated yearly impact in minor units, when there is one.
    pub impact: i64,
}

pub fn health_score(stds: &[Standard], f: &Flow, card_interest: i64) -> i64 {
    if stds.is_empty() && f.income == 0 {
        return 0;
    }
    let weights: HashMap<&str, f64> =
        [("emergency", 25.0), ("50_30_20", 10.0), ("savings_rate", 20.0), ("housing", 10.0), ("dti", 15.0), ("utilization", 10.0), ("retirement", 10.0)]
            .into_iter()
            .collect();
    let (mut got, mut total) = (0.0, 0.0);
    for s in stds.iter().filter(|s| s.status != "unknown") {
        let w = weights.get(s.id).copied().unwrap_or(5.0);
        got += w * s.progress / 100.0;
        total += w;
    }
    if total == 0.0 {
        return 0;
    }
    let mut score = got / total * 100.0;
    // Habits the standards don't catch: paying card interest and spending more than you earn.
    if card_interest > 0 {
        score -= 5.0;
    }
    if f.income > 0 && f.saved < 0 {
        score -= 15.0;
    }
    score.clamp(0.0, 100.0).round() as i64
}

#[allow(clippy::too_many_arguments)]
pub fn suggestions(
    l: &Ledger,
    today: &str,
    p: &Profile,
    f: &Flow,
    d: &DebtSummary,
    stds: &[Standard],
    surv: Option<&Value>,
    benefits: usize,
) -> Vec<Suggestion> {
    let mut out: Vec<Suggestion> = Vec::new();
    let mut add = |id: &str, priority, icon, title: String, detail: String, action, impact| {
        out.push(Suggestion { id: id.into(), priority, icon, title, detail, action, impact })
    };
    if p.state.is_empty() || p.job_title.is_empty() {
        add(
            "profile",
            1,
            "user",
            "Tell FluidBudgeting about you".into(),
            "Add your job, state and household to unlock salary checks, local inflation and benefits.".into(),
            "profile",
            0,
        );
    }
    if f.income > 0 && f.saved < 0 {
        add(
            "overspending",
            1,
            "warn",
            format!("You're spending {} a month more than you earn", money(-f.saved)),
            "Cover the gap from the biggest wants categories first, or it will come out of savings or go on a card.".into(),
            "spending",
            -f.saved * 12,
        );
    }
    let (_, _, save_pct) = crate::transfers::split_of(l);
    let automated = l.setting("transfers_done").and_then(|x| x.as_array().map(|a| !a.is_empty())).unwrap_or(false);
    if crate::feature(l, "transfers") && f.income > 0 && f.saved >= 0 && !automated && f.savings_rate < save_pct as f64 {
        let target = f.income * save_pct as i64 / 100;
        add(
            "automate",
            2,
            "repeat",
            format!("Put your {save_pct}% savings on autopilot"),
            format!(
                "You saved {:.0}% last month. An automatic transfer of about {} a month on payday gets you to {save_pct}% without thinking about it.",
                f.savings_rate,
                money(target)
            ),
            "transfers",
            (target - f.saved.max(0)).max(0) * 12,
        );
    }
    let high_apr: Vec<&Debt> = d.debts.iter().filter(|x| x.kind == "credit" && x.balance > 0 && x.apr >= 15.0).collect();
    if let Some(top) = high_apr.first() {
        let extra = (f.saved.max(0) / 2).max(5_000);
        let with = debts(l, extra);
        let detail = match with.payoff_months {
            Some(m) if m <= 1 => format!(
                "Your spare cash flow could clear the {} balance this month and stop the interest. Start with {} ({:.0}% APR).",
                money(d.total),
                top.name,
                top.apr
            ),
            Some(m) => format!(
                "Paying {} extra a month clears your cards in about {m} months and saves interest. Pay {} ({:.0}% APR) first.",
                money(extra),
                top.name,
                top.apr
            ),
            None => format!("Pay more than the minimum on {} ({:.0}% APR) first.", top.name, top.apr),
        };
        add(
            "cards",
            1,
            "card",
            format!("Credit cards cost you {} a month in interest", money(d.monthly_interest)),
            detail,
            "accounts",
            d.monthly_interest * 12,
        );
    }
    if let Some(u) = d.utilization.filter(|u| *u > 30.0) {
        add(
            "utilization",
            2,
            "card",
            format!("Card utilization is {u:.0}%"),
            "Getting under 30% (ideally 10%) usually lifts your credit score within a month or two.".into(),
            "accounts",
            0,
        );
    }
    if d.debts.iter().any(|x| x.kind == "credit" && x.limit == 0) {
        add(
            "card_limits",
            3,
            "card",
            "Add your credit limits".into(),
            "With limits and interest rates on your cards, FluidBudgeting can track utilization and plan payoff.".into(),
            "accounts",
            0,
        );
    }
    for s in stds {
        match (s.id, s.status) {
            ("emergency", "behind" | "close") => {
                let per = ((s.target - s.current).max(0) / 12 / 500 + 1) * 500;
                add(
                    "emergency",
                    if s.status == "behind" { 1 } else { 2 },
                    "shield",
                    format!("Build your emergency fund: {} to go", money(s.target - s.current)),
                    format!("Setting aside {} a month gets you there in a year. Keep it in high-yield savings.", money(per)),
                    "goals",
                    0,
                );
            }
            ("emergency", "met") if liquid(l) > s.target * 3 / 2 && s.target > 0 => {
                let idle = liquid(l) - s.target;
                add(
                    "idle_cash",
                    2,
                    "chart",
                    format!("{} is sitting in cash beyond your safety net", money(idle)),
                    "Investing what you won't need for 5+ years has historically beaten savings accounts after inflation.".into(),
                    "investments",
                    (idle as f64 * 0.03) as i64,
                );
            }
            ("housing", "behind") => add(
                "housing",
                2,
                "house",
                "Housing takes a big bite".into(),
                format!("{} Consider a roommate, refinancing or a cheaper place at renewal.", s.detail),
                "spending",
                0,
            ),
            ("savings_rate", "behind") if f.saved >= 0 => add(
                "save_more",
                2,
                "piggy",
                "Raise your savings rate".into(),
                format!("{} Automate a transfer on payday so it happens before spending.", s.detail),
                "budgets",
                0,
            ),
            _ => {}
        }
    }
    let rec = reports::recurring(l, today);
    let subs: Vec<&reports::Recurring> = rec.iter().filter(|r| r.category == "subscriptions" || r.category == "entertainment").collect();
    let subs_yearly: i64 = subs.iter().map(|r| r.yearly).sum();
    if subs.len() >= 4 {
        add(
            "subscriptions",
            2,
            "repeat",
            format!("{} subscriptions cost {} a year", subs.len(), money(subs_yearly)),
            "Cancel one or two you rarely use; most people find at least one.".into(),
            "spending",
            subs_yearly / 4,
        );
    }
    // Spending creeping up against inflation.
    let m = reports::monthly(l, today, 13);
    let full_year = crate::goals::first_txn_date(l).is_some_and(|d| m.first().is_some_and(|x| d.as_str() <= format!("{}-01", x.month).as_str()));
    if m.len() == 13 && m[0].spent > 0 && full_year {
        let then = m[0].spent;
        let now = m[11].spent;
        let infl = econ::local_inflation(l, p).all;
        let grew = (now - then) as f64 / then as f64 * 100.0;
        if grew > infl + 5.0 && now - then > 10_000 {
            add(
                "lifestyle",
                3,
                "trend",
                format!("Spending is up {grew:.0}% from a year ago"),
                format!("Prices where you live rose about {infl:.1}%. The rest is lifestyle creep."),
                "spending",
                (now - then) * 12,
            );
        }
    }
    if !reports::include_random(l) {
        add(
            "random_hidden",
            3,
            "dice",
            "Random charges are hidden from totals".into(),
            "Turn them back on in Settings to see everything you actually spent.".into(),
            "settings",
            0,
        );
    }
    if let Some(s) = surv {
        match s["verdict"].as_str() {
            Some("short") => add(
                "salary_short",
                1,
                "warn",
                "Your income is below typical living costs here".into(),
                format!("Average costs where you live are about {} a month. See benefits you may qualify for.", money(s["average"].as_i64().unwrap_or(0))),
                "economy",
                0,
            ),
            Some("tight") => add(
                "salary_tight",
                2,
                "info",
                "Your income covers average costs, with little room".into(),
                "Keep fixed costs low and build a buffer before taking on new payments.".into(),
                "economy",
                0,
            ),
            _ => {}
        }
    }
    if benefits > 1 {
        add(
            "benefits",
            2,
            "gift",
            format!("You may qualify for {benefits} programs"),
            "Check the list on the Economy page; each one links to the official place to apply.".into(),
            "economy",
            0,
        );
    }
    if l.list::<Budget>(BUDGET).is_empty() && f.income > 0 {
        add(
            "budgets",
            2,
            "target",
            "Set budgets automatically".into(),
            "Create budgets from the 50/30/20 standard and your own spending in one tap.".into(),
            "budgets",
            0,
        );
    }
    out.sort_by_key(|s| (s.priority, -s.impact));
    out
}

/// Your top spending categories as monthly averages, for tips.
pub fn spend_mix(l: &Ledger, today: &str) -> Vec<(String, i64, f64)> {
    let months = reports::monthly(l, today, 4);
    let first = format!("{}-01", months[0].month);
    let last = date::format(date::parse(&format!("{}-01", date::month_of(today))).unwrap_or(0) - 1);
    let s = reports::spending(l, &first, &last, 0);
    let n = months[..3].iter().filter(|m| m.spent > 0 || m.income > 0).count().max(1) as i64;
    let total = s.spent.max(1) as f64;
    s.by_category.iter().filter(|b| b.amount > 0).map(|b| (b.category.clone(), b.amount / n, b.amount as f64 / total * 100.0)).collect()
}

pub fn tips_for(l: &Ledger, today: &str, p: &Profile, gross: i64, d: &DebtSummary) -> Vec<crate::tips::Tip> {
    let mix = spend_mix(l, today);
    let spend: Vec<crate::tips::Spend> = mix.iter().map(|(c, m, sh)| crate::tips::Spend { category: c, monthly: *m, share: *sh }).collect();
    let mut flags: Vec<&str> = Vec::new();
    if d.debts.iter().any(|x| x.kind == "credit" && x.balance > 50_000 && x.apr >= 15.0) {
        flags.push("card_debt");
    }
    if l.setting("homestead_filed").and_then(|v| v.as_bool()).unwrap_or(false) {
        flags.push("homestead");
    }
    let dismissed: Vec<String> = l.setting("dismissed_tips").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    crate::tips::tips(p, gross, &spend, &flags).into_iter().filter(|t| !dismissed.iter().any(|x| x == t.id)).take(12).collect()
}

/// Everything the home dashboard shows, in one call. Sections for features you turned
/// off come back as null.
pub fn dashboard(l: &Ledger, today: &str) -> Value {
    let on = |f: &str| crate::feature(l, f);
    let p = econ::profile(l);
    let f = flow(l, today);
    let (gross, income_source) = econ::yearly_income(l, &p, today);
    let d = debts(l, (f.saved.max(0) / 2).max(0));
    let stds = standards(l, today, &p, &f, &d, gross);
    let surv = if gross > 0 && on("salary_check") { Some(econ::survivability(l, &p, gross)) } else { None };
    let bens = if on("benefits") { crate::benefits::recommend(&p, gross) } else { Vec::new() };
    let likely = bens.iter().filter(|b| b.fit == "likely" && b.id != "fl_211" && b.id != "vita").count();
    let sugg = suggestions(l, today, &p, &f, &d, &stds, surv.as_ref(), likely);
    let local = econ::local_inflation(l, &p);
    let nw = reports::net_worth(l, today);
    let month = date::month_of(today);
    let first = format!("{month}-01");
    let this = reports::spending(l, &first, today, 8);
    let card_interest: i64 = d.debts.iter().filter(|x| x.kind == "credit").map(|x| x.monthly_interest).sum();
    let score = health_score(&stds, &f, card_interest);
    // Real (after-inflation) change in net worth over the last year.
    let snaps: Vec<Snapshot> = l.list(SNAPSHOT);
    let year_ago = date::add_months(today, -12);
    let past =
        snaps.iter().filter(|s| s.id.as_str() <= year_ago.as_str()).max_by(|a, b| a.id.cmp(&b.id)).or_else(|| snaps.iter().min_by(|a, b| a.id.cmp(&b.id)));
    let real_change = past.map(|s| {
        let then = s.assets + s.liabilities;
        let then_today_dollars = (then as f64 * (1.0 + local.all / 100.0)) as i64;
        json!({"since": s.id, "nominal": nw.net - then, "real": nw.net - then_today_dollars})
    });
    let opt = |cond: bool, v: Value| if cond { v } else { Value::Null };
    json!({
        "today": today,
        "features": crate::FEATURES.iter().map(|(k, _)| (k.to_string(), json!(on(k)))).collect::<serde_json::Map<_, _>>(),
        "profile": p,
        "score": opt(on("health_score"), json!(score)),
        "net_worth": nw,
        "real_change": opt(on("inflation"), json!(real_change)),
        "flow": f,
        "income": {"gross_yearly": gross, "source": income_source, "take_home": if gross > 0 { Some(econ::take_home(gross, &p.filing, &p.state, p.children)) } else { None }},
        "month": this,
        "liquid": liquid(l),
        "debts": opt(on("debt_planner"), json!(d)),
        "standards": opt(on("standards"), json!(stds)),
        "suggestions": opt(on("suggestions"), json!(sugg)),
        "tips": opt(on("tips"), json!(tips_for(l, today, &p, gross, &d))),
        "goals": opt(on("goals"), json!(crate::goals::all(l, today))),
        "compare": opt(on("comparisons"), json!({"month": crate::goals::compare(l, today, "month"), "month_yoy": crate::goals::compare(l, today, "month_yoy")})),
        "stats": crate::goals::stats(l, today),
        "upcoming": opt(on("upcoming_bills"), json!(upcoming(l, today, 30))),
        "budgets": reports::budgets(l, month, today),
        "inflation": opt(on("inflation"), json!(local)),
        "survivability": surv,
        "salary": opt(on("salary_check"), json!(econ::salary_benchmark(&p.job_title, &p.state))),
        "benefits_count": likely,
        "monthly": reports::monthly(l, today, 12),
        "history": snaps.iter().rev().take(365).rev().collect::<Vec<_>>(),
        "include_random": reports::include_random(l),
        "currency": l.base_currency(),
    })
}

/// The Economy page: inflation, projections, salary, survivability and benefits.
pub fn economy(l: &Ledger, today: &str, salary_override: Option<i64>) -> Value {
    let p = econ::profile(l);
    let (gross, source) = match salary_override.filter(|s| *s > 0) {
        Some(s) => (s, "entered"),
        None => econ::yearly_income(l, &p, today),
    };
    json!({
        "profile": p,
        "inflation": econ::inflation(l),
        "local": econ::local_inflation(l, &p),
        "projections": econ::projections(l, today),
        "income": {"gross_yearly": gross, "source": source},
        "survivability": if gross > 0 { Some(econ::survivability(l, &p, gross)) } else { None },
        "salary": econ::salary_benchmark(&p.job_title, &p.state),
        "benefits": crate::benefits::recommend(&p, gross),
        "poverty_line": crate::benefits::poverty_line(p.household.max(1)),
        "states": econ::STATES.iter().map(|s| json!({"code": s.0, "name": s.1})).collect::<Vec<_>>(),
        "metros": econ::METROS.iter().map(|m| json!({"id": m.0, "name": m.1, "state": m.2})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Ledger, String) {
        let now = 1_796_000_000_000;
        (crate::decoy::generate(3, now, 11, crate::decoy::Profile::Modest), date::from_unix_ms(now))
    }

    #[test]
    fn dashboard_has_everything() {
        let (mut l, today) = sample();
        l.set_setting(1, "profile", json!({"job_title": "Registered Nurse", "state": "FL", "metro": "tampa", "household": 1, "age": 34}));
        let d = dashboard(&l, &today);
        assert!(d["score"].as_i64().unwrap() > 0);
        assert!(d["standards"].as_array().unwrap().iter().any(|s| s["id"] == "emergency"));
        assert!(d["suggestions"].as_array().is_some());
        assert_eq!(d["salary"]["occupation"], "Registered nurse");
        assert_eq!(d["inflation"]["id"], "tampa");
        assert!(d["debts"]["total"].as_i64().unwrap() > 0, "credit card counts as debt");
        let e = economy(&l, &today, Some(4_000_000));
        assert_eq!(e["income"]["gross_yearly"], 4_000_000);
        assert!(e["benefits"].as_array().is_some());
    }

    #[test]
    fn card_payoff_plan() {
        let mut l = Ledger::with_defaults(1, 0);
        let a = Account {
            id: "c".into(),
            name: "Card".into(),
            kind: "credit".into(),
            balance: -500_000,
            credit_limit: 1_000_000,
            apr: 24.0,
            currency: "USD".into(),
            ..Default::default()
        };
        l.put(1, ACCOUNT, "c", &a);
        let d = debts(&l, 20_000);
        assert_eq!(d.utilization, Some(50.0));
        assert_eq!(d.monthly_interest, 10_000);
        let m = d.payoff_months.unwrap();
        assert!(m > 12 && m < 30, "{m}");
        assert!(debts(&l, 50_000).payoff_months.unwrap() < m);
    }

    #[test]
    fn auto_budgets_follow_50_30_20() {
        let (mut l, today) = sample();
        for b in l.list::<Budget>(BUDGET) {
            l.delete(2, BUDGET, &b.id);
        }
        let n = apply_standard_budgets(&mut l, 3, &today);
        assert!(n >= 3);
        assert_eq!(apply_standard_budgets(&mut l, 4, &today), 0, "doesn't duplicate");
    }

    #[test]
    fn random_charges_can_be_excluded() {
        let (mut l, today) = sample();
        let acc = l.accounts()[0].id.clone();
        let t = Txn {
            id: "big".into(),
            account: acc,
            date: today.clone(),
            amount: -250_000,
            payee: "ROLEX BOUTIQUE".into(),
            vendor: "rolex boutique".into(),
            ..Default::default()
        };
        l.put(5, TXN, "big", &t);
        let first = format!("{}-01", date::month_of(&today));
        let with = reports::spending(&l, &first, &today, 5);
        assert!(with.random >= 250_000 && with.random_included);
        l.set_setting(6, "include_random", json!(false));
        let without = reports::spending(&l, &first, &today, 5);
        assert_eq!(with.spent - without.spent, with.random);
    }
}
