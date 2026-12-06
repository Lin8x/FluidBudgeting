//! Account types: the exact kind of each account (checking, high-yield savings, 401(k), Roth IRA,
//! HSA, credit card, ...), and what each type means for net worth: which group it counts in, how
//! it's taxed, how fast the money can be spent, and which yearly contribution limit applies.
//!
//! `Account::kind` stays the broad class the rest of the core already understands (checking,
//! savings, credit, investment, retirement, ...). `Account::subtype` is the exact type; saving one
//! also sets `kind` (see `kind_of`). Accounts without a subtype get one guessed from their name.

use crate::ledger::Ledger;
use crate::model::*;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, Serialize)]
pub struct AcctType {
    pub id: &'static str,
    pub label: &'static str,
    /// Section in the type picker.
    pub section: &'static str,
    /// The broad `Account::kind` this type maps to.
    pub kind: &'static str,
    /// Net worth group: cash, investments, retirement, property, debt.
    pub group: &'static str,
    /// Tax treatment: cash, taxable, pre_tax, tax_free, property, debt.
    pub tax: &'static str,
    /// How fast it can be spent: now, days, retirement, hard, debt.
    pub access: &'static str,
    /// Contribution limit family: work, ira, simple, hsa, or "".
    pub limit: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn t(
    id: &'static str,
    label: &'static str,
    section: &'static str,
    kind: &'static str,
    group: &'static str,
    tax: &'static str,
    access: &'static str,
    limit: &'static str,
) -> AcctType {
    AcctType { id, label, section, kind, group, tax, access, limit }
}

pub const SECTIONS: &[&str] = &["cash", "investing", "workplace", "ira", "health_education", "property", "debts"];

pub const TYPES: &[AcctType] = &[
    t("checking", "Checking", "cash", "checking", "cash", "cash", "now", ""),
    t("savings", "Savings", "cash", "savings", "cash", "cash", "now", ""),
    t("hysa", "High-yield savings", "cash", "savings", "cash", "cash", "now", ""),
    t("money_market", "Money market", "cash", "savings", "cash", "cash", "now", ""),
    t("cd", "CD", "cash", "savings", "cash", "cash", "days", ""),
    t("cash", "Cash on hand", "cash", "cash", "cash", "cash", "now", ""),
    t("brokerage", "Brokerage", "investing", "investment", "investments", "taxable", "days", ""),
    t("crypto", "Crypto", "investing", "crypto", "investments", "taxable", "days", ""),
    t("custodial", "Custodial (UTMA/UGMA)", "investing", "investment", "investments", "taxable", "days", ""),
    t("k401", "401(k)", "workplace", "retirement", "retirement", "pre_tax", "retirement", "work"),
    t("roth_k401", "Roth 401(k)", "workplace", "retirement", "retirement", "tax_free", "retirement", "work"),
    t("b403", "403(b)", "workplace", "retirement", "retirement", "pre_tax", "retirement", "work"),
    t("b457", "457(b)", "workplace", "retirement", "retirement", "pre_tax", "retirement", "work"),
    t("tsp", "Thrift Savings Plan", "workplace", "retirement", "retirement", "pre_tax", "retirement", "work"),
    t("solo_k401", "Solo 401(k)", "workplace", "retirement", "retirement", "pre_tax", "retirement", "work"),
    t("pension", "Pension", "workplace", "retirement", "retirement", "pre_tax", "retirement", ""),
    t("trad_ira", "Traditional IRA", "ira", "retirement", "retirement", "pre_tax", "retirement", "ira"),
    t("roth_ira", "Roth IRA", "ira", "retirement", "retirement", "tax_free", "retirement", "ira"),
    t("rollover_ira", "Rollover IRA", "ira", "retirement", "retirement", "pre_tax", "retirement", "ira"),
    t("sep_ira", "SEP IRA", "ira", "retirement", "retirement", "pre_tax", "retirement", ""),
    t("simple_ira", "SIMPLE IRA", "ira", "retirement", "retirement", "pre_tax", "retirement", "simple"),
    t("hsa", "HSA", "health_education", "retirement", "retirement", "tax_free", "retirement", "hsa"),
    t("plan529", "529 college savings", "health_education", "investment", "investments", "tax_free", "days", ""),
    t("home", "Home", "property", "property", "property", "property", "hard", ""),
    t("vehicle", "Vehicle", "property", "vehicle", "property", "property", "hard", ""),
    t("other_asset", "Other asset", "property", "other", "property", "property", "hard", ""),
    t("credit_card", "Credit card", "debts", "credit", "debt", "debt", "debt", ""),
    t("student_loan", "Student loan", "debts", "loan", "debt", "debt", "debt", ""),
    t("auto_loan", "Auto loan", "debts", "loan", "debt", "debt", "debt", ""),
    t("mortgage", "Mortgage", "debts", "mortgage", "debt", "debt", "debt", ""),
    t("heloc", "Home equity line", "debts", "loan", "debt", "debt", "debt", ""),
    t("personal_loan", "Personal loan", "debts", "loan", "debt", "debt", "debt", ""),
    t("loc", "Line of credit", "debts", "loan", "debt", "debt", "debt", ""),
    t("bnpl", "Buy now, pay later", "debts", "loan", "debt", "debt", "debt", ""),
    t("medical", "Medical debt", "debts", "loan", "debt", "debt", "debt", ""),
    t("other_debt", "Other debt", "debts", "loan", "debt", "debt", "debt", ""),
];

pub const CASH: &[&str] = &["checking", "savings", "hysa", "money_market", "cd", "cash"];
pub const PURPOSES: &[&str] = &["spending", "emergency", "goal", "general"];

pub fn get(id: &str) -> Option<&'static AcctType> {
    TYPES.iter().find(|x| x.id == id)
}

