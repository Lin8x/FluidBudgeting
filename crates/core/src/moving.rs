//! "What changes if I move?" for U.S. states and large metro areas: take-home pay after
//! state income tax, housing, everyday prices and sales tax, applied to your own spending
//! (or typical costs when there isn't enough history yet).
//!
//! Price levels are approximate Regional Price Parities (BEA, 2023, U.S. = 100). Metro rents
//! are approximate two-bedroom fair market rents (HUD, FY2026). Sales tax is the average
//! combined state and local rate (Tax Foundation, 2025). Property tax is the average
//! effective rate on owner-occupied homes. All of them are estimates for comparing places,
//! not quotes.

use serde_json::{json, Value};

use crate::brief::{bad, cents, good};
use crate::date;
use crate::econ::{self, Profile};
use crate::ledger::Ledger;

/// (code, all-items price level, sales tax %, property tax %).
const STATE_DATA: &[(&str, f64, f64, f64)] = &[
    ("AL", 87.9, 9.29, 0.38),
    ("AK", 102.1, 1.82, 1.00),
    ("AZ", 99.0, 8.38, 0.50),
    ("AR", 86.9, 9.46, 0.55),
    ("CA", 112.6, 8.85, 0.70),
    ("CO", 104.1, 7.81, 0.50),
    ("CT", 104.0, 6.35, 1.50),
    ("DE", 98.4, 0.0, 0.50),
    ("DC", 110.8, 6.0, 0.60),
    ("FL", 101.6, 7.0, 0.80),
    ("GA", 94.9, 7.38, 0.80),
    ("HI", 110.1, 4.5, 0.30),
    ("ID", 93.4, 6.03, 0.50),
    ("IL", 99.6, 8.86, 1.90),
    ("IN", 90.8, 7.0, 0.75),
    ("IA", 88.6, 6.94, 1.30),
    ("KS", 89.7, 8.65, 1.25),
    ("KY", 88.4, 6.0, 0.75),
    ("LA", 89.6, 10.11, 0.55),
    ("ME", 96.5, 5.5, 1.00),
    ("MD", 103.6, 6.0, 1.00),
    ("MA", 108.6, 6.25, 1.00),
    ("MI", 93.4, 6.0, 1.20),
    ("MN", 97.6, 8.04, 1.00),
    ("MS", 86.9, 7.06, 0.70),
    ("MO", 90.0, 8.39, 0.90),
    ("MT", 94.7, 0.0, 0.70),
    ("NE", 90.2, 6.97, 1.50),
    ("NV", 97.8, 8.24, 0.50),
    ("NH", 104.0, 0.0, 1.60),
    ("NJ", 108.0, 6.6, 2.10),
    ("NM", 91.4, 7.63, 0.70),
    ("NY", 108.4, 8.53, 1.40),
    ("NC", 93.2, 7.0, 0.70),
    ("ND", 89.3, 7.04, 0.90),
    ("OH", 90.2, 7.24, 1.40),
    ("OK", 87.8, 8.99, 0.80),
    ("OR", 102.1, 0.0, 0.80),
    ("PA", 96.6, 6.34, 1.30),
    ("RI", 99.6, 7.0, 1.20),
    ("SC", 91.7, 7.49, 0.50),
    ("SD", 88.4, 6.11, 1.10),
    ("TN", 91.2, 9.56, 0.55),
    ("TX", 96.9, 8.2, 1.60),
    ("UT", 97.8, 7.25, 0.50),
    ("VT", 98.5, 6.36, 1.60),
    ("VA", 101.0, 5.77, 0.80),
    ("WA", 108.3, 9.43, 0.80),
    ("WV", 86.6, 6.57, 0.50),
    ("WI", 92.1, 5.7, 1.40),
    ("WY", 93.5, 5.44, 0.55),
];

