//! FluidBudgeting core. Shared by every platform: compiled natively for the desktop,
//! Android and server builds, to WebAssembly for the web app, and through UniFFI for
//! the SwiftUI iOS app.
#![allow(
    clippy::needless_range_loop,
    clippy::should_implement_trait,
    clippy::unnecessary_sort_by,
    clippy::inconsistent_digit_grouping,
    clippy::field_reassign_with_default
)]

pub mod acct_types;
pub mod advice;
pub mod app;
pub mod ask;
pub mod backup;
pub mod benefits;
pub mod brief;
pub mod categorize;
pub mod crypto;
pub mod date;
pub mod decoy;
pub mod econ;
pub mod goals;
pub mod hlc;
pub mod import;
pub mod invest;
pub mod ledger;
pub mod mix;
pub mod model;
pub mod moving;
pub mod prices;
pub mod relink;
pub mod reports;
pub mod schedule;
pub mod simplefin;
pub mod snaptrade;
pub mod store;
pub mod sync;
pub mod tips;
pub mod transfers;
pub mod vault;

pub use app::App;

/// "$1,234" for plain-language messages.
pub fn advice_money(minor: i64) -> String {
    advice::money(minor)
}

/// Optional features, each on unless turned off in Settings (`features` setting).
pub const FEATURES: &[(&str, &str)] = &[
    ("suggestions", "Suggestions on the home page"),
    ("tips", "Ways to save on your biggest costs"),
    ("standards", "Money standards (emergency fund, 50/30/20 and more)"),
    ("auto_budgets", "Create budgets automatically from the standards"),
    ("goals", "Goals"),
    ("comparisons", "Compare months and years"),
    ("inflation", "Inflation and price projections"),
    ("salary_check", "Salary check and job benchmarks"),
    ("benefits", "Government benefits finder"),
    ("debt_planner", "Credit card and debt planner"),
    ("random_detection", "Spot random charges"),
    ("smart_categories", "Smart categories for unknown vendors"),
    ("upcoming_bills", "Upcoming bills"),
    ("health_score", "Financial health score"),
    ("net_worth", "Net worth and forecast"),
    ("investments", "Investments"),
    ("moving", "Moving calculator"),
    ("portfolio", "Portfolio plan from your profile"),
    ("invest_ideas", "Investment ideas for your accounts"),
    ("market_news", "News about what you own"),
    ("transfers", "Automatic transfer guides for your budget split"),
];

/// Features that stay off until turned on, because they reach the network with your ticker symbols.
pub const OFF_BY_DEFAULT: &[&str] = &["market_news"];

pub fn feature(l: &ledger::Ledger, name: &str) -> bool {
    l.setting("features").and_then(|f| f.get(name).and_then(|v| v.as_bool())).unwrap_or(!OFF_BY_DEFAULT.contains(&name))
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn rand_hex(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    getrandom::getrandom(&mut b).expect("rng");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn compress(data: &[u8]) -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(data, ruzstd::encoding::CompressionLevel::Fastest)
}

pub fn decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut dec = ruzstd::decoding::StreamingDecoder::new(data).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    dec.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn b64(b: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(b)
}

pub fn unb64(s: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(|_| "Invalid base64".to_string())
}