/// The broad kind a subtype maps to, for code that only knows kinds.
pub fn kind_of(subtype: &str) -> Option<&'static str> {
    get(subtype).map(|x| x.kind)
}

/// The type used for an account when none was confirmed: from the old broad kind.
fn from_kind(kind: &str) -> &'static str {
    match kind {
        "checking" => "checking",
        "savings" => "savings",
        "credit" => "credit_card",
        "investment" => "brokerage",
        "retirement" => "k401",
        "crypto" => "crypto",
        "loan" => "personal_loan",
        "mortgage" => "mortgage",
        "property" => "home",
        "vehicle" => "vehicle",
        "cash" => "cash",
        _ => "other_asset",
    }
}

/// Guess an account's type from its name, institution, kind and rate. Returns the type and a
/// short reason, which the app shows when it asks you to confirm.
pub fn guess(a: &Account) -> (&'static str, &'static str) {
    let n = format!(" {} {} ", a.name, a.institution).to_lowercase().replace(['(', ')', '-', '_', '.', '/'], " ");
    let has = |w: &str| n.contains(w);
    let liability = a.is_liability() || a.balance < 0;
    let rules: &[(bool, &str, &str)] = &[
        (has("roth") && (has("401k") || has("401 k")), "roth_k401", "the name says Roth 401(k)"),
        (has("roth"), "roth_ira", "the name says Roth"),
        (has("401k") || has("401 k"), "k401", "the name says 401(k)"),
        (has("403b") || has("403 b"), "b403", "the name says 403(b)"),
        (has("457"), "b457", "the name says 457"),
        (has(" tsp ") || has("thrift savings"), "tsp", "the name says TSP"),
        (has(" sep "), "sep_ira", "the name says SEP"),
        (has("simple ira"), "simple_ira", "the name says SIMPLE IRA"),
        (has("rollover"), "rollover_ira", "the name says rollover"),
        (has(" ira "), "trad_ira", "the name says IRA"),
        (has(" hsa ") || has("health savings"), "hsa", "the name says HSA"),
        (has("529") || has("college sav"), "plan529", "the name says 529"),
        (has("pension"), "pension", "the name says pension"),
        (has("utma") || has("ugma") || has("custodial"), "custodial", "the name says custodial"),
        (has("high yield") || has("hysa"), "hysa", "the name says high-yield"),
        (has("money market") || has(" mma ") || has(" mmf "), "money_market", "the name says money market"),
        (has(" cd ") || has("certificate"), "cd", "the name says CD"),
        (has("mortgage"), "mortgage", "the name says mortgage"),
        (has("heloc") || has("home equity"), "heloc", "the name says home equity"),
        (has("student"), "student_loan", "the name says student loan"),
        (liability && (has("auto") || has(" car ") || has("vehicle")), "auto_loan", "it's a car loan by its name"),
        (has("affirm") || has("klarna") || has("afterpay") || has("pay later"), "bnpl", "the name says pay later"),
        (has("crypto") || has("bitcoin") || has("coin"), "crypto", "the name says crypto"),
        (has("brokerage") || has("individual") || has(" indiv ") || has("taxable") || has("joint wros"), "brokerage", "the name says brokerage"),
        (liability && (has("card") || has("visa") || has("mastercard") || has("amex") || has("rewards")), "credit_card", "it's a card by its name"),
        (has("checking"), "checking", "the name says checking"),
        (a.kind == "savings" && a.apy >= 2.0, "hysa", "it pays a high rate"),
        (has("saving"), "savings", "the name says savings"),
    ];
    if let Some((_, id, why)) = rules.iter().find(|r| r.0) {
        // A name match never turns a debt into an asset or the other way round.
        let g = get(id).map(|x| x.group == "debt").unwrap_or(false);
        if g == liability || !a.kind.is_empty() && kind_of(id) == Some(a.kind.as_str()) {
            return (id, why);
        }
    }
    (from_kind(&a.kind), "of the account kind your bank reported")
}

