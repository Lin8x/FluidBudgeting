//! U.S. economics used by the dashboard: inflation by region and category, future
//! inflation assumptions, federal and state taxes, regional living costs, salary
//! benchmarks and the "can I live on this salary?" check.
//!
//! Every figure here is a published statistic or a clearly labeled estimate. Inflation
//! figures can be refreshed at runtime (`set_setting inflation_data`), so the app stays
//! current between releases.

use crate::date;
use crate::ledger::Ledger;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------------------
// Inflation now
// ---------------------------------------------------------------------------------------

/// Year-over-year CPI-U change (percent) for one area.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AreaInflation {
    pub id: String,
    pub name: String,
    /// Reference month of the 12-month change, YYYY-MM.
    pub month: String,
    pub all: f64,
    pub core: Option<f64>,
    pub food: Option<f64>,
    pub energy: Option<f64>,
    pub shelter: Option<f64>,
    pub source: String,
}

/// U.S. city average detail by expenditure category.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CategoryInflation {
    pub id: String,
    pub name: String,
    pub pct: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct InflationData {
    pub as_of: String,
    pub areas: Vec<AreaInflation>,
    pub us_detail: Vec<CategoryInflation>,
    pub note: String,
}

const BLS_US: &str = "https://www.bls.gov/news.release/archives/cpi_10142026.htm";

#[allow(clippy::too_many_arguments)]
fn area(id: &str, name: &str, month: &str, all: f64, core: f64, food: f64, energy: f64, shelter: f64, source: &str) -> AreaInflation {
    AreaInflation {
        id: id.into(),
        name: name.into(),
        month: month.into(),
        all,
        core: Some(core),
        food: Some(food),
        energy: Some(energy),
        shelter: Some(shelter),
        source: source.into(),
    }
}

/// Built-in figures: the most recent published 12-month changes (BLS couldn't publish
/// October 2026 12-month changes because October 2025 wasn't collected).
pub fn builtin_inflation() -> InflationData {
    let cat = |id: &str, name: &str, pct: f64| CategoryInflation { id: id.into(), name: name.into(), pct };
    InflationData {
        as_of: "2026-09".into(),
        areas: vec![
            area("us", "United States", "2026-09", 3.7, 2.6, 2.5, 20.4, 3.2, BLS_US),
            area(
                "northeast",
                "Northeast",
                "2026-09",
                4.2,
                3.1,
                2.3,
                23.1,
                4.4,
                "https://www.bls.gov/regions/mid-atlantic/news-release/2026/consumerpriceindex_northeast_20261014.htm",
            ),
            area(
                "midwest",
                "Midwest",
                "2026-09",
                4.2,
                3.0,
                2.6,
                22.0,
                4.4,
                "https://www.bls.gov/regions/mountain-plains/news-release/2026/consumerpriceindex_midwest_20261014.htm",
            ),
            area(
                "south",
                "South",
                "2026-09",
                3.4,
                2.1,
                2.2,
                20.1,
                2.3,
                "https://www.bls.gov/regions/southeast/news-release/2026/consumerpriceindex_south_20261014.htm",
            ),
            area(
                "west",
                "West",
                "2026-09",
                3.4,
                2.4,
                2.8,
                17.6,
                3.0,
                "https://www.bls.gov/regions/west/news-release/2026/consumerpriceindex_west_20261014.htm",
            ),
            area(
                "miami",
                "Miami–Fort Lauderdale–West Palm Beach",
                "2026-08",
                3.7,
                3.3,
                1.0,
                14.8,
                3.0,
                "https://www.bls.gov/regions/southeast/news-release/2026/consumerpriceindex_miami_20260911.htm",
            ),
            area(
                "tampa",
                "Tampa–St. Petersburg–Clearwater",
                "2026-09",
                1.9,
                1.4,
                1.2,
                9.4,
                0.2,
                "https://www.bls.gov/regions/southeast/news-release/2026/consumerpriceindex_tampa_20261014.htm",
            ),
        ],
        us_detail: vec![
            cat("all", "All items", 3.7),
            cat("core", "Everything except food and energy", 2.6),
            cat("food_home", "Groceries", 1.8),
            cat("food_away", "Restaurants", 3.5),
            cat("gasoline", "Gasoline", 34.2),
            cat("electricity", "Electricity", 4.4),
            cat("gas_utility", "Natural gas service", 5.0),
            cat("rent", "Rent", 2.8),
            cat("owners", "Cost of owning a home (owners' equivalent rent)", 3.3),
            cat("medical", "Medical care", 1.5),
            cat("medical_services", "Doctors and hospitals", 2.5),
            cat("new_vehicles", "New cars", 0.6),
            cat("used_vehicles", "Used cars", -1.5),
            cat("auto_insurance", "Car insurance", -5.0),
            cat("transport_services", "Transportation services", 2.7),
            cat("apparel", "Clothing", 3.4),
        ],
        note: "12-month change in the Consumer Price Index (CPI-U), U.S. Bureau of Labor Statistics. Gas prices drove most of 2026's rise.".into(),
    }
}