/// (id, name, state, all-items price level, two-bedroom rent in dollars).
pub const METRO_DATA: &[(&str, &str, &str, f64, i64)] = &[
    ("nyc", "New York City", "NY", 117.0, 3_100),
    ("la", "Los Angeles", "CA", 116.0, 2_800),
    ("chicago", "Chicago", "IL", 103.0, 1_900),
    ("dallas", "Dallas–Fort Worth", "TX", 101.0, 1_750),
    ("houston", "Houston", "TX", 98.0, 1_500),
    ("dc", "Washington, D.C. area", "DC", 113.0, 2_300),
    ("philadelphia", "Philadelphia", "PA", 103.0, 1_800),
    ("miami", "Miami / Fort Lauderdale / West Palm Beach", "FL", 110.0, 2_700),
    ("atlanta", "Atlanta", "GA", 99.0, 1_800),
    ("boston", "Boston", "MA", 114.0, 3_000),
    ("phoenix", "Phoenix", "AZ", 101.0, 1_750),
    ("sf", "San Francisco / Oakland", "CA", 125.0, 3_400),
    ("riverside", "Riverside / San Bernardino", "CA", 105.0, 2_300),
    ("detroit", "Detroit", "MI", 95.0, 1_350),
    ("seattle", "Seattle", "WA", 116.0, 2_600),
    ("minneapolis", "Minneapolis–St. Paul", "MN", 102.0, 1_650),
    ("sandiego", "San Diego", "CA", 118.0, 3_000),
    ("tampa", "Tampa / St. Petersburg / Clearwater", "FL", 100.0, 2_000),
    ("denver", "Denver", "CO", 108.0, 2_100),
    ("baltimore", "Baltimore", "MD", 104.0, 1_800),
    ("stlouis", "St. Louis", "MO", 92.0, 1_250),
    ("orlando", "Orlando", "FL", 101.0, 1_950),
    ("charlotte", "Charlotte", "NC", 96.0, 1_700),
    ("sanantonio", "San Antonio", "TX", 93.0, 1_400),
    ("portland", "Portland, Oregon", "OR", 106.0, 1_950),
    ("sacramento", "Sacramento", "CA", 108.0, 2_100),
    ("pittsburgh", "Pittsburgh", "PA", 93.0, 1_300),
    ("austin", "Austin", "TX", 102.0, 1_850),
    ("lasvegas", "Las Vegas", "NV", 98.0, 1_650),
    ("cincinnati", "Cincinnati", "OH", 92.0, 1_300),
    ("kansascity", "Kansas City", "MO", 93.0, 1_350),
    ("columbus", "Columbus, Ohio", "OH", 94.0, 1_400),
    ("indianapolis", "Indianapolis", "IN", 93.0, 1_350),
    ("cleveland", "Cleveland", "OH", 91.0, 1_200),
    ("sanjose", "San Jose", "CA", 128.0, 3_500),
    ("nashville", "Nashville", "TN", 99.0, 1_750),
    ("virginiabeach", "Virginia Beach / Norfolk", "VA", 98.0, 1_650),
    ("providence", "Providence", "RI", 101.0, 1_800),
    ("jacksonville", "Jacksonville", "FL", 97.0, 1_600),
    ("milwaukee", "Milwaukee", "WI", 94.0, 1_300),
    ("raleigh", "Raleigh", "NC", 98.0, 1_700),
    ("okc", "Oklahoma City", "OK", 89.0, 1_200),
    ("memphis", "Memphis", "TN", 89.0, 1_250),
    ("richmond", "Richmond", "VA", 97.0, 1_550),
    ("louisville", "Louisville", "KY", 90.0, 1_250),
    ("neworleans", "New Orleans", "LA", 94.0, 1_450),
    ("saltlake", "Salt Lake City", "UT", 101.0, 1_700),
    ("hartford", "Hartford", "CT", 102.0, 1_650),
    ("birmingham", "Birmingham", "AL", 89.0, 1_250),
    ("honolulu", "Honolulu", "HI", 115.0, 3_000),
    ("boise", "Boise", "ID", 97.0, 1_600),
    ("albuquerque", "Albuquerque", "NM", 93.0, 1_300),
    ("omaha", "Omaha", "NE", 92.0, 1_300),
    ("tucson", "Tucson", "AZ", 94.0, 1_400),
    ("buffalo", "Buffalo", "NY", 91.0, 1_250),
    ("charleston", "Charleston, South Carolina", "SC", 97.0, 1_750),
    ("anchorage", "Anchorage", "AK", 104.0, 1_700),
];

/// National two-bedroom rent the housing index is measured against.
const US_RENT: f64 = 1_550.0;

