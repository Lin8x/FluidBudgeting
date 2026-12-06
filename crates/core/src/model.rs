//! Typed views over the replicated store. Amounts are integer minor units (cents).

use serde::{Deserialize, Serialize};

pub const ACCOUNT: &str = "account";
pub const TXN: &str = "txn";
pub const CATEGORY: &str = "category";
pub const RULE: &str = "rule";
pub const BUDGET: &str = "budget";
pub const HOLDING: &str = "holding";
pub const SNAPSHOT: &str = "snapshot";
pub const LINK: &str = "link";
pub const SETTING: &str = "setting";
pub const RATE: &str = "rate";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Account {
    pub id: String,
    pub name: String,
    /// checking, savings, credit, investment, retirement, crypto, loan, mortgage,
    /// property, vehicle, cash, other
    pub kind: String,
    pub currency: String,
    /// Signed balance in minor units; liabilities are negative.
    pub balance: i64,
    pub balance_date: String,
    pub institution: String,
    /// Linked app id for "Open bank app".
    pub link: String,
    /// Expected annual growth in percent (negative for depreciating assets).
    pub growth_rate: f64,
    /// Monthly contribution in minor units, used by forecasts.
    pub contribution: i64,
    /// Source of automatic updates: "", "simplefin", "prices", "estimate".
    pub source: String,
    pub external_id: String,
    pub hidden: bool,
    pub archived: bool,
    /// Credit cards and lines: limit in minor units (positive).
    pub credit_limit: i64,
    /// Yearly interest rate in percent, for cards and loans.
    pub apr: f64,
    /// Minimum monthly payment in minor units (positive).
    pub min_payment: i64,
    /// Credit cards and loans: day of the month the payment is due (1-31, 0 = unknown).
    pub due_day: u32,
    /// Exact account type from `acct_types::TYPES` (hysa, roth_ira, k401, hsa, ...). Empty
    /// means it hasn't been confirmed yet: a type is guessed from the name and `kind`.
    pub subtype: String,
    /// Cash accounts: what the money is for: spending, emergency, goal, general.
    pub purpose: String,
    /// Yearly interest rate paid, in percent (cash accounts).
    pub apy: f64,
    /// Retirement and HSA: money put in during `contributed_year`, in minor units. When it's
    /// for another year it is ignored and contributions come from transactions instead.
    pub contributed: i64,
    pub contributed_year: i32,
    /// Workplace plans: percent of pay you put in, and the employer match cap in percent.
    pub contribution_pct: f64,
    pub match_pct: f64,
    /// HSA: whether the money is invested (false means it sits in HSA cash).
    pub invested: bool,
}

impl Account {
    pub fn is_liability(&self) -> bool {
        matches!(self.kind.as_str(), "credit" | "loan" | "mortgage")
    }
    pub fn is_investment(&self) -> bool {
        matches!(self.kind.as_str(), "investment" | "retirement" | "crypto")
    }
    pub fn is_estimated_asset(&self) -> bool {
        matches!(self.kind.as_str(), "property" | "vehicle" | "other")
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Txn {
    pub id: String,
    pub account: String,
    pub date: String,
    /// Negative is money out.
    pub amount: i64,
    /// Payee as the bank wrote it.
    pub payee: String,
    /// Normalized vendor key; rules are keyed on this.
    pub vendor: String,
    /// Per-transaction override; empty means "use the vendor rule".
    pub category: String,
    pub memo: String,
    pub external_id: String,
    pub pending: bool,
    pub transfer: bool,
    /// "yes" or "no" to override random-charge detection; empty means automatic.
    pub random: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub group: String,
    pub color: String,
    pub icon: String,
    pub income: bool,
    /// Excluded from spending totals (transfers).
    pub excluded: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Rule {
    /// The vendor key.
    pub id: String,
    pub category: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Budget {
    pub id: String,
    pub category: String,
    /// Monthly limit, minor units, positive.
    pub amount: i64,
    pub rollover: bool,
    /// First month (YYYY-MM) the budget applies.
    pub start: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Holding {
    pub id: String,
    pub account: String,
    pub symbol: String,
    pub name: String,
    pub quantity: f64,
    /// Unit price in major units of the account currency.
    pub price: f64,
    pub price_date: String,
    /// Total cost basis, minor units.
    pub cost_basis: i64,
    /// stock, etf, fund, crypto, bond, cash
    pub class: String,
}

impl Holding {
    pub fn value_minor(&self) -> i64 {
        (self.quantity * self.price * 100.0).round() as i64
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Snapshot {
    /// The date.
    pub id: String,
    pub assets: i64,
    pub liabilities: i64,
    pub investments: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Link {
    pub id: String,
    pub name: String,
    pub web: String,
    /// iOS URL scheme, e.g. `chase://`.
    pub ios: String,
    /// Android package name, e.g. `com.chase.sig.android`.
    pub android: String,
    pub kind: String,
}
