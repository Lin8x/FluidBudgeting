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
    ("dc", "Washington, D.C.", "DC", 113.0, 2_300),
    ("philadelphia", "Philadelphia", "PA", 103.0, 1_800),
    ("miami", "Miami", "FL", 110.0, 2_700),
    ("atlanta", "Atlanta", "GA", 99.0, 1_800),
    ("boston", "Boston", "MA", 114.0, 3_000),
    ("phoenix", "Phoenix", "AZ", 101.0, 1_750),
    ("sf", "San Francisco", "CA", 125.0, 3_400),
    ("riverside", "Riverside", "CA", 105.0, 2_300),
    ("detroit", "Detroit", "MI", 95.0, 1_350),
    ("seattle", "Seattle", "WA", 116.0, 2_600),
    ("minneapolis", "Minneapolis–St. Paul", "MN", 102.0, 1_650),
    ("sandiego", "San Diego", "CA", 118.0, 3_000),
    ("tampa", "Tampa", "FL", 100.0, 2_000),
    ("denver", "Denver", "CO", 108.0, 2_100),
    ("baltimore", "Baltimore", "MD", 104.0, 1_800),
    ("stlouis", "St. Louis", "MO", 92.0, 1_250),
    ("orlando", "Orlando", "FL", 101.0, 1_950),
    ("charlotte", "Charlotte", "NC", 96.0, 1_700),
    ("sanantonio", "San Antonio", "TX", 93.0, 1_400),
    ("portland", "Portland", "OR", 106.0, 1_950),
    ("sacramento", "Sacramento", "CA", 108.0, 2_100),
    ("pittsburgh", "Pittsburgh", "PA", 93.0, 1_300),
    ("austin", "Austin", "TX", 102.0, 1_850),
    ("lasvegas", "Las Vegas", "NV", 98.0, 1_650),
    ("cincinnati", "Cincinnati", "OH", 92.0, 1_300),
    ("kansascity", "Kansas City", "MO", 93.0, 1_350),
    ("columbus", "Columbus", "OH", 94.0, 1_400),
    ("indianapolis", "Indianapolis", "IN", 93.0, 1_350),
    ("cleveland", "Cleveland", "OH", 91.0, 1_200),
    ("sanjose", "San Jose", "CA", 128.0, 3_500),
    ("nashville", "Nashville", "TN", 99.0, 1_750),
    ("virginiabeach", "Virginia Beach", "VA", 98.0, 1_650),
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
    ("charleston", "Charleston", "SC", 97.0, 1_750),
    ("anchorage", "Anchorage", "AK", 104.0, 1_700),
    // More cities, so every state has several to pick from.
    ("huntsville", "Huntsville", "AL", 90.0, 1_300),
    ("montgomery", "Montgomery", "AL", 87.0, 1_150),
    ("mobile", "Mobile", "AL", 88.0, 1_200),
    ("fairbanks", "Fairbanks", "AK", 103.0, 1_500),
    ("juneau", "Juneau", "AK", 107.0, 1_700),
    ("flagstaff", "Flagstaff", "AZ", 102.0, 1_900),
    ("scottsdale", "Scottsdale", "AZ", 108.0, 2_200),
    ("littlerock", "Little Rock", "AR", 89.0, 1_150),
    ("fayetteville_ar", "Fayetteville", "AR", 90.0, 1_250),
    ("fortsmith", "Fort Smith", "AR", 84.0, 950),
    ("fresno", "Fresno", "CA", 99.0, 1_600),
    ("bakersfield", "Bakersfield", "CA", 97.0, 1_450),
    ("santabarbara", "Santa Barbara", "CA", 120.0, 3_100),
    ("coloradosprings", "Colorado Springs", "CO", 101.0, 1_800),
    ("boulder", "Boulder", "CO", 113.0, 2_400),
    ("fortcollins", "Fort Collins", "CO", 104.0, 1_900),
    ("newhaven", "New Haven", "CT", 103.0, 1_800),
    ("stamford", "Stamford", "CT", 120.0, 3_000),
    ("bridgeport", "Bridgeport", "CT", 108.0, 2_200),
    ("wilmington_de", "Wilmington", "DE", 101.0, 1_650),
    ("dover", "Dover", "DE", 95.0, 1_350),
    ("tallahassee", "Tallahassee", "FL", 94.0, 1_350),
    ("gainesville", "Gainesville", "FL", 95.0, 1_450),
    ("fortmyers", "Fort Myers", "FL", 99.0, 1_900),
    ("pensacola", "Pensacola", "FL", 94.0, 1_450),
    ("sarasota", "Sarasota", "FL", 101.0, 2_000),
    ("savannah", "Savannah", "GA", 95.0, 1_550),
    ("augusta", "Augusta", "GA", 89.0, 1_200),
    ("athens", "Athens", "GA", 92.0, 1_350),
    ("hilo", "Hilo", "HI", 105.0, 1_900),
    ("kahului", "Kahului (Maui)", "HI", 112.0, 2_600),
    ("idahofalls", "Idaho Falls", "ID", 90.0, 1_200),
    ("coeurdalene", "Coeur d'Alene", "ID", 97.0, 1_600),
    ("springfield_il", "Springfield", "IL", 88.0, 1_100),
    ("peoria", "Peoria", "IL", 88.0, 1_050),
    ("rockford", "Rockford", "IL", 89.0, 1_100),
    ("champaign", "Champaign–Urbana", "IL", 92.0, 1_250),
    ("fortwayne", "Fort Wayne", "IN", 88.0, 1_150),
    ("evansville", "Evansville", "IN", 87.0, 1_050),
    ("southbend", "South Bend", "IN", 89.0, 1_150),
    ("bloomington_in", "Bloomington", "IN", 92.0, 1_300),
    ("desmoines", "Des Moines", "IA", 92.0, 1_250),
    ("cedarrapids", "Cedar Rapids", "IA", 89.0, 1_100),
    ("iowacity", "Iowa City", "IA", 93.0, 1_300),
    ("wichita", "Wichita", "KS", 88.0, 1_100),
    ("topeka", "Topeka", "KS", 87.0, 1_050),
    ("overlandpark", "Overland Park", "KS", 95.0, 1_450),
    ("lexington", "Lexington", "KY", 92.0, 1_300),
    ("bowlinggreen", "Bowling Green", "KY", 88.0, 1_100),
    ("batonrouge", "Baton Rouge", "LA", 91.0, 1_250),
    ("shreveport", "Shreveport", "LA", 87.0, 1_100),
    ("lafayette_la", "Lafayette", "LA", 88.0, 1_150),
    ("portland_me", "Portland", "ME", 103.0, 2_000),
    ("bangor", "Bangor", "ME", 94.0, 1_350),
    ("annapolis", "Annapolis", "MD", 110.0, 2_300),
    ("frederick", "Frederick", "MD", 104.0, 1_950),
    ("worcester", "Worcester", "MA", 103.0, 1_900),
    ("springfield_ma", "Springfield", "MA", 97.0, 1_500),
    ("grandrapids", "Grand Rapids", "MI", 94.0, 1_450),
    ("annarbor", "Ann Arbor", "MI", 101.0, 1_850),
    ("lansing", "Lansing", "MI", 91.0, 1_250),
    ("rochester_mn", "Rochester", "MN", 94.0, 1_350),
    ("duluth", "Duluth", "MN", 92.0, 1_250),
    ("jackson_ms", "Jackson", "MS", 87.0, 1_150),
    ("gulfport", "Gulfport–Biloxi", "MS", 88.0, 1_200),
    ("hattiesburg", "Hattiesburg", "MS", 85.0, 1_050),
    ("springfield_mo", "Springfield", "MO", 87.0, 1_050),
    ("columbia_mo", "Columbia", "MO", 90.0, 1_200),
    ("billings", "Billings", "MT", 94.0, 1_250),
    ("missoula", "Missoula", "MT", 99.0, 1_500),
    ("bozeman", "Bozeman", "MT", 105.0, 1_900),
    ("lincoln", "Lincoln", "NE", 91.0, 1_150),
    ("reno", "Reno", "NV", 101.0, 1_750),
    ("carsoncity", "Carson City", "NV", 97.0, 1_500),
    ("manchester", "Manchester", "NH", 104.0, 1_900),
    ("nashua", "Nashua", "NH", 106.0, 2_000),
    ("portsmouth", "Portsmouth", "NH", 110.0, 2_300),
    ("newark", "Newark", "NJ", 110.0, 2_200),
    ("jerseycity", "Jersey City", "NJ", 115.0, 2_800),
    ("trenton", "Trenton", "NJ", 104.0, 1_800),
    ("atlanticcity", "Atlantic City", "NJ", 99.0, 1_500),
    ("santafe", "Santa Fe", "NM", 99.0, 1_550),
    ("lascruces", "Las Cruces", "NM", 88.0, 1_050),
    ("albany", "Albany", "NY", 99.0, 1_600),
    ("rochester_ny", "Rochester", "NY", 93.0, 1_350),
    ("syracuse", "Syracuse", "NY", 92.0, 1_300),
    ("durham", "Durham–Chapel Hill", "NC", 99.0, 1_650),
    ("greensboro", "Greensboro", "NC", 91.0, 1_250),
    ("asheville", "Asheville", "NC", 98.0, 1_700),
    ("wilmington_nc", "Wilmington", "NC", 97.0, 1_650),
    ("fargo", "Fargo", "ND", 92.0, 1_150),
    ("bismarck", "Bismarck", "ND", 92.0, 1_150),
    ("toledo", "Toledo", "OH", 88.0, 1_050),
    ("akron", "Akron", "OH", 90.0, 1_150),
    ("dayton", "Dayton", "OH", 89.0, 1_100),
    ("tulsa", "Tulsa", "OK", 89.0, 1_150),
    ("norman", "Norman", "OK", 89.0, 1_150),
    ("eugene", "Eugene", "OR", 100.0, 1_650),
    ("salem", "Salem", "OR", 98.0, 1_500),
    ("bend", "Bend", "OR", 106.0, 1_950),
    ("allentown", "Allentown", "PA", 98.0, 1_650),
    ("harrisburg", "Harrisburg", "PA", 95.0, 1_400),
    ("erie", "Erie", "PA", 89.0, 1_050),
    ("statecollege", "State College", "PA", 96.0, 1_500),
    ("newport", "Newport", "RI", 108.0, 2_200),
    ("warwick", "Warwick", "RI", 100.0, 1_750),
    ("columbia_sc", "Columbia", "SC", 91.0, 1_300),
    ("greenville_sc", "Greenville", "SC", 92.0, 1_350),
    ("myrtlebeach", "Myrtle Beach", "SC", 92.0, 1_400),
    ("siouxfalls", "Sioux Falls", "SD", 90.0, 1_150),
    ("rapidcity", "Rapid City", "SD", 91.0, 1_200),
    ("knoxville", "Knoxville", "TN", 92.0, 1_450),
    ("chattanooga", "Chattanooga", "TN", 92.0, 1_450),
    ("elpaso", "El Paso", "TX", 89.0, 1_150),
    ("corpuschristi", "Corpus Christi", "TX", 91.0, 1_250),
    ("lubbock", "Lubbock", "TX", 89.0, 1_150),
    ("mcallen", "McAllen", "TX", 85.0, 1_000),
    ("amarillo", "Amarillo", "TX", 88.0, 1_100),
    ("provo", "Provo–Orem", "UT", 98.0, 1_600),
    ("ogden", "Ogden", "UT", 96.0, 1_500),
    ("stgeorge", "St. George", "UT", 98.0, 1_650),
    ("burlington", "Burlington", "VT", 104.0, 2_000),
    ("montpelier", "Montpelier", "VT", 98.0, 1_550),
    ("arlington", "Arlington", "VA", 118.0, 2_700),
    ("charlottesville", "Charlottesville", "VA", 101.0, 1_700),
    ("roanoke", "Roanoke", "VA", 90.0, 1_200),
    ("spokane", "Spokane", "WA", 97.0, 1_450),
    ("tacoma", "Tacoma", "WA", 106.0, 2_000),
    ("bellingham", "Bellingham", "WA", 104.0, 1_800),
    ("vancouver_wa", "Vancouver", "WA", 104.0, 1_900),
    ("charleston_wv", "Charleston", "WV", 87.0, 1_050),
    ("morgantown", "Morgantown", "WV", 90.0, 1_200),
    ("huntington", "Huntington", "WV", 86.0, 1_000),
    ("madison", "Madison", "WI", 99.0, 1_600),
    ("greenbay", "Green Bay", "WI", 90.0, 1_150),
    ("cheyenne", "Cheyenne", "WY", 94.0, 1_350),
    ("casper", "Casper", "WY", 92.0, 1_150),
    ("jackson_wy", "Jackson", "WY", 125.0, 3_000),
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
        name: if st == "DC" { name.to_string() } else { format!("{name}, {st}") },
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