/// The type an account counts as: its confirmed subtype, else the guess.
pub fn effective(a: &Account) -> &'static AcctType {
    get(&a.subtype).unwrap_or_else(|| get(guess(a).0).unwrap_or(&TYPES[0]))
}

/// Guess what a cash account is for when you haven't said.
pub fn purpose_of(a: &Account) -> &'static str {
    match a.purpose.as_str() {
        "spending" => "spending",
        "emergency" => "emergency",
        "goal" => "goal",
        "general" => "general",
        _ => {
            let n = a.name.to_lowercase();
            let t = effective(a).id;
            if !CASH.contains(&t) {
                ""
            } else if n.contains("emergency") || n.contains("rainy") {
                "emergency"
            } else if t == "checking" || t == "cash" {
                "spending"
            } else {
                "general"
            }
        }
    }
}

pub fn needs_type(a: &Account) -> bool {
    get(&a.subtype).is_none()
}

// ---------------------------------------------------------------------------------------
// Yearly contribution limits (IRS). Later years use the newest known year.
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Limits {
    pub year: i32,
    /// 401(k), 403(b), governmental 457(b), TSP employee deferrals (dollars).
    pub work: i64,
    pub work_catch_up_50: i64,
    pub work_catch_up_60_63: i64,
    pub ira: i64,
    pub ira_catch_up_50: i64,
    pub simple: i64,
    pub simple_catch_up_50: i64,
    pub hsa_self: i64,
    pub hsa_family: i64,
    pub hsa_catch_up_55: i64,
    /// Roth IRA income phase-out starts (modified AGI, dollars).
    pub roth_single: (i64, i64),
    pub roth_joint: (i64, i64),
}

/// IRS IR-2025-111 and Rev. Proc. 2025-19 (2026); IR-2026-136 and the 2027 HSA notice (2027).
pub const LIMITS: &[Limits] = &[
    Limits {
        year: 2026,
        work: 24_500,
        work_catch_up_50: 8_000,
        work_catch_up_60_63: 11_250,
        ira: 7_500,
        ira_catch_up_50: 1_100,
        simple: 17_000,
        simple_catch_up_50: 4_000,
        hsa_self: 4_400,
        hsa_family: 8_750,
        hsa_catch_up_55: 1_000,
        roth_single: (153_000, 168_000),
        roth_joint: (242_000, 252_000),
    },
    Limits {
        year: 2027,
        work: 25_500,
        work_catch_up_50: 8_500,
        work_catch_up_60_63: 11_750,
        ira: 7_500,
        ira_catch_up_50: 1_100,
        simple: 17_500,
        simple_catch_up_50: 4_000,
        hsa_self: 4_500,
        hsa_family: 9_000,
        hsa_catch_up_55: 1_000,
        roth_single: (158_000, 173_000),
        roth_joint: (250_000, 260_000),
    },
];

pub fn limits(year: i32) -> &'static Limits {
    LIMITS.iter().rev().find(|x| x.year <= year).unwrap_or(&LIMITS[0])
}

/// Your limit for a family in a year, in minor units, with age catch-ups.
pub fn limit_for(family: &str, year: i32, age: u32, family_hsa: bool) -> i64 {
    let y = limits(year);
    let dollars = match family {
        "work" => {
            y.work
                + match age {
                    60..=63 => y.work_catch_up_60_63,
                    50.. => y.work_catch_up_50,
                    _ => 0,
                }
        }
        "ira" => y.ira + if age >= 50 { y.ira_catch_up_50 } else { 0 },
        "simple" => y.simple + if age >= 50 { y.simple_catch_up_50 } else { 0 },
        "hsa" => (if family_hsa { y.hsa_family } else { y.hsa_self }) + if age >= 55 { y.hsa_catch_up_55 } else { 0 },
        _ => 0,
    };
    dollars * 100
}

/// Last day to put money in for `year`: Dec 31 for workplace plans, the tax deadline for IRAs and HSAs.
pub fn deadline(family: &str, year: i32) -> String {
    match family {
        "ira" | "hsa" => format!("{}-04-15", year + 1),
        _ => format!("{year}-12-31"),
    }
}

/// Words that mark money coming into a retirement account that isn't a contribution.
const NOT_CONTRIBUTION: &[&str] = &["dividend", "interest", "reinvest", "gain", "rollover", "transfer from", "fee", "rebate", "distribution"];