/// Inflation data in use: a refreshed copy from settings when newer, else built-in.
pub fn inflation(l: &Ledger) -> InflationData {
    let builtin = builtin_inflation();
    match l.setting("inflation_data").and_then(|v| serde_json::from_value::<InflationData>(v).ok()) {
        Some(d) if d.as_of > builtin.as_of && !d.areas.is_empty() => d,
        _ => builtin,
    }
}

// ---------------------------------------------------------------------------------------
// Where you live
// ---------------------------------------------------------------------------------------

pub const STATES: &[(&str, &str, &str)] = &[
    ("AL", "Alabama", "south"),
    ("AK", "Alaska", "west"),
    ("AZ", "Arizona", "west"),
    ("AR", "Arkansas", "south"),
    ("CA", "California", "west"),
    ("CO", "Colorado", "west"),
    ("CT", "Connecticut", "northeast"),
    ("DE", "Delaware", "south"),
    ("DC", "District of Columbia", "south"),
    ("FL", "Florida", "south"),
    ("GA", "Georgia", "south"),
    ("HI", "Hawaii", "west"),
    ("ID", "Idaho", "west"),
    ("IL", "Illinois", "midwest"),
    ("IN", "Indiana", "midwest"),
    ("IA", "Iowa", "midwest"),
    ("KS", "Kansas", "midwest"),
    ("KY", "Kentucky", "south"),
    ("LA", "Louisiana", "south"),
    ("ME", "Maine", "northeast"),
    ("MD", "Maryland", "south"),
    ("MA", "Massachusetts", "northeast"),
    ("MI", "Michigan", "midwest"),
    ("MN", "Minnesota", "midwest"),
    ("MS", "Mississippi", "south"),
    ("MO", "Missouri", "midwest"),
    ("MT", "Montana", "west"),
    ("NE", "Nebraska", "midwest"),
    ("NV", "Nevada", "west"),
    ("NH", "New Hampshire", "northeast"),
    ("NJ", "New Jersey", "northeast"),
    ("NM", "New Mexico", "west"),
    ("NY", "New York", "northeast"),
    ("NC", "North Carolina", "south"),
    ("ND", "North Dakota", "midwest"),
    ("OH", "Ohio", "midwest"),
    ("OK", "Oklahoma", "south"),
    ("OR", "Oregon", "west"),
    ("PA", "Pennsylvania", "northeast"),
    ("RI", "Rhode Island", "northeast"),
    ("SC", "South Carolina", "south"),
    ("SD", "South Dakota", "midwest"),
    ("TN", "Tennessee", "south"),
    ("TX", "Texas", "south"),
    ("UT", "Utah", "west"),
    ("VT", "Vermont", "northeast"),
    ("VA", "Virginia", "south"),
    ("WA", "Washington", "west"),
    ("WV", "West Virginia", "south"),
    ("WI", "Wisconsin", "midwest"),
    ("WY", "Wyoming", "west"),
];

/// Metro areas with their own living-cost profile (and CPI where BLS publishes one).
pub const METROS: &[(&str, &str, &str)] = &[
    ("miami", "Miami / Fort Lauderdale / West Palm Beach", "FL"),
    ("tampa", "Tampa / St. Petersburg / Clearwater", "FL"),
    ("orlando", "Orlando", "FL"),
    ("jacksonville", "Jacksonville", "FL"),
    ("fl_other", "Elsewhere in Florida", "FL"),
];