#[derive(Clone, Debug)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub state: String,
    pub price: f64,
    pub housing: f64,
    pub rent: i64,
    pub sales_tax: f64,
    pub property_tax: f64,
    pub income_tax: f64,
}

fn state_row(code: &str) -> Option<&'static (&'static str, f64, f64, f64)> {
    STATE_DATA.iter().find(|s| s.0 == code)
}

/// A place by id: `st:TX` for a state or `m:austin` for a metro area.
pub fn place(id: &str) -> Option<Place> {
    if let Some(code) = id.strip_prefix("st:") {
        let code = code.to_uppercase();
        let (_, price, sales, prop) = *state_row(&code)?;
        // Rents spread about three times as much as overall prices between states.
        let housing = (100.0 + (price - 100.0) * 3.0).max(55.0);
        return Some(Place {
            id: format!("st:{code}"),
            name: econ::state_name(&code),
            state: code.clone(),
            price,
            housing,
            rent: (US_RENT * housing / 100.0 / 10.0).round() as i64 * 10,
            sales_tax: sales,
            property_tax: prop,
            income_tax: econ::state_rate(&code),
        });
    }
    let key = id.strip_prefix("m:")?;
    let (mid, name, st, price, rent) = *METRO_DATA.iter().find(|m| m.0 == key)?;
    let (_, _, sales, prop) = *state_row(st)?;
    Some(Place {
        id: format!("m:{mid}"),
        name: name.to_string(),
        state: st.to_string(),
        price,
        housing: rent as f64 / US_RENT * 100.0,
        rent,
        sales_tax: sales,
        property_tax: prop,
        // New York City adds its own income tax of roughly 3.5% on middle incomes.
        income_tax: econ::state_rate(st) + if mid == "nyc" { 3.5 } else { 0.0 },
    })
}

/// Every place, metros first, for pickers.
pub fn places() -> Value {
    let metros: Vec<Value> = METRO_DATA.iter().map(|m| json!({"id": format!("m:{}", m.0), "name": m.1, "state": m.2})).collect();
    let states: Vec<Value> = econ::STATES.iter().map(|s| json!({"id": format!("st:{}", s.0), "name": s.1, "state": s.0})).collect();
    json!({"metros": metros, "states": states})
}

/// Where the profile says you live, as a place id.
pub fn home_of(p: &Profile) -> Option<String> {
    if !p.metro.is_empty() && METRO_DATA.iter().any(|m| m.0 == p.metro) {
        return Some(format!("m:{}", p.metro));
    }
    (!p.state.is_empty() && state_row(&p.state).is_some()).then(|| format!("st:{}", p.state))
}

/// Find a place named in free text ("Austin", "texas", "TX").
pub fn find(text: &str) -> Option<String> {
    let q = format!(" {} ", text.to_lowercase().replace([',', '.', '?', '!'], " "));
    let words = |name: &str| -> Vec<String> { name.to_lowercase().split(['/', '–', ',']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() };
    // Longest names first so "New York City" wins over "New York" the state.
    let mut cands: Vec<(String, String)> = Vec::new();
    for m in METRO_DATA {
        for w in words(m.1) {
            cands.push((w, format!("m:{}", m.0)));
        }
    }
    for s in econ::STATES {
        cands.push((s.1.to_lowercase(), format!("st:{}", s.0)));
    }
    cands.push(("nyc".into(), "m:nyc".into()));
    cands.push(("sf".into(), "m:sf".into()));
    cands.push(("bay area".into(), "m:sf".into()));
    cands.push(("dc".into(), "m:dc".into()));
    cands.sort_by_key(|(w, _)| std::cmp::Reverse(w.len()));
    if let Some((_, id)) = cands.iter().find(|(w, _)| q.contains(&format!(" {w} "))) {
        return Some(id.clone());
    }
    // Two-letter state codes, written in capitals.
    text.split(|c: char| !c.is_ascii_alphabetic())
        .find(|w| w.len() == 2 && w.chars().all(|c| c.is_ascii_uppercase()) && state_row(w).is_some())
        .map(|w| format!("st:{w}"))
}

/// Spending groups and how each one follows a place's prices.
const GROUPS: &[(&str, &str)] = &[
    ("housing", "Housing"),
    ("food", "Food"),
    ("transport", "Transportation"),
    ("utilities", "Utilities"),
    ("health", "Health care"),
    ("other", "Everything else"),
];

fn group_of(cat: &str) -> &'static str {
    match econ::kind_of_category(cat) {
        "housing" => "housing",
        "food" => "food",
        "transport" => "transport",
        "energy" => "utilities",
        "medical" => "health",
        _ if cat == "insurance" => "health",
        _ => "other",
    }
}