/// Money put into an account during `year` (minor units): what you entered for that year, else
/// deposits seen in its transactions.
pub fn contributed(l: &Ledger, a: &Account, year: i32) -> i64 {
    if a.contributed_year == year && a.contributed > 0 {
        return a.contributed;
    }
    let y = year.to_string();
    l.list::<Txn>(TXN)
        .iter()
        .filter(|t| t.account == a.id && t.amount > 0 && t.date.starts_with(&y))
        .filter(|t| {
            let p = format!("{} {}", t.payee, t.memo).to_lowercase();
            !NOT_CONTRIBUTION.iter().any(|w| p.contains(w))
        })
        .map(|t| t.amount)
        .sum()
}

/// The type list for the apps' pickers.
pub fn catalog() -> Value {
    json!({
        "sections": SECTIONS,
        "types": TYPES,
        "purposes": PURPOSES,
        "limits": LIMITS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acct(name: &str, kind: &str, balance: i64) -> Account {
        Account { name: name.into(), kind: kind.into(), balance, ..Default::default() }
    }

    #[test]
    fn every_type_has_a_known_group_and_kind() {
        for x in TYPES {
            assert!(["cash", "investments", "retirement", "property", "debt"].contains(&x.group), "{}", x.id);
            assert!(SECTIONS.contains(&x.section), "{}", x.id);
            let a = Account { kind: x.kind.into(), ..Default::default() };
            assert_eq!(a.is_liability(), x.group == "debt", "{}", x.id);
        }
        let ids: std::collections::HashSet<_> = TYPES.iter().map(|x| x.id).collect();
        assert_eq!(ids.len(), TYPES.len());
    }

    #[test]
    fn guesses_types_from_names() {
        assert_eq!(guess(&acct("INDIV ROTH ••7731", "investment", 1)).0, "roth_ira");
        assert_eq!(guess(&acct("Roth 401(k)", "retirement", 1)).0, "roth_k401");
        assert_eq!(guess(&acct("ACME 401K PLAN", "investment", 1)).0, "k401");
        assert_eq!(guess(&acct("HSA CASH ••0912", "savings", 1)).0, "hsa");
        assert_eq!(guess(&acct("Online Savings", "savings", 1)).0, "savings");
        let mut hy = acct("SAVINGS ••4410", "savings", 1);
        hy.apy = 4.0;
        assert_eq!(guess(&hy).0, "hysa");
        assert_eq!(guess(&acct("Sapphire Visa", "credit", -500)).0, "credit_card");
        assert_eq!(guess(&acct("Auto Loan", "loan", -500)).0, "auto_loan");
        // A name never flips an asset into a debt.
        assert_eq!(guess(&acct("Car fund", "savings", 500)).0, "savings");
        assert_eq!(guess(&acct("Something", "mortgage", -1)).0, "mortgage");
    }

    #[test]
    fn limits_follow_the_year_and_age() {
        assert_eq!(limit_for("work", 2026, 32, false), 2_450_000);
        assert_eq!(limit_for("work", 2027, 32, false), 2_550_000);
        assert_eq!(limit_for("work", 2026, 61, false), 2_450_000 + 1_125_000);
        assert_eq!(limit_for("work", 2026, 52, false), 2_450_000 + 800_000);
        assert_eq!(limit_for("ira", 2030, 40, false), 750_000);
        assert_eq!(limit_for("hsa", 2026, 30, true), 875_000);
        assert_eq!(limit_for("hsa", 2027, 56, false), 550_000);
        assert_eq!(deadline("ira", 2026), "2027-04-15");
        assert_eq!(deadline("work", 2026), "2026-12-31");
    }

    #[test]
    fn contributions_come_from_deposits_unless_entered() {
        let mut l = Ledger::with_defaults(1, 1000);
        let a = Account { id: "r".into(), name: "Roth IRA".into(), kind: "retirement".into(), subtype: "roth_ira".into(), ..Default::default() };
        l.put(1, ACCOUNT, "r", &a);
        for (i, (d, amt, p)) in
            [("2026-02-01", 50_000, "Contribution"), ("2026-03-01", 1_200, "Dividend"), ("2025-12-01", 50_000, "Contribution")].iter().enumerate()
        {
            let t = Txn { id: format!("t{i}"), account: "r".into(), date: d.to_string(), amount: *amt, payee: p.to_string(), ..Default::default() };
            l.put(2, TXN, &t.id.clone(), &t);
        }
        assert_eq!(contributed(&l, &a, 2026), 50_000);
        let manual = Account { contributed: 400_000, contributed_year: 2026, ..a.clone() };
        assert_eq!(contributed(&l, &manual, 2026), 400_000);
        assert_eq!(contributed(&l, &manual, 2027), 0);
    }
}