/// The user's situation, stored as the `profile` setting. Everything is optional.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub job_title: String,
    pub state: String,
    pub metro: String,
    /// People in the household, including you.
    pub household: u32,
    /// Children under 18 in the household.
    pub children: u32,
    pub age: u32,
    /// Gross yearly income in minor units. 0 means "work it out from my transactions".
    pub income: i64,
    /// single, married
    pub filing: String,
    pub homeowner: bool,
    pub first_home_buyer: bool,
    pub employed: bool,
    pub self_employed: bool,
    pub student: bool,
    pub veteran: bool,
    pub disability: bool,
    pub pregnant: bool,
    pub has_health_insurance: bool,
}

pub fn profile(l: &Ledger) -> Profile {
    let mut p: Profile = l.setting("profile").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    if p.household == 0 {
        p.household = 1 + p.children;
    }
    p.state = p.state.to_uppercase();
    p
}

pub fn region_of(state: &str) -> &'static str {
    STATES.iter().find(|s| s.0 == state).map_or("us", |s| s.2)
}

pub fn state_name(state: &str) -> String {
    STATES.iter().find(|s| s.0 == state).map_or_else(|| "the U.S.".to_string(), |s| s.1.to_string())
}

/// The most specific CPI area for a profile: metro, then region, then U.S.
pub fn local_inflation(l: &Ledger, p: &Profile) -> AreaInflation {
    let data = inflation(l);
    let find = |id: &str| data.areas.iter().find(|a| a.id == id).cloned();
    find(&p.metro).or_else(|| find(region_of(&p.state))).or_else(|| find("us")).unwrap_or_else(|| builtin_inflation().areas[0].clone())
}

// ---------------------------------------------------------------------------------------
// Inflation ahead
// ---------------------------------------------------------------------------------------

/// Long-run yearly inflation assumptions (percent) by kind of spending. Defaults lean on
/// the Fed's 2% target plus each category's 20-year average gap to overall inflation.
pub fn default_assumptions() -> BTreeMap<String, f64> {
    [
        ("all", 2.6),
        ("housing", 3.4),
        ("food", 2.8),
        ("energy", 2.6),
        ("medical", 3.6),
        ("education", 4.0),
        ("childcare", 4.2),
        ("transport", 2.4),
        ("insurance", 4.0),
        ("goods", 1.6),
        ("services", 3.2),
        ("salary", 3.0),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

pub fn assumptions(l: &Ledger) -> BTreeMap<String, f64> {
    let mut a = default_assumptions();
    if let Some(Value::Object(m)) = l.setting("inflation_assumptions") {
        for (k, v) in m {
            if let Some(x) = v.as_f64() {
                if (-5.0..=25.0).contains(&x) {
                    a.insert(k, x);
                }
            }
        }
    }
    a
}

/// Which assumption a spending category follows.
pub fn kind_of_category(cat: &str) -> &'static str {
    match cat {
        "housing" => "housing",
        "groceries" | "dining" | "coffee" => "food",
        "utilities" | "fuel" => "energy",
        "health" => "medical",
        "education" => "education",
        "transport" => "transport",
        "insurance" => "insurance",
        "shopping" | "gifts" | "pets" => "goods",
        "subscriptions" | "entertainment" | "personal" | "travel" => "services",
        _ => "all",
    }
}

pub fn grow(amount: i64, pct: f64, years: f64) -> i64 {
    (amount as f64 * (1.0 + pct / 100.0).powf(years)).round() as i64
}

/// Everyday prices today (U.S. averages, rounded) and what they'd cost later.
const PRICES: &[(&str, &str, i64)] = &[
    ("rent", "Average 1-bedroom rent (month)", 150_000),
    ("groceries", "Groceries for one (month)", 45_000),
    ("gas", "Gallon of gas", 400),
    ("eggs", "Dozen eggs", 350),
    ("coffee", "Cup of coffee", 550),
    ("car", "New car", 4_900_000),
    ("home", "Median home", 42_000_000),
    ("college", "Year of public college, in state", 1_150_000),
    ("health", "Health insurance, family (year)", 2_700_000),
];

fn price_kind(id: &str) -> &'static str {
    match id {
        "rent" | "home" => "housing",
        "groceries" | "eggs" | "coffee" => "food",
        "gas" => "energy",
        "car" => "transport",
        "college" => "education",
        "health" => "insurance",
        _ => "all",
    }
}