/// Share of a group that pays sales tax (groceries are exempt in most states).
fn taxable_share(group: &str) -> f64 {
    match group {
        "food" => 0.45,
        "other" => 0.6,
        "transport" => 0.3,
        _ => 0.0,
    }
}

/// Everyday (non-housing) prices spread a little over half as much as the all-items level.
fn everyday(p: &Place) -> f64 {
    100.0 + (p.price - 100.0) * 0.6
}

fn ratio_for(group: &str, from: &Place, to: &Place) -> f64 {
    match group {
        "housing" => to.housing / from.housing,
        // Utilities and health care follow prices less closely than goods do.
        "utilities" | "health" => 1.0 + (everyday(to) / everyday(from) - 1.0) * 0.7,
        _ => everyday(to) / everyday(from),
    }
}

/// Your average monthly spending by group over the last three full months, if there's enough.
fn monthly_spending(l: &Ledger, today: &str) -> Option<Vec<(String, i64)>> {
    let to = date::format(date::parse(&format!("{}-01", date::month_of(today)))? - 1);
    let from = format!("{}-01", date::month_of(&date::add_months(today, -3)));
    let s = crate::reports::spending(l, &from, &to, 0);
    if s.spent <= 0 {
        return None;
    }
    let mut by: Vec<(String, i64)> = GROUPS.iter().map(|g| (g.0.to_string(), 0)).collect();
    for b in &s.by_category {
        let g = group_of(&b.category);
        if let Some(x) = by.iter_mut().find(|x| x.0 == g) {
            x.1 += b.amount / 3;
        }
    }
    // Without any housing payments the comparison would miss the biggest change.
    (by[0].1 > 0).then_some(by)
}

/// Typical monthly costs for this household where you live now.
fn typical_spending(p: &Profile, from: &Place) -> Vec<(String, i64)> {
    let (avg, _) = econ::costs_for("us");
    let adults = p.household.saturating_sub(p.children).max(1);
    let c = econ::household_costs(avg, adults, p.children);
    // Housing, food, transport, health, utilities, phone, personal -> our groups, scaled to `from`.
    let ev = everyday(from) / 100.0;
    let hs = from.housing / 100.0;
    let f = |x: i64, k: f64| (x as f64 * k).round() as i64;
    vec![
        ("housing".into(), f(c[0], hs)),
        ("food".into(), f(c[1], ev)),
        ("transport".into(), f(c[2], ev)),
        ("utilities".into(), f(c[4], ev)),
        ("health".into(), f(c[3], ev)),
        ("other".into(), f(c[5] + c[6], ev)),
    ]
}

fn place_json(p: &Place) -> Value {
    json!({
        "id": p.id, "name": p.name, "state": p.state, "state_name": econ::state_name(&p.state),
        "price": (p.price * 10.0).round() / 10.0, "housing": p.housing.round(), "rent": p.rent * 100,
        "sales_tax": p.sales_tax, "property_tax": p.property_tax, "income_tax": p.income_tax,
    })
}

/// Whole dollars: "$91,000".
fn whole(minor: i64) -> String {
    cents(minor / 100 * 100).trim_end_matches(".00").to_string()
}

fn pct(x: f64) -> String {
    let a = x.abs();
    if a < 10.0 {
        format!("{a:.1}%")
    } else {
        format!("{a:.0}%")
    }
}