/// Every city, grouped by state, for a state-then-city picker.
pub fn places() -> Value {
    // `main` marks each state's largest listed city, a sensible default to pick.
    let mut cities: Vec<Value> = METRO_DATA
        .iter()
        .map(|m| json!({"id": format!("m:{}", m.0), "name": m.1, "state": m.2, "main": main_city(m.2).as_deref() == Some(&format!("m:{}", m.0))}))
        .collect();
    cities.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let states: Vec<Value> = econ::STATES.iter().map(|s| json!({"code": s.0, "name": s.1})).collect();
    json!({"cities": cities, "states": states})
}

/// The largest listed city in a state (the first one listed for it).
fn main_city(state: &str) -> Option<String> {
    METRO_DATA.iter().find(|m| m.2 == state).map(|m| format!("m:{}", m.0))
}

/// Where the profile says you live, as a place id.
pub fn home_of(p: &Profile) -> Option<String> {
    if !p.metro.is_empty() && METRO_DATA.iter().any(|m| m.0 == p.metro) {
        return Some(format!("m:{}", p.metro));
    }
    main_city(&p.state)
}

/// Find a place named in free text ("Austin", "texas", "TX").
pub fn find(text: &str) -> Option<String> {
    let q = format!(" {} ", text.to_lowercase().replace([',', '.', '?', '!'], " ").split_whitespace().collect::<Vec<_>>().join(" "));
    let norm = |x: &str| x.to_lowercase().replace([',', '.', '?', '!'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let words = |name: &str| -> Vec<String> { name.split(['/', '–', '(']).map(|x| norm(x.trim_end_matches(')'))).filter(|x| !x.is_empty()).collect() };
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
    // Neighbouring cities that share a listed city's prices.
    for (alias, id) in [
        ("fort lauderdale", "miami"),
        ("west palm beach", "miami"),
        ("oakland", "sf"),
        ("san bernardino", "riverside"),
        ("st petersburg", "tampa"),
        ("saint petersburg", "tampa"),
        ("clearwater", "tampa"),
        ("norfolk", "virginiabeach"),
        ("cape coral", "fortmyers"),
        ("alexandria", "arlington"),
    ] {
        cands.push((alias.into(), format!("m:{id}")));
    }
    cands.push(("nyc".into(), "m:nyc".into()));
    cands.push(("sf".into(), "m:sf".into()));
    cands.push(("bay area".into(), "m:sf".into()));
    cands.push(("dc".into(), "m:dc".into()));
    cands.push(("washington dc".into(), "m:dc".into()));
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
        "id": p.id, "name": p.name, "city": p.id.strip_prefix("m:").and_then(|k| METRO_DATA.iter().find(|m| m.0 == k)).map(|m| m.1), "state": p.state, "state_name": econ::state_name(&p.state),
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
    let from_id = from_id.map(str::to_string).or_else(|| home_of(&p)).unwrap_or_else(|| "m:tampa".into());
    // A state on its own means its largest city.
    let city = |id: &str| id.strip_prefix("st:").and_then(|st| main_city(&st.to_uppercase())).unwrap_or_else(|| id.to_string());
    let (from_id, to_id) = (city(&from_id), city(to_id));
    let (Some(from), Some(to)) = (place(&from_id), place(&to_id)) else {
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
        // Every state has at least two cities to pick from, each with its own data.
        for s in econ::STATES {
            assert!(METRO_DATA.iter().filter(|m| m.2 == s.0).count() >= if s.0 == "DC" { 1 } else { 2 }, "{}", s.0);
        }
        let ids: std::collections::HashSet<&str> = METRO_DATA.iter().map(|m| m.0).collect();
        assert_eq!(ids.len(), METRO_DATA.len());
        assert_eq!(compare(&Ledger::with_defaults(1, 0), "2026-12-01", Some("st:TX"), "st:CO", Some(5_000_000), "same")["from"]["id"], "m:dallas");
        for s in econ::STATES {
            assert!(state_row(s.0).is_some(), "{}", s.0);
        }
    }

    #[test]
    fn finds_places_in_text() {
        assert_eq!(find("what if I move to Austin?").as_deref(), Some("m:austin"));
        assert_eq!(find("moving to new york city").as_deref(), Some("m:nyc"));
        assert_eq!(find("move to New York").as_deref(), Some("st:NY"));
        assert_eq!(find("what about Washington, D.C.?").as_deref(), Some("m:dc"));
        assert_eq!(find("moving to Boise").as_deref(), Some("m:boise"));
        assert_eq!(find("living in Fort Myers").as_deref(), Some("m:fortmyers"));
        assert_eq!(find("relocate to TX").as_deref(), Some("st:TX"));
        assert_eq!(find("how about san francisco").as_deref(), Some("m:sf"));
        assert_eq!(find("moving to St. Petersburg, FL").as_deref(), Some("m:tampa"));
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