/// Projected prices, your spending by category and the value of a dollar, for 5 to 30 years.
pub fn projections(l: &Ledger, today: &str) -> Value {
    let a = assumptions(l);
    let years = [1, 5, 10, 20, 30];
    let prices: Vec<Value> = PRICES
        .iter()
        .map(|(id, name, now)| {
            let pct = a[price_kind(id)];
            json!({"id": id, "name": name, "now": now, "pct": pct, "later": years.iter().map(|y| json!({"years": y, "amount": grow(*now, pct, *y as f64)})).collect::<Vec<_>>()})
        })
        .collect();
    // Your own average monthly spending by category over the last 3 complete months.
    let months = crate::reports::monthly(l, today, 4);
    let first = format!("{}-01", months.first().map_or(date::month_of(today), |m| m.month.as_str()));
    let last_day = date::format(date::parse(&format!("{}-01", date::month_of(today))).unwrap_or(0) - 1);
    let s = crate::reports::spending(l, &first, &last_day, 0);
    let mut yours = Vec::new();
    let mut total_now = 0i64;
    let mut total_later = [0i64; 5];
    for b in &s.by_category {
        let monthly = b.amount / 3;
        if monthly <= 0 {
            continue;
        }
        let pct = a[kind_of_category(&b.category)];
        total_now += monthly;
        let later: Vec<i64> = years.iter().map(|y| grow(monthly, pct, *y as f64)).collect();
        for (i, v) in later.iter().enumerate() {
            total_later[i] += v;
        }
        yours.push(json!({"category": b.category, "name": b.name, "color": b.color, "monthly": monthly, "pct": pct, "later": later}));
    }
    let dollar: Vec<Value> = years.iter().map(|y| json!({"years": y, "value": (100.0 / (1.0 + a["all"] / 100.0).powf(*y as f64)).round() as i64})).collect();
    json!({
        "years": years,
        "assumptions": a,
        "defaults": default_assumptions(),
        "prices": prices,
        "yours": yours,
        "yours_total": {"now": total_now, "later": total_later},
        "dollar": dollar,
    })
}

// ---------------------------------------------------------------------------------------
// Taxes (2026 tax year)
// ---------------------------------------------------------------------------------------

/// 2026 federal brackets (IRS Rev. Proc. 2025-32): (upper bound in dollars, rate).
const FED_SINGLE: &[(f64, f64)] =
    &[(12_400.0, 0.10), (50_400.0, 0.12), (105_700.0, 0.22), (201_775.0, 0.24), (256_225.0, 0.32), (640_600.0, 0.35), (f64::MAX, 0.37)];
const FED_MARRIED: &[(f64, f64)] =
    &[(24_800.0, 0.10), (100_800.0, 0.12), (211_400.0, 0.22), (403_550.0, 0.24), (512_450.0, 0.32), (768_700.0, 0.35), (f64::MAX, 0.37)];
const STD_SINGLE: f64 = 16_100.0;
const STD_MARRIED: f64 = 32_200.0;
const SS_WAGE_BASE: f64 = 184_500.0;

/// Rough effective state income tax rate on middle incomes, percent. Estimates only.
pub(crate) fn state_rate(state: &str) -> f64 {
    match state {
        "AK" | "FL" | "NV" | "NH" | "SD" | "TN" | "TX" | "WA" | "WY" => 0.0,
        "CA" => 5.0,
        "NY" | "OR" | "MN" | "HI" | "DC" => 5.5,
        "NJ" | "VT" | "ME" | "WI" | "CT" | "MD" => 4.5,
        "MA" | "IL" | "UT" | "CO" | "KY" | "MI" | "IN" | "PA" | "NC" | "AZ" | "OH" | "ND" | "MS" => 3.0,
        _ => 4.0,
    }
}

#[derive(Debug, Serialize)]
pub struct TakeHome {
    pub gross: i64,
    pub federal: i64,
    pub fica: i64,
    pub state: i64,
    pub net: i64,
    pub monthly: i64,
    pub effective_rate: f64,
}