/// Compare living where you are with living in `to_id`.
///
/// `pay` is "same" (keep your pay, e.g. remote work) or "local" (pay follows local wages).
pub fn compare(l: &Ledger, today: &str, from_id: Option<&str>, to_id: &str, salary: Option<i64>, pay: &str) -> Value {
    let p = econ::profile(l);
    let from_id = from_id.map(str::to_string).or_else(|| home_of(&p)).unwrap_or_else(|| "st:FL".into());
    let (Some(from), Some(to)) = (place(&from_id), place(to_id)) else {
        return json!({"error": "Pick a city or state to compare."});
    };
    let (gross, income_source) = match salary.filter(|s| *s > 0) {
        Some(s) => (s, "entered"),
        None => econ::yearly_income(l, &p, today),
    };
    let wage = |pl: &Place| econ::state_wage_factor(&pl.state) * (1.0 + (pl.price - state_row(&pl.state).map_or(100.0, |s| s.1)) / 100.0 * 0.8);
    let gross_there = if pay == "local" { (gross as f64 * wage(&to) / wage(&from)).round() as i64 / 100_000 * 100_000 } else { gross };
    // Monthly take-home, less any city income tax on top of the state's.
    let take_home = |g: i64, pl: &Place| {
        let local = pl.income_tax - econ::state_rate(&pl.state);
        econ::take_home(g, &p.filing, &pl.state, p.children).monthly - (g as f64 * local / 100.0 / 12.0).round() as i64
    };
    let (th_now, th_there) = (take_home(gross, &from), take_home(gross_there, &to));

    let (spend, basis) = match monthly_spending(l, today) {
        Some(s) => (s, "yours"),
        None => (typical_spending(&p, &from), "typical"),
    };
    let mut rows = Vec::new();
    let (mut now_total, mut there_total) = (0i64, 0i64);
    for (gid, now) in &spend {
        let name = GROUPS.iter().find(|g| g.0 == gid).map_or("", |g| g.1);
        let r = ratio_for(gid, &from, &to);
        let share = taxable_share(gid);
        // Swap the sales tax baked into today's prices for the destination's.
        let tax = (1.0 - share) + share * (1.0 + to.sales_tax / 100.0) / (1.0 + from.sales_tax / 100.0);
        let there = (*now as f64 * r * tax).round() as i64;
        now_total += now;
        there_total += there;
        rows.push(json!({"id": gid, "name": name, "now": now, "there": there, "diff": there - now}));
    }
    let left_now = th_now - now_total;
    let left_there = th_there - there_total;
    let change = left_there - left_now;
    // Gross pay there that keeps the same money left over each month.
    let need_net_monthly = there_total + left_now.max(0);
    let needed = econ::gross_for_net(need_net_monthly * 12, &p.filing, &to.state, p.children);

    let costs_pct = if now_total > 0 { (there_total - now_total) as f64 / now_total as f64 * 100.0 } else { 0.0 };
    let costs_phrase = if costs_pct.abs() < 1.0 {
        "about the same".to_string()
    } else if costs_pct > 0.0 {
        bad(&format!("**{}** higher", pct(costs_pct)))
    } else {
        good(&format!("**{}** lower", pct(costs_pct)))
    };
    let leftover = if change.abs() < 2_500 {
        "about the same money left over each month".to_string()
    } else if change > 0 {
        good(&format!("**{}** more left over each month", cents(change)))
    } else {
        bad(&format!("**{}** less left over each month", cents(-change)))
    };
    let whose = if basis == "yours" { "your spending" } else { "typical costs for your household" };
    let headline = format!("Moving from {} to {}, {whose} would be {costs_phrase}, leaving you {leftover}.", from.name, to.name);

    let mut why = Vec::new();
    let housing_diff = rows.first().and_then(|r| r["diff"].as_i64()).unwrap_or(0);
    if housing_diff.abs() >= 2_500 {
        let s = if housing_diff > 0 {
            bad(&format!("costs **{}** more a month", cents(housing_diff)))
        } else {
            good(&format!("costs **{}** less a month", cents(-housing_diff)))
        };
        why.push(format!(
            "Housing {s}. A two-bedroom rents for about **{}** in {} versus **{}** in {}.",
            whole(to.rent * 100),
            to.name,
            whole(from.rent * 100),
            from.name
        ));
    }
    let tax_diff = th_there - th_now;
    if gross > 0 {
        let rate = |x: f64, pl: &Place| if x == 0.0 { format!("none in {}", pl.name) } else { format!("about {x}% in {}", pl.name) };
        if (from.income_tax - to.income_tax).abs() > 0.01 || gross_there != gross {
            let s = if tax_diff.abs() < 1_000 {
                "about the same".to_string()
            } else if tax_diff > 0 {
                good(&format!("**{}** more a month", cents(tax_diff)))
            } else {
                bad(&format!("**{}** less a month", cents(-tax_diff)))
            };
            let pay_note = if gross_there != gross { format!(" on pay of about **{}** a year there", whole(gross_there)) } else { String::new() };
            why.push(format!(
                "Take-home pay is {s}{pay_note}, after state and local income tax of {} versus {}.",
                rate(to.income_tax, &to),
                rate(from.income_tax, &from)
            ));
        }
    }
    if (to.sales_tax - from.sales_tax).abs() >= 0.5 {
        why.push(format!("Sales tax averages **{}%** there versus **{}%** now.", to.sales_tax, from.sales_tax));
    }
    if p.homeowner || p.first_home_buyer {
        let home = 40_000_000i64; // a $400,000 home, as an example
        let a = |r: f64| (home as f64 * r / 100.0).round() as i64;
        why.push(format!(
            "Property tax runs about **{}%** of a home's value a year there versus **{}%** now, or **{}** versus **{}** on a $400,000 home.",
            to.property_tax,
            from.property_tax,
            whole(a(to.property_tax)),
            whole(a(from.property_tax))
        ));
    }
    if gross > 0 && needed > gross_there {
        why.push(format!("To keep the same money left over, you'd want about **{}** a year there.", whole(needed)));
    }

    json!({
        "from": place_json(&from),
        "to": place_json(&to),
        "basis": basis,
        "pay": pay,
        "income": {"gross": gross, "gross_there": gross_there, "source": income_source},
        "take_home": {"now": th_now, "there": th_there},
        "rows": rows,
        "costs": {"now": now_total, "there": there_total, "pct": (costs_pct * 10.0).round() / 10.0 + 0.0},
        "left": {"now": left_now, "there": left_there, "change": change},
        "needed_gross": needed,
        "headline": headline,
        "why": why,
        "sources": "Prices: BEA Regional Price Parities. Rents: HUD Fair Market Rents. Sales tax: Tax Foundation. Taxes use the app's 2026 estimate. All approximate.",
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
    fn places_resolve() {
        assert_eq!(place("st:tx").unwrap().state, "TX");
        assert_eq!(place("m:austin").unwrap().rent, 1_850);
        assert!(place("m:atlantis").is_none());
        assert!(STATE_DATA.len() == econ::STATES.len());
        for s in econ::STATES {
            assert!(state_row(s.0).is_some(), "{}", s.0);
        }
    }

    #[test]
    fn finds_places_in_text() {
        assert_eq!(find("what if I move to Austin?").as_deref(), Some("m:austin"));
        assert_eq!(find("moving to new york city").as_deref(), Some("m:nyc"));
        assert_eq!(find("move to New York").as_deref(), Some("st:NY"));
        assert_eq!(find("relocate to TX").as_deref(), Some("st:TX"));
        assert_eq!(find("how about san francisco").as_deref(), Some("m:sf"));
        assert_eq!(find("nowhere"), None);
    }

    #[test]
    fn expensive_city_costs_more() {
        let (l, today) = sample();
        let r = compare(&l, &today, Some("st:FL"), "m:sf", Some(9_000_000), "same");
        assert!(r["costs"]["there"].as_i64().unwrap() > r["costs"]["now"].as_i64().unwrap());
        assert!(r["left"]["change"].as_i64().unwrap() < 0);
        assert!(r["headline"].as_str().unwrap().contains("[[-"));
        // California taxes income; Florida doesn't.
        assert!(r["take_home"]["there"].as_i64().unwrap() < r["take_home"]["now"].as_i64().unwrap());
        let cheap = compare(&l, &today, Some("m:sf"), "st:MS", Some(9_000_000), "same");
        assert!(cheap["left"]["change"].as_i64().unwrap() > 0);
        assert!(cheap["headline"].as_str().unwrap().contains("[[+"));
        let local = compare(&l, &today, Some("st:FL"), "m:sf", Some(9_000_000), "local");
        assert!(local["income"]["gross_there"].as_i64().unwrap() > 9_000_000);
    }

    #[test]
    fn same_place_changes_nothing() {
        let (l, today) = sample();
        let r = compare(&l, &today, Some("m:tampa"), "m:tampa", Some(7_000_000), "same");
        assert_eq!(r["left"]["change"].as_i64(), Some(0));
        assert!(r["why"].as_array().unwrap().is_empty());
    }
}
