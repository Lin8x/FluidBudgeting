//! Advice from your account mix: what your account types say about your emergency fund, idle
//! cash, high-interest debt, retirement and HSA contributions, and your tax mix.
//!
//! Every suggestion says which accounts it looked at and, where it can, what it's worth a year.

use crate::acct_types::{self as at, CASH};
use crate::advice::{self, money};
use crate::date;
use crate::econ;
use crate::ledger::Ledger;
use crate::model::*;
use crate::reports;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;

/// What a top high-yield savings account pays, in percent, unless set in Settings (`hysa_rate`).
/// Bankrate, December 2026: about 4% at the top, 0.57% on average.
pub const TOP_APY: f64 = 4.0;
/// Expected long-run yearly return used to show what invested HSA cash could earn.
const INVEST_RETURN: f64 = 7.0;

#[derive(Debug, Serialize, Clone, Default)]
pub struct Rec {
    pub id: String,
    /// 0 do first, 1 emergency fund, 2 earn more on what you have, 3 before the deadlines, 4 good to know.
    pub tier: u8,
    pub icon: &'static str,
    pub title: String,
    pub body: String,
    /// Yearly value in minor units (interest saved or earned, tax saved); 0 when not money.
    pub gain: i64,
    /// What `gain` is when it isn't "a year": "tax", "expected".
    pub gain_note: &'static str,
    /// Progress toward a target, 0-100.
    pub meter: Option<f64>,
    /// A deadline, YYYY-MM-DD.
    pub due: Option<String>,
    pub days_left: Option<i64>,
    /// review (confirm types), tag_emergency (pick the emergency fund), edit (open accounts[0]).
    pub action: &'static str,
    pub accounts: Vec<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Good {
    pub id: &'static str,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct Limit {
    pub family: &'static str,
    pub year: i32,
    pub contributed: i64,
    pub limit: i64,
    pub next_year_limit: i64,
    pub due: String,
    pub days_left: i64,
    pub accounts: Vec<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Emergency {
    pub held: i64,
    pub target: i64,
    pub months: f64,
    pub target_months: u32,
    pub why: String,
    /// Accounts marked as the emergency fund. Empty means none is marked yet.
    pub accounts: Vec<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Guess {
    pub id: String,
    pub name: String,
    pub institution: String,
    pub value: i64,
    pub subtype: &'static str,
    pub reason: &'static str,
    pub purpose: &'static str,
}

/// Your income tax rate on the next dollar (federal plus state), as a percent: Settings
/// (`tax_rate`) if set, else estimated from your income, else 22.
pub fn tax_rate(l: &Ledger, today: &str) -> f64 {
    if let Some(r) = l.setting("tax_rate").and_then(|v| v.as_f64()).filter(|r| *r > 0.0) {
        return r.min(60.0);
    }
    let p = econ::profile(l);
    let (gross, _) = econ::yearly_income(l, &p, today);
    if gross <= 0 {
        return 22.0;
    }
    let a = econ::take_home(gross, &p.filing, &p.state, p.children);
    let b = econ::take_home(gross + 100_000, &p.filing, &p.state, p.children);
    let r = ((b.federal + b.state) - (a.federal + a.state)) as f64 / 100_000.0 * 100.0;
    r.clamp(0.0, 50.0).round()
}

pub fn top_apy(l: &Ledger) -> f64 {
    l.setting("hysa_rate").and_then(|v| v.as_f64()).filter(|r| *r > 0.0).unwrap_or(TOP_APY)
}

/// Accounts whose type hasn't been confirmed, with the app's guess.
pub fn guesses(l: &Ledger, today: &str) -> Vec<Guess> {
    let nw = reports::net_worth(l, today);
    let val: HashMap<&str, i64> = nw.accounts.iter().map(|a| (a.id.as_str(), a.value)).collect();
    l.accounts()
        .into_iter()
        .filter(|a| !a.archived && at::needs_type(a))
        .map(|a| {
            let (subtype, reason) = at::guess(&a);
            let purpose = if CASH.contains(&subtype) { at::purpose_of(&Account { subtype: subtype.into(), ..a.clone() }) } else { "" };
            Guess { value: val.get(a.id.as_str()).copied().unwrap_or(a.balance), id: a.id, name: a.name, institution: a.institution, subtype, reason, purpose }
        })
        .collect()
}

pub fn emergency(l: &Ledger, today: &str) -> Emergency {
    let p = econ::profile(l);
    let f = advice::flow(l, today);
    let (months, why) = advice::emergency_months(l, &p);
    let essentials = if f.needs > 0 { f.needs } else { f.spent };
    let nw = reports::net_worth(l, today);
    let tagged: Vec<&reports::AccountValue> = nw.accounts.iter().filter(|a| a.purpose == "emergency" && a.group == "cash").collect();
    let held = tagged.iter().map(|a| a.value.max(0)).sum();
    Emergency {
        held,
        target: essentials * months as i64,
        months: if essentials > 0 { (held as f64 / essentials as f64 * 10.0).round() / 10.0 } else { 0.0 },
        target_months: months,
        why,
        accounts: tagged.iter().map(|a| a.id.clone()).collect(),
    }
}

fn days_between(a: &str, b: &str) -> i64 {
    date::parse(b).unwrap_or(0) - date::parse(a).unwrap_or(0)
}

fn names(accts: &[&Account]) -> String {
    let n: Vec<&str> = accts.iter().map(|a| a.name.as_str()).collect();
    match n.len() {
        0 => String::new(),
        1 => n[0].to_string(),
        _ => format!("{} and {}", n[..n.len() - 1].join(", "), n[n.len() - 1]),
    }
}

fn pct(a: i64, b: i64) -> f64 {
    if b <= 0 {
        0.0
    } else {
        (a as f64 / b as f64 * 100.0).clamp(0.0, 100.0).round()
    }
}

/// The whole picture: emergency fund, contribution limits, suggestions and what's going well.
pub fn mix(l: &Ledger, today: &str) -> Value {
    let p = econ::profile(l);
    let (gross, _) = econ::yearly_income(l, &p, today);
    let f = advice::flow(l, today);
    let rate = tax_rate(l, today);
    let apy_top = top_apy(l);
    let year: i32 = today.get(..4).and_then(|y| y.parse().ok()).unwrap_or(2026);
    let nw = reports::net_worth(l, today);
    let value: HashMap<&str, i64> = nw.accounts.iter().map(|a| (a.id.as_str(), a.value)).collect();
    let all: Vec<Account> = l.accounts().into_iter().filter(|a| !a.archived && !a.hidden).collect();
    let v = |a: &Account| value.get(a.id.as_str()).copied().unwrap_or(a.balance);
    let ty = |a: &Account| at::effective(a);
    let em = emergency(l, today);
    let mut recs: Vec<Rec> = Vec::new();
    let mut good: Vec<Good> = Vec::new();
    let ids = |v: &[&Account]| v.iter().map(|a| a.id.clone()).collect::<Vec<_>>();

    let untyped: Vec<&Account> = all.iter().filter(|a| at::needs_type(a)).collect();
    if !untyped.is_empty() {
        let n = untyped.len();
        recs.push(Rec {
            id: "types".into(),
            tier: 0,
            icon: "warn",
            title: if n == 1 { "1 account needs a type".into() } else { format!("{n} accounts need a type") },
            body: format!(
                "Until you confirm what {} is, {} counts toward net worth but the advice below uses a guess for {}.",
                if n == 1 { "it" } else { "each one" },
                money(untyped.iter().map(|a| v(a).abs()).sum()),
                if n == 1 { "it" } else { "them" }
            ),
            action: "review",
            accounts: ids(&untyped),
            ..Default::default()
        });
    }

    // Cash: a month of spending stays in checking, goals and the emergency fund are set aside.
    let spending = f.spent.max(0);
    let cash: Vec<&Account> = all.iter().filter(|a| ty(a).group == "cash").collect();
    let cash_total: i64 = cash.iter().map(|a| v(a).max(0)).sum();
    let goal_cash: i64 = cash.iter().filter(|a| at::purpose_of(a) == "goal").map(|a| v(a).max(0)).sum();
    let spare = (cash_total - em.held.max(em.target) - spending - goal_cash).max(0);

    if em.accounts.is_empty() {
        if !cash.is_empty() {
            recs.push(Rec {
                id: "emergency_pick".into(),
                tier: 1,
                icon: "shield",
                title: "Which account is your emergency fund?".into(),
                body: format!(
                    "Mark a savings account as your emergency fund so it's measured on its own. You'd want {}: {} months of essentials ({}).",
                    money(em.target),
                    em.target_months,
                    em.why
                ),
                action: "tag_emergency",
                ..Default::default()
            });
        }
    } else if em.target > 0 && em.held < em.target {
        recs.push(Rec {
            id: "emergency".into(),
            tier: 1,
            icon: "shield",
            title: format!("Emergency fund covers {:.1} of {} months", em.months, em.target_months),
            body: format!(
                "{} to go. {}",
                money(em.target - em.held),
                if spare > 0 {
                    format!("You have {} of other cash you could move in.", money(spare))
                } else {
                    "Point part of each paycheck at it until it's full.".into()
                }
            ),
            meter: Some(pct(em.held, em.target)),
            accounts: em.accounts.clone(),
            ..Default::default()
        });
    } else if em.target > 0 {
        let tagged: Vec<&Account> = all.iter().filter(|a| em.accounts.contains(&a.id)).collect();
        good.push(Good {
            id: "emergency",
            title: format!("Emergency fund covers {:.1} months", em.months),
            body: format!(
                "{} {} {}, above your {}-month target of {}.",
                names(&tagged),
                if tagged.len() > 1 { "hold" } else { "holds" },
                money(em.held),
                em.target_months,
                money(em.target)
            ),
        });
    }
    for a in all.iter().filter(|a| em.accounts.contains(&a.id) && a.apy > 0.0 && a.apy < 2.0) {
        recs.push(Rec {
            id: format!("emergency_rate:{}", a.id),
            tier: 2,
            icon: "trend",
            title: format!("Your emergency fund earns {}%", a.apy),
            body: format!("High-yield savings accounts pay about {apy_top}% and are just as safe and easy to reach."),
            gain: (v(a) as f64 * (apy_top - a.apy) / 100.0) as i64,
            action: "edit",
            accounts: vec![a.id.clone()],
            ..Default::default()
        });
    }

    // High-interest cards.
    for c in all.iter().filter(|a| ty(a).id == "credit_card" && v(a) < 0) {
        let apr = if c.apr > 0.0 { c.apr } else { 22.0 };
        if apr < 15.0 {
            continue;
        }
        let bal = -v(c);
        let cost = (bal as f64 * apr / 100.0) as i64;
        recs.push(Rec {
            id: format!("card:{}", c.id),
            tier: 0,
            icon: "card",
            title: format!("Pay off {} ({apr}% APR)", c.name),
            body: if spare >= bal {
                format!(
                    "Its {} balance costs about {} a year if carried. You have {} of cash beyond your emergency fund, goals and a month in checking, so you can clear it now.",
                    money(bal),
                    money(cost),
                    money(spare)
                )
            } else {
                format!("Its {} balance costs about {} a year if carried. Pay more than the minimum each month, before investing beyond any 401(k) match.", money(bal), money(cost))
            },
            gain: cost,
            action: "edit",
            accounts: vec![c.id.clone()],
            ..Default::default()
        });
    }

    // Idle cash: low-rate savings, and checking holding far more than a month.
    for a in cash.iter().filter(|a| matches!(ty(a).id, "savings" | "money_market") && at::purpose_of(a) != "emergency" && a.apy < 2.0 && v(a) > 100_000) {
        let b = v(a);
        recs.push(Rec {
            id: format!("idle:{}", a.id),
            tier: 2,
            icon: "trend",
            title: format!("Move {} to high-yield savings", a.name),
            body: format!(
                "{} earns {}% (about {} a year). At {apy_top}% it would earn about {}.",
                money(b),
                a.apy,
                money((b as f64 * a.apy / 100.0) as i64),
                money((b as f64 * apy_top / 100.0) as i64)
            ),
            gain: (b as f64 * (apy_top - a.apy) / 100.0) as i64,
            action: "edit",
            accounts: vec![a.id.clone()],
            ..Default::default()
        });
    }
    if spending > 0 {
        for a in cash.iter().filter(|a| ty(a).id == "checking") {
            let extra = v(a) - spending;
            if v(a) as f64 > spending as f64 * 1.5 && extra > 100_000 {
                recs.push(Rec {
                    id: format!("checking:{}", a.id),
                    tier: 2,
                    icon: "trend",
                    title: format!("{} holds {} more than a month of spending", a.name, money(extra)),
                    body: format!(
                        "About {} covers a month. Moving {} to high-yield savings earns about {} a year.",
                        money(spending),
                        money(extra),
                        money((extra as f64 * apy_top / 100.0) as i64)
                    ),
                    gain: (extra as f64 * (apy_top - a.apy) / 100.0) as i64,
                    action: "edit",
                    accounts: vec![a.id.clone()],
                    ..Default::default()
                });
            }
        }
    }

    // Contribution limits.
    let mut limits: Vec<Limit> = Vec::new();
    for (family, label) in [("work", "401(k)"), ("ira", "IRA"), ("simple", "SIMPLE IRA"), ("hsa", "HSA")] {
        let accts: Vec<&Account> = all.iter().filter(|a| ty(a).limit == family).collect();
        if accts.is_empty() {
            continue;
        }
        let family_hsa = p.household > 1;
        let limit = at::limit_for(family, year, p.age, family_hsa);
        let next = at::limit_for(family, year + 1, p.age, family_hsa);
        let put: i64 = accts.iter().map(|a| at::contributed(l, a, year)).sum();
        let due = at::deadline(family, year);
        let days = days_between(today, &due);
        limits.push(Limit { family, year, contributed: put, limit, next_year_limit: next, due: due.clone(), days_left: days, accounts: ids(&accts) });
        let room = limit - put;
        let pre_tax = accts.iter().any(|a| ty(a).tax == "pre_tax");
        if room <= 0 {
            good.push(Good {
                id: "maxed",
                title: format!("{label} maxed for {year}"),
                body: format!("{} in. Next year's limit is {}.", money(put), money(next)),
            });
            continue;
        }
        let (body, gain, note) = match family {
            "work" => (
                if pre_tax {
                    format!(
                        "You've put in {} of the {} limit. Raising your contribution for the rest of the year would cut this year's income tax by about {} (at {rate}%). Next year's limit is {}.",
                        money(put),
                        money(limit),
                        money((room as f64 * rate / 100.0) as i64),
                        money(next)
                    )
                } else {
                    format!("You've put in {} of the {} limit. Roth money grows tax-free. Next year's limit is {}.", money(put), money(limit), money(next))
                },
                if pre_tax { (room as f64 * rate / 100.0) as i64 } else { 0 },
                "tax",
            ),
            "ira" => {
                let (lo, _) = if p.filing == "married" { at::limits(year).roth_joint } else { at::limits(year).roth_single };
                let roth_ok = gross > 0 && gross / 100 < lo;
                (
                    format!(
                        "You've put {} into {} for {year}.{}{}",
                        money(put),
                        names(&accts),
                        if roth_ok {
                            format!(
                                " Your income is under the Roth limit ({} {}), so it can all go to a Roth.",
                                money(lo * 100),
                                if p.filing == "married" { "joint" } else { "single" }
                            )
                        } else {
                            String::new()
                        },
                        if spare >= room { " Your spare cash covers it." } else { "" }
                    ),
                    0,
                    "",
                )
            }
            "hsa" => (
                format!(
                    "The {} limit is {} and you've put in {}. HSA money goes in before tax and comes out tax-free for medical costs.",
                    if family_hsa { "family" } else { "self-only" },
                    money(limit),
                    money(put)
                ),
                (room as f64 * rate / 100.0) as i64,
                "tax",
            ),
            _ => (format!("You've put in {} of the {} limit.", money(put), money(limit)), 0, ""),
        };
        recs.push(Rec {
            id: format!("room:{family}"),
            tier: 3,
            icon: "clock",
            title: format!("{} of {year} {label} room left", money(room)),
            body,
            gain,
            gain_note: note,
            meter: Some(pct(put, limit)),
            due: Some(due),
            days_left: Some(days),
            action: "edit",
            accounts: ids(&accts),
        });
    }

    // Employer match.
    if let Some(k) = all.iter().find(|a| ty(a).limit == "work" && a.match_pct > 0.0) {
        if k.contribution_pct < k.match_pct {
            let free = if gross > 0 { (gross as f64 * (k.match_pct - k.contribution_pct) / 100.0) as i64 } else { 0 };
            recs.push(Rec {
                id: "match".into(),
                tier: 0,
                icon: "piggy",
                title: "Get your full employer match".into(),
                body: format!(
                    "You put in {}% and your employer matches up to {}%. Raising to {}% is free money.",
                    k.contribution_pct, k.match_pct, k.match_pct
                ),
                gain: free,
                action: "edit",
                accounts: vec![k.id.clone()],
                ..Default::default()
            });
        } else {
            good.push(Good {
                id: "match",
                title: "Full employer match".into(),
                body: format!("You put in {}%, at or above the {}% your employer matches.", k.contribution_pct, k.match_pct),
            });
        }
    }

    // HSA cash that could be invested.
    for h in all.iter().filter(|a| ty(a).id == "hsa" && !a.invested && v(a) > 200_000) {
        let extra = v(h) - 200_000;
        recs.push(Rec {
            id: format!("hsa_invest:{}", h.id),
            tier: 2,
            icon: "heart",
            title: format!("Invest your HSA beyond {}", money(200_000)),
            body: format!(
                "{} sits in HSA cash. Keeping about a deductible in cash and investing the rest lets it grow tax-free for medical costs later. At {INVEST_RETURN}% a year (an assumption, not a promise) that's about {} a year.",
                money(v(h)),
                money((extra as f64 * INVEST_RETURN / 100.0) as i64)
            ),
            gain: (extra as f64 * INVEST_RETURN / 100.0) as i64,
            gain_note: "expected",
            action: "edit",
            accounts: vec![h.id.clone()],
            ..Default::default()
        });
    }

    // Tax mix of retirement money.
    let ret: Vec<&Account> = all.iter().filter(|a| ty(a).group == "retirement").collect();
    let pre: i64 = ret.iter().filter(|a| ty(a).tax == "pre_tax").map(|a| v(a).max(0)).sum();
    let free: i64 = ret.iter().filter(|a| ty(a).tax == "tax_free").map(|a| v(a).max(0)).sum();
    if pre + free > 0 {
        let share = pct(pre, pre + free) as i64;
        if share > 75 {
            recs.push(Rec {
                id: "tax_mix".into(),
                tier: 4,
                icon: "scale",
                title: format!("{share}% of your retirement money is pre-tax"),
                body: format!(
                    "That money is taxed when you take it out. {}Sending part of new contributions to Roth (a Roth 401(k) if your plan has one, or a Roth IRA) spreads your tax risk.",
                    if p.age > 0 && p.age < 45 { format!("At {}, ", p.age) } else { String::new() }
                ),
                accounts: ids(&ret),
                ..Default::default()
            });
        } else {
            good.push(Good {
                id: "tax_mix",
                title: "Balanced tax mix".into(),
                body: format!("{share}% pre-tax and {}% tax-free across your retirement accounts.", 100 - share),
            });
        }
    } else if all.len() >= 3 && gross > 0 {
        recs.push(Rec {
            id: "no_retirement".into(),
            tier: 3,
            icon: "piggy",
            title: "No retirement accounts yet".into(),
            body: format!(
                "Add your 401(k) or IRA if you have one. If not, a Roth IRA takes up to {} a year and grows tax-free.",
                money(at::limit_for("ira", year, p.age, false))
            ),
            ..Default::default()
        });
    }

    // Cash beyond what's needed, once the card is clear and the fund is full.
    let card_debt = all.iter().any(|a| ty(a).id == "credit_card" && v(a) < 0 && (a.apr == 0.0 || a.apr >= 15.0));
    if spare > 300_000 && !em.accounts.is_empty() && em.held >= em.target && !card_debt {
        recs.push(Rec {
            id: "spare".into(),
            tier: 3,
            icon: "trend",
            title: format!("{} of cash beyond what you need", money(spare)),
            body: "Your emergency fund is full, your goals are set aside and checking has a month. Fill any IRA or HSA room first, then consider your brokerage account.".into(),
            accounts: ids(&cash),
            ..Default::default()
        });
    }

    // Loans that beat savings rates.
    for d in all.iter().filter(|a| matches!(ty(a).id, "auto_loan" | "student_loan" | "personal_loan") && v(a) < 0) {
        if d.apr > apy_top + 1.0 {
            recs.push(Rec {
                id: format!("loan:{}", d.id),
                tier: 4,
                icon: "info",
                title: format!("Extra payments on {} earn {}%", d.name, d.apr),
                body: format!("That beats high-yield savings (about {apy_top}%) with no risk. Worth it once the emergency fund is full and cards are clear."),
                action: "edit",
                accounts: vec![d.id.clone()],
                ..Default::default()
            });
        }
    }

    let cards: Vec<&Account> = all.iter().filter(|a| ty(a).id == "credit_card" && a.credit_limit > 0).collect();
    if !cards.is_empty() {
        let used: i64 = cards.iter().map(|a| (-v(a)).max(0)).sum();
        let lim: i64 = cards.iter().map(|a| a.credit_limit).sum();
        let u = pct(used, lim);
        if u <= 30.0 {
            good.push(Good { id: "utilization", title: format!("Card use at {u}%"), body: "Under 30% of your limits, the usual advice.".into() });
        }
    }

    // Confirming types comes first: everything else depends on it.
    recs.sort_by(|a, b| a.tier.cmp(&b.tier).then((a.id != "types").cmp(&(b.id != "types"))).then(b.gain.cmp(&a.gain)));
    let yearly: i64 = recs.iter().filter(|r| r.gain_note.is_empty()).map(|r| r.gain).sum();
    json!({
        "year": year,
        "tax_rate": rate,
        "top_apy": apy_top,
        "emergency": em,
        "limits": limits,
        "recs": recs,
        "good": good,
        "yearly": yearly,
        "spare": spare,
        "needs_type": guesses(l, today),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(l: &mut Ledger, a: Account) {
        let id = a.id.clone();
        l.put(1, ACCOUNT, &id, &a);
    }

    fn sample() -> Ledger {
        let mut l = Ledger::with_defaults(1, 1000);
        l.set_setting(1, "profile", json!({"age": 32, "income": 9_600_000, "household": 1, "filing": "single", "state": "TX"}));
        let a = |id: &str, name: &str, subtype: &str, balance: i64| Account {
            id: id.into(),
            name: name.into(),
            subtype: subtype.into(),
            kind: at::kind_of(subtype).unwrap().into(),
            balance,
            currency: "USD".into(),
            ..Default::default()
        };
        put(&mut l, Account { purpose: "spending".into(), apy: 0.01, ..a("chk", "Everyday Checking", "checking", 684_000) });
        put(&mut l, Account { purpose: "general".into(), apy: 0.01, ..a("sav", "Savings", "savings", 920_000) });
        put(&mut l, Account { purpose: "emergency".into(), apy: 4.0, ..a("rainy", "Rainy Day", "hysa", 1_250_000) });
        put(&mut l, a("brk", "Brokerage", "brokerage", 2_139_000));
        put(
            &mut l,
            Account { contributed: 1_800_000, contributed_year: 2026, contribution_pct: 19.0, match_pct: 4.0, ..a("k", "Work 401(k)", "k401", 7_958_000) },
        );
        put(&mut l, Account { contributed: 400_000, contributed_year: 2026, ..a("roth", "Roth IRA", "roth_ira", 1_420_000) });
        put(&mut l, Account { contributed: 260_000, contributed_year: 2026, ..a("hsa", "HSA", "hsa", 390_000) });
        put(&mut l, Account { apr: 24.99, credit_limit: 750_000, ..a("card", "Rewards Card", "credit_card", -186_500) });
        put(&mut l, Account { apr: 6.9, ..a("auto", "Car loan", "auto_loan", -1_120_000) });
        put(
            &mut l,
            Account {
                id: "new".into(),
                name: "SAVINGS 4410".into(),
                kind: "savings".into(),
                apy: 4.0,
                balance: 10_000,
                currency: "USD".into(),
                ..Default::default()
            },
        );
        l
    }

    fn rec_ids(m: &Value) -> Vec<String> {
        m["recs"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn advice_reads_the_account_mix() {
        let l = sample();
        let m = mix(&l, "2026-12-06");
        let ids = rec_ids(&m);
        assert_eq!(ids[0], "types", "unconfirmed types come first: {ids:?}");
        assert!(ids.contains(&"card:card".to_string()));
        assert!(ids.contains(&"idle:sav".to_string()));
        assert!(ids.contains(&"hsa_invest:hsa".to_string()));
        assert!(ids.contains(&"room:work".to_string()));
        assert!(ids.contains(&"room:ira".to_string()));
        assert!(ids.contains(&"room:hsa".to_string()));
        assert!(ids.contains(&"tax_mix".to_string()));
        assert!(ids.contains(&"loan:auto".to_string()));
        let work = m["limits"].as_array().unwrap().iter().find(|x| x["family"] == "work").unwrap();
        assert_eq!(work["contributed"], 1_800_000);
        assert_eq!(work["limit"], 2_450_000);
        assert_eq!(work["next_year_limit"], 2_550_000);
        assert_eq!(work["days_left"], 25);
        let ira = m["limits"].as_array().unwrap().iter().find(|x| x["family"] == "ira").unwrap();
        assert_eq!(ira["due"], "2027-04-15");
        // The card costs about 24.99% of its balance a year.
        let card = m["recs"].as_array().unwrap().iter().find(|r| r["id"] == "card:card").unwrap();
        assert_eq!(card["gain"], 46_606);
        // Moving 9,200 from 0.01% to 4% earns about 367 more a year.
        let idle = m["recs"].as_array().unwrap().iter().find(|r| r["id"] == "idle:sav").unwrap();
        assert_eq!(idle["gain"], 36_708);
        assert!(m["good"].as_array().unwrap().iter().any(|g| g["id"] == "match"));
        assert_eq!(m["needs_type"][0]["subtype"], "hysa");
    }

    #[test]
    fn emergency_fund_is_the_tagged_accounts() {
        let mut l = sample();
        assert_eq!(emergency(&l, "2026-12-06").accounts, vec!["rainy".to_string()]);
        let mut r: Account = l.get(ACCOUNT, "rainy").unwrap();
        r.purpose = "general".into();
        put(&mut l, r);
        let m = mix(&l, "2026-12-06");
        assert!(rec_ids(&m).contains(&"emergency_pick".to_string()));
    }

    #[test]
    fn match_shortfall_comes_first() {
        let mut l = sample();
        let mut k: Account = l.get(ACCOUNT, "k").unwrap();
        k.contribution_pct = 2.0;
        put(&mut l, k);
        let ids = rec_ids(&mix(&l, "2026-12-06"));
        let i = ids.iter().position(|x| x == "match").unwrap();
        assert!(i <= 2, "{ids:?}");
    }

    #[test]
    fn net_worth_splits_by_type_tax_and_access() {
        let l = sample();
        let nw = reports::net_worth(&l, "2026-12-06");
        let get = |v: &[reports::Slice], k: &str| v.iter().find(|s| s.key == k).map(|s| s.value).unwrap_or(0);
        assert_eq!(get(&nw.by_type, "retirement"), 7_958_000 + 1_420_000 + 390_000);
        assert_eq!(get(&nw.by_tax, "pre_tax"), 7_958_000);
        assert_eq!(nw.pre_tax, 7_958_000);
        assert_eq!(get(&nw.by_tax, "tax_free"), 1_420_000 + 390_000);
        assert_eq!(get(&nw.by_access, "now"), 684_000 + 920_000 + 1_250_000 + 10_000);
        assert_eq!(nw.by_type.iter().map(|s| s.value).sum::<i64>(), nw.assets);
        assert_eq!(nw.needs_type, 1);
        assert_eq!(nw.by_type[0].key, "cash");
    }
}