/// Estimated take-home pay from gross yearly income (minor units).
pub fn take_home(gross_minor: i64, filing: &str, state: &str, children: u32) -> TakeHome {
    let g = gross_minor as f64 / 100.0;
    let married = filing == "married";
    let (brackets, std) = if married { (FED_MARRIED, STD_MARRIED) } else { (FED_SINGLE, STD_SINGLE) };
    let taxable = (g - std).max(0.0);
    let mut fed = 0.0;
    let mut lower = 0.0;
    for (upper, rate) in brackets {
        if taxable > lower {
            fed += (taxable.min(*upper) - lower) * rate;
        }
        lower = *upper;
    }
    // Child Tax Credit, $2,200 per child under 17 (assumes all children qualify).
    fed = (fed - 2_200.0 * children as f64).max(0.0);
    let medicare_extra = if g > if married { 250_000.0 } else { 200_000.0 } { (g - if married { 250_000.0 } else { 200_000.0 }) * 0.009 } else { 0.0 };
    let fica = g.min(SS_WAGE_BASE) * 0.062 + g * 0.0145 + medicare_extra;
    let st = (g - std).max(0.0) * state_rate(state) / 100.0;
    let net = g - fed - fica - st;
    TakeHome {
        gross: gross_minor,
        federal: (fed * 100.0).round() as i64,
        fica: (fica * 100.0).round() as i64,
        state: (st * 100.0).round() as i64,
        net: (net * 100.0).round() as i64,
        monthly: (net * 100.0 / 12.0).round() as i64,
        effective_rate: if g > 0.0 { ((g - net) / g * 1000.0).round() / 10.0 } else { 0.0 },
    }
}

// ---------------------------------------------------------------------------------------
// Living costs
// ---------------------------------------------------------------------------------------

/// Monthly costs for one adult in dollars: (housing, food, transport, health, utilities,
/// phone+internet, personal+other). "Average" is a typical renter's budget; "higher end"
/// is a comfortable one. Built from HUD Fair Market Rents, USDA food plans and the BLS
/// Consumer Expenditure Survey, rounded. Estimates; tune them in Settings.
pub(crate) fn costs_for(area: &str) -> ([i64; 7], [i64; 7]) {
    let base_avg = [0, 430, 650, 360, 220, 140, 300];
    let base_high = [0, 560, 900, 560, 300, 190, 520];
    let (rent_avg, rent_high, factor) = match area {
        "miami" => (2_250, 3_000, 1.10),
        "tampa" => (1_700, 2_300, 1.02),
        "orlando" => (1_650, 2_200, 1.0),
        "jacksonville" => (1_450, 1_950, 0.98),
        "fl_other" | "FL" => (1_450, 1_950, 0.98),
        "northeast" => (1_800, 2_600, 1.08),
        "west" => (1_900, 2_700, 1.08),
        "midwest" => (1_150, 1_600, 0.94),
        "south" => (1_350, 1_850, 0.96),
        // Any other listed city: its own two-bedroom rent and price level.
        city => match crate::moving::METRO_DATA.iter().find(|m| m.0 == city) {
            Some(m) => ((m.4 as f64 * 0.85).round() as i64, (m.4 as f64 * 1.15).round() as i64, m.3 / 100.0),
            None => (1_500, 2_100, 1.0),
        },
    };
    let mut avg = base_avg.map(|x| (x as f64 * factor).round() as i64);
    let mut high = base_high.map(|x| (x as f64 * factor).round() as i64);
    avg[0] = rent_avg;
    high[0] = rent_high;
    (avg, high)
}

const COST_NAMES: [&str; 7] = ["Housing", "Food", "Transportation", "Health care", "Utilities", "Phone and internet", "Personal and other"];

pub(crate) fn household_costs(costs: [i64; 7], adults: u32, children: u32) -> [i64; 7] {
    let extra_adults = adults.saturating_sub(1) as f64;
    let kids = children as f64;
    // Larger homes, more food and more health care per person; shared utilities.
    let housing = costs[0] as f64 * (1.0 + 0.25 * (extra_adults + kids).min(3.0));
    let food = costs[1] as f64 * (1.0 + 0.9 * extra_adults + 0.65 * kids);
    let transport = costs[2] as f64 * (1.0 + 0.7 * extra_adults + 0.15 * kids);
    let health = costs[3] as f64 * (1.0 + 0.9 * extra_adults + 0.5 * kids);
    let utilities = costs[4] as f64 * (1.0 + 0.2 * (extra_adults + kids));
    let phone = costs[5] as f64 * (1.0 + 0.4 * extra_adults + 0.2 * kids);
    // Childcare is the big one for young kids: roughly $900 a month each, averaged across ages.
    let personal = costs[6] as f64 * (1.0 + 0.6 * extra_adults + 0.4 * kids) + 900.0 * kids * 0.5;
    [housing, food, transport, health, utilities, phone, personal].map(|x| (x * 100.0).round() as i64)
}

/// Can this salary cover average and higher-end living costs where you live?
pub fn survivability(l: &Ledger, p: &Profile, gross_minor: i64) -> Value {
    let area = if !p.metro.is_empty() {
        p.metro.clone()
    } else if !p.state.is_empty() {
        region_of(&p.state).to_string()
    } else {
        "us".into()
    };
    let area = if area == "south" && p.state == "FL" { "fl_other".to_string() } else { area };
    let (avg, high) = costs_for(&area);
    let adults = p.household.saturating_sub(p.children).max(1);
    let avg = household_costs(avg, adults, p.children);
    let high = household_costs(high, adults, p.children);
    let th = take_home(gross_minor, &p.filing, &p.state, p.children);
    let avg_total: i64 = avg.iter().sum();
    let high_total: i64 = high.iter().sum();
    // Leave room to save: 10% of take-home is the floor for "comfortable".
    let verdict = if th.monthly >= high_total + th.monthly / 10 {
        "comfortable"
    } else if th.monthly >= avg_total + th.monthly / 10 {
        "okay"
    } else if th.monthly >= avg_total {
        "tight"
    } else {
        "short"
    };
    let lines: Vec<Value> = (0..7).map(|i| json!({"name": COST_NAMES[i], "average": avg[i], "high": high[i]})).collect();
    // Income needed so average costs are 70% of take-home (room for saving and surprises).
    let needed_monthly_net = avg_total * 10 / 7;
    let needed_gross = gross_for_net(needed_monthly_net * 12, &p.filing, &p.state, p.children);
    let needed_high = gross_for_net(high_total * 12 * 10 / 8, &p.filing, &p.state, p.children);
    let _ = l;
    json!({
        "area": area,
        "gross": gross_minor,
        "take_home": th,
        "average": avg_total,
        "high": high_total,
        "lines": lines,
        "left_average": th.monthly - avg_total,
        "left_high": th.monthly - high_total,
        "verdict": verdict,
        "needed_gross": needed_gross,
        "needed_gross_high": needed_high,
    })
}

/// What the first-run "About you" answers unlock, before they're saved: local rent and prices,
/// whether the income covers local costs, take-home pay and an age-based investing mix.
/// `p` is the profile as typed so far; nothing is stored.
pub fn onboarding_preview(l: &Ledger, p: &Profile) -> Value {
    let metro = crate::moving::METRO_DATA.iter().find(|m| m.0 == p.metro);
    let place = match metro {
        Some(m) => m.1.to_string(),
        None if !p.state.is_empty() => state_name(&p.state),
        None => String::new(),
    };
    let salary = (p.income > 0).then(|| survivability(l, p, p.income));
    let age = if p.age > 0 { p.age } else { 35 };
    let mix = crate::invest::target_mix(age, "balanced", 0);
    let stocks: i32 = mix.iter().filter(|m| m.0.ends_with("stock")).map(|m| m.1).sum();
    json!({
        "place": place,
        "rent": metro.map(|m| m.4 * 100),
        "price_index": metro.map(|m| m.3),
        "salary": salary,
        "take_home": salary.as_ref().map(|s| s["take_home"]["monthly"].clone()),
        "stocks": stocks,
        "bonds": 100 - stocks,
        "age_known": p.age > 0,
    })
}

/// Gross income that yields `net_yearly` take-home (binary search on the tax model).
pub fn gross_for_net(net_yearly: i64, filing: &str, state: &str, children: u32) -> i64 {
    let (mut lo, mut hi) = (0i64, 200_000_000i64);
    for _ in 0..50 {
        let mid = (lo + hi) / 2;
        if take_home(mid, filing, state, children).net < net_yearly {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (hi + 99_999) / 100_000 * 100_000 // round up to the next $1,000
}

// ---------------------------------------------------------------------------------------
// Salary benchmarks
// ---------------------------------------------------------------------------------------

/// (keywords, occupation, U.S. median yearly wage in dollars). Approximate medians from the
/// BLS Occupational Employment and Wage Statistics; good for a ballpark, not a raise talk.
const OCCUPATIONS: &[(&str, &str, i64)] = &[
    ("software|developer|programmer|engineer software|web dev|frontend|backend|full stack", "Software developer", 133_000),
    ("data scientist|machine learning|ml engineer|ai engineer", "Data scientist", 112_000),
    ("data analyst|business analyst|analyst", "Analyst", 85_000),
    ("it support|help desk|technician it|desktop support", "IT support specialist", 61_000),
    ("network|sysadmin|system administrator|devops|cloud", "Network and systems administrator", 96_000),
    ("cyber|security analyst|infosec", "Information security analyst", 124_000),
    ("product manager|program manager|project manager", "Project or product manager", 100_000),
    ("manager|director|supervisor", "Manager", 105_000),
    ("ceo|chief|executive|vp|vice president", "Executive", 206_000),
    ("accountant|auditor|cpa|bookkeeper", "Accountant", 81_000),
    ("financial analyst|finance", "Financial analyst", 101_000),
    ("lawyer|attorney", "Lawyer", 151_000),
    ("paralegal|legal assistant", "Paralegal", 61_000),
    ("physician|doctor|surgeon", "Physician", 239_000),
    ("dentist", "Dentist", 179_000),
    ("pharmacist", "Pharmacist", 137_000),
    ("nurse practitioner|np", "Nurse practitioner", 129_000),
    ("registered nurse|rn|nurse", "Registered nurse", 94_000),
    ("lpn|licensed practical", "Licensed practical nurse", 62_000),
    ("medical assistant|cna|nursing assistant|caregiver|home health", "Medical or nursing assistant", 42_000),
    ("physical therapist", "Physical therapist", 101_000),
    ("teacher|educator", "Teacher", 66_000),
    ("professor|lecturer", "Professor", 85_000),
    ("teaching assistant|paraprofessional", "Teaching assistant", 35_000),
    ("social worker|counselor|therapist", "Counselor or social worker", 59_000),
    ("police|officer|deputy|sheriff", "Police officer", 76_000),
    ("firefighter", "Firefighter", 59_000),
    ("military|soldier|airman|sailor|marine", "Military (base pay and housing, average)", 60_000),
    ("electrician", "Electrician", 62_000),
    ("plumber|pipefitter", "Plumber", 62_000),
    ("hvac", "HVAC technician", 59_000),
    ("mechanic|technician auto|automotive", "Auto mechanic", 50_000),
    ("carpenter|construction|laborer", "Construction worker", 49_000),
    ("welder", "Welder", 51_000),
    ("truck driver|cdl|trucker", "Truck driver", 57_000),
    ("delivery|courier|driver", "Delivery driver", 42_000),
    ("warehouse|forklift|stocker|picker|packer", "Warehouse worker", 39_000),
    ("cashier", "Cashier", 31_000),
    ("retail|sales associate|store", "Retail salesperson", 34_000),
    ("server|waiter|waitress|bartender", "Server or bartender", 34_000),
    ("cook|chef|kitchen", "Cook", 36_000),
    ("barista|fast food|crew member", "Food service worker", 31_000),
    ("customer service|call center|support rep", "Customer service representative", 41_000),
    ("receptionist|front desk|administrative|admin assistant|secretary|office", "Administrative assistant", 46_000),
    ("sales rep|account executive|sales", "Sales representative", 70_000),
    ("real estate|realtor", "Real estate agent", 56_000),
    ("marketing", "Marketing specialist", 76_000),
    ("graphic designer|designer|ux|ui", "Designer", 67_000),
    ("writer|editor|journalist|content", "Writer or editor", 73_000),
    ("hairdresser|stylist|barber|cosmetologist", "Hairstylist or barber", 37_000),
    ("janitor|custodian|cleaner|housekeeper", "Janitor or housekeeper", 36_000),
    ("landscaper|groundskeeper", "Landscaper", 39_000),
    ("security guard", "Security guard", 38_000),
    ("pilot", "Airline pilot", 226_000),
    ("flight attendant", "Flight attendant", 68_000),
    ("engineer|mechanical|civil|electrical engineer", "Engineer", 102_000),
    ("scientist|chemist|biologist|researcher", "Scientist", 90_000),
    ("student|intern", "Student or intern", 30_000),
];

/// Rough wage level by state relative to the U.S. median.
pub(crate) fn state_wage_factor(state: &str) -> f64 {
    match state {
        "DC" => 1.35,
        "MA" | "CA" | "WA" | "NJ" | "CT" | "MD" | "NY" => 1.15,
        "CO" | "VA" | "MN" | "AK" | "HI" | "OR" | "IL" | "NH" | "RI" => 1.06,
        "MS" | "AR" | "WV" | "AL" | "LA" | "KY" | "SD" | "OK" | "NM" | "MT" | "ID" => 0.88,
        "FL" | "TN" | "SC" | "NC" | "GA" | "TX" | "AZ" | "NV" | "UT" | "IN" | "MO" | "OH" | "KS" | "NE" | "IA" | "WI" | "MI" | "PA" | "ME" | "WY" | "ND"
        | "VT" | "DE" => 0.95,
        _ => 1.0,
    }
}

pub fn salary_benchmark(job: &str, state: &str) -> Option<Value> {
    let j = format!(" {} ", job.to_lowercase().replace(['/', ',', '-'], " "));
    if j.trim().is_empty() {
        return None;
    }
    let (_, name, median) = OCCUPATIONS.iter().find(|(keys, _, _)| keys.split('|').any(|k| j.contains(&format!(" {k} ")) || j.contains(&format!(" {k}"))))?;
    let f = state_wage_factor(state);
    let local = (*median as f64 * f).round() as i64;
    Some(json!({
        "occupation": name,
        "us_median": median * 100,
        "local_median": local * 100,
        "low": (local as f64 * 0.7).round() as i64 * 100,
        "high": (local as f64 * 1.45).round() as i64 * 100,
        "source": "U.S. Bureau of Labor Statistics, Occupational Employment and Wage Statistics (approximate)",
    }))
}

/// Income: from the profile, else the last 12 months of income in transactions.
pub fn yearly_income(l: &Ledger, p: &Profile, today: &str) -> (i64, &'static str) {
    if p.income > 0 {
        return (p.income, "profile");
    }
    let m = crate::reports::monthly(l, today, 13);
    let done = &m[..m.len() - 1];
    let months_with_income = done.iter().filter(|x| x.income > 0).count() as i64;
    if months_with_income == 0 {
        return (0, "none");
    }
    let total: i64 = done.iter().map(|x| x.income).sum();
    // Transactions show take-home pay; estimate gross from it.
    let net_yearly = total * 12 / months_with_income;
    (gross_for_net(net_yearly, &p.filing, &p.state, p.children), "transactions")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_home_florida_has_no_state_tax() {
        let t = take_home(6_000_000, "single", "FL", 0);
        assert_eq!(t.state, 0);
        // $60k single, 2026: taxable 43,900 -> 1,240 + 3,780 = 5,020 federal; FICA 4,590.
        assert_eq!(t.federal, 502_000);
        assert_eq!(t.fica, 459_000);
        assert!(t.monthly > 400_000 && t.monthly < 430_000);
        let ca = take_home(6_000_000, "single", "CA", 0);
        assert!(ca.net < t.net);
    }

    #[test]
    fn gross_for_net_round_trips() {
        let g = gross_for_net(5_000_000, "single", "FL", 0);
        assert!(take_home(g, "single", "FL", 0).net >= 5_000_000);
        assert!(take_home(g - 200_000, "single", "FL", 0).net < 5_000_000);
    }

    #[test]
    fn salary_lookup_matches_titles() {
        let b = salary_benchmark("Senior Software Engineer", "FL").unwrap();
        assert_eq!(b["occupation"], "Software developer");
        assert!(salary_benchmark("Registered Nurse", "FL").unwrap()["occupation"] == "Registered nurse");
        assert!(salary_benchmark("", "FL").is_none());
    }

    #[test]
    fn survivability_verdicts() {
        let l = Ledger::new(1);
        let mut p = Profile { state: "FL".into(), metro: "miami".into(), household: 1, ..Default::default() };
        assert_eq!(survivability(&l, &p, 3_000_000)["verdict"], "short");
        assert_eq!(survivability(&l, &p, 25_000_000)["verdict"], "comfortable");
        p.children = 2;
        p.household = 3;
        let fam = survivability(&l, &p, 9_000_000);
        assert!(
            fam["average"].as_i64().unwrap() > survivability(&l, &Profile { household: 1, children: 0, ..p.clone() }, 9_000_000)["average"].as_i64().unwrap()
        );
    }

    #[test]
    fn projections_grow_prices() {
        assert_eq!(grow(10_000, 3.0, 10.0), 13_439);
        let l = Ledger::with_defaults(1, 0);
        let p = projections(&l, "2026-11-30");
        assert_eq!(p["prices"].as_array().unwrap().len(), PRICES.len());
    }
}
