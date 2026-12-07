//! Vendor normalization and automatic categorization.
//!
//! Order of precedence for a transaction's category:
//! 1. the transaction's own override,
//! 2. the user's vendor rule (moving a vendor to a category creates one),
//! 3. the built-in vendor dictionary,
//! 4. "other" (or "income" for money in).

use crate::model::{Category, Link};

/// Turn a raw bank payee into a stable vendor key.
/// `"SQ *BLUE BOTTLE COFFEE #123 SAN FRANCISCO CA"` -> `"blue bottle coffee"`.
pub fn vendor_key(payee: &str) -> String {
    let mut s = payee.to_lowercase();
    for p in [
        "pos debit ",
        "pos purchase ",
        "debit card purchase ",
        "purchase authorized on ",
        "recurring payment ",
        "checkcard ",
        "check card ",
        "visa direct ",
        "ach debit ",
        "ach credit ",
        "online payment ",
        "card purchase ",
        "sq *",
        "sq*",
        "tst* ",
        "tst*",
        "sp * ",
        "sp *",
        "sp*",
        "pp*",
        "paypal *",
        "paypal*",
        "dd *",
        "dd*",
        "pos ",
        "py *",
        "in *",
        "apl*",
        "ppl*",
        "bt*",
        "wpy*",
        "fs *",
        "ck*",
    ] {
        if let Some(rest) = s.strip_prefix(p) {
            s = rest.to_string();
        }
    }
    // Remove reference numbers, store numbers, dates, URLs, and trailing state codes.
    let words: Vec<&str> = s.split(|c: char| c.is_whitespace() || c == '*' || c == '#' || c == ',').filter(|w| !w.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    for w in words {
        let digits = w.chars().filter(|c| c.is_ascii_digit()).count();
        if digits >= 2 && digits * 2 >= w.len() {
            break; // a store/reference number usually ends the vendor name
        }
        let w = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '&' && c != '\'');
        let w = w.trim_start_matches("www.");
        let w = w.split(".com").next().unwrap_or(w);
        if w.is_empty() {
            continue;
        }
        out.push(w.to_string());
        if out.len() >= 4 {
            break;
        }
    }
    // Drop a trailing two-letter US state / country code.
    if out.len() > 1 && out.last().is_some_and(|w| w.len() == 2 && STATES.contains(&w.as_str())) {
        out.pop();
    }
    let key = out.join(" ");
    // Collapse known brands to a single key ("amazon mktp us" -> "amazon").
    for (needle, brand, _) in VENDORS {
        if has_words(&key, needle) {
            return brand.to_string();
        }
    }
    if key.is_empty() {
        payee.trim().to_lowercase()
    } else {
        key
    }
}

/// Category from the built-in dictionary, if the vendor is known.
pub fn builtin_category(vendor: &str) -> Option<&'static str> {
    VENDORS.iter().find(|(n, b, _)| vendor == *b || has_words(vendor, n)).map(|(_, _, c)| *c)
}

/// Words that give a category away when the vendor itself isn't known, checked in order.
const KEYWORDS: &[(&str, &str)] = &[
    ("payroll|direct dep|salary|paycheck|wages", "income"),
    ("interest paid|dividend|refund|cashback|cash back reward", "income"),
    ("autopay|payment thank you|credit card payment|card payment|transfer to|transfer from|xfer|zelle to self|online transfer", "transfers"),
    ("rent|apartments|apts|property management|leasing|mortgage|hoa|homeowners assoc", "housing"),
    ("electric|power|energy|water|sewer|utility|utilities|gas company|natural gas|waste|trash|internet|broadband|fiber|wireless|cable", "utilities"),
    ("grocery|groceries|supermarket|market|foods|farmers|produce|butcher|bakery", "groceries"),
    ("gas station|fuel|petro|shell oil|gasoline|chevron|exxon|sunoco|marathon|citgo|valero|wawa|racetrac", "fuel"),
    ("parking|toll|sunpass|e-zpass|transit|metro|bus|rail|uber|lyft|taxi|cab", "transport"),
    ("attorney|law office|law firm|law group|lawyer|legal services|legalzoom|notary|paralegal|mediation|esq ", "legal"),
    ("dmv|dept of motor|motor vehicle|passport|uscis|immigration|court|clerk of|city of|county of|state of|permit|license fee|vital records|social security admin", "government"),
    ("auto repair|tire|car wash|jiffy|oil change|registration", "transport"),
    ("daycare|day care|childcare|child care|preschool|nanny|babysit|after school|kindercare|bright horizons", "childcare"),
    ("student loan|loan payment|loan pmt|navient|nelnet|mohela|sallie mae|auto loan|car payment|personal loan|affirm|klarna|afterpay", "debt"),
    ("gym|fitness|yoga|pilates|crossfit|peloton|equinox|orangetheory|climbing", "fitness"),
    ("insurance|insur|geico|progressive|allstate|state farm|assurance", "insurance"),
    ("pharmacy|drug|medical|clinic|hospital|dental|dentist|doctor|urgent care|vision|optical|lab corp|labcorp|quest diag|health", "health"),
    ("coffee|cafe|espresso|roasters|tea house", "coffee"),
    ("restaurant|grill|kitchen|pizza|pizzeria|burger|taco|sushi|diner|bistro|bbq|wings|deli|bar & |pub|tavern|eatery|steakhouse|noodle|ramen|thai|chinese|mexican|cantina|doordash|grubhub|ubereats|uber eats", "dining"),
    ("cinema|theater|theatre|movies|concert|tickets|ticketmaster|museum|bowling|golf|arcade|games|steam|playstation|xbox|nintendo", "entertainment"),
    ("hotel|motel|inn |resort|airbnb|vrbo|airlines|airways|air lines|flight|expedia|booking.com|travel", "travel"),
    ("salon|barber|spa|nails|beauty|cosmetics|massage", "personal"),
    ("vet|veterinary|pet|petco|petsmart|chewy|grooming", "pets"),
    ("tuition|school|college|university|academy|course|udemy|coursera|books", "education"),
    ("donation|charity|church|foundation|gofundme|giving", "gifts"),
    ("irs|tax|treasury|dept of revenue", "taxes"),
    ("fee|overdraft|nsf|late charge|finance charge|interest charge|annual fee", "fees"),
    ("atm|cash withdrawal|withdrawal", "cash"),
    ("subscription|membership|monthly plan|premium", "subscriptions"),
    ("home depot|lowe's|hardware|plumbing|plumber|electrician|hvac|handyman|roofing|landscaping|lawn|pest control|cleaning service|maid service|locksmith|appliance repair", "home"),
    ("store|shop|outlet|mall|boutique|depot|supply|electronics", "shopping"),
];

/// Best guess for a payee no rule or dictionary knows, from words in the payee and memo.
pub fn guess_category(payee: &str, memo: &str, amount: i64) -> Option<&'static str> {
    let text = format!(" {} {} ", payee.to_lowercase(), memo.to_lowercase()).replace(['*', '#', ',', '.'], " ");
    for (words, cat) in KEYWORDS {
        for w in words.split('|') {
            let hit =
                if w.contains(' ') || w.ends_with(' ') { text.contains(w) } else { text.contains(&format!(" {w} ")) || text.contains(&format!(" {w}s ")) };
            if hit {
                // Money in that looks like a purchase is a refund: keep the shop's category.
                if *cat == "income" && amount < 0 {
                    continue;
                }
                return Some(cat);
            }
        }
    }
    None
}

/// Whole-word containment, so "irs" doesn't match "first" and "tax" doesn't match "taxi".
fn has_words(hay: &str, needle: &str) -> bool {
    let needle = needle.trim();
    hay == needle || hay.starts_with(&format!("{needle} ")) || hay.ends_with(&format!(" {needle}")) || hay.contains(&format!(" {needle} "))
}

/// Title-case a vendor key for display.
pub fn display_name(vendor: &str) -> String {
    vendor
        .split(' ')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

const STATES: &[&str] = &[
    "al", "ak", "az", "ar", "ca", "co", "ct", "de", "fl", "ga", "hi", "id", "il", "in", "ia", "ks", "ky", "la", "me", "md", "ma", "mi", "mn", "ms", "mo", "mt",
    "ne", "nv", "nh", "nj", "nm", "ny", "nc", "nd", "oh", "ok", "or", "pa", "ri", "sc", "sd", "tn", "tx", "ut", "vt", "va", "wa", "wv", "wi", "wy", "dc", "us",
    "uk", "gb",
];

/// (substring to match, canonical vendor key, category id)
pub const VENDORS: &[(&str, &str, &str)] = &[
    ("amazon prime", "amazon prime", "subscriptions"),
    ("amzn", "amazon", "shopping"),
    ("amazon", "amazon", "shopping"),
    ("walmart", "walmart", "groceries"),
    ("wal-mart", "walmart", "groceries"),
    ("target", "target", "shopping"),
    ("costco", "costco", "groceries"),
    ("whole foods", "whole foods", "groceries"),
    ("wholefds", "whole foods", "groceries"),
    ("trader joe", "trader joe's", "groceries"),
    ("kroger", "kroger", "groceries"),
    ("safeway", "safeway", "groceries"),
    ("aldi", "aldi", "groceries"),
    ("publix", "publix", "groceries"),
    ("h-e-b", "heb", "groceries"),
    ("wegmans", "wegmans", "groceries"),
    ("instacart", "instacart", "groceries"),
    ("tesco", "tesco", "groceries"),
    ("sainsbury", "sainsbury's", "groceries"),
    ("lidl", "lidl", "groceries"),
    ("starbucks", "starbucks", "coffee"),
    ("dunkin", "dunkin'", "coffee"),
    ("blue bottle", "blue bottle", "coffee"),
    ("peet", "peet's coffee", "coffee"),
    ("tim hortons", "tim hortons", "coffee"),
    ("mcdonald", "mcdonald's", "dining"),
    ("chipotle", "chipotle", "dining"),
    ("subway", "subway", "dining"),
    ("chick-fil-a", "chick-fil-a", "dining"),
    ("taco bell", "taco bell", "dining"),
    ("wendy", "wendy's", "dining"),
    ("burger king", "burger king", "dining"),
    ("domino", "domino's", "dining"),
    ("pizza hut", "pizza hut", "dining"),
    ("panera", "panera", "dining"),
    ("sweetgreen", "sweetgreen", "dining"),
    ("doordash", "doordash", "dining"),
    ("grubhub", "grubhub", "dining"),
    ("uber eats", "uber eats", "dining"),
    ("ubereats", "uber eats", "dining"),
    ("deliveroo", "deliveroo", "dining"),
    ("uber", "uber", "transport"),
    ("lyft", "lyft", "transport"),
    ("bolt", "bolt", "transport"),
    ("mta", "mta", "transport"),
    ("clipper", "clipper", "transport"),
    ("bart", "bart", "transport"),
    ("amtrak", "amtrak", "travel"),
    ("shell", "shell", "fuel"),
    ("chevron", "chevron", "fuel"),
    ("exxon", "exxon", "fuel"),
    ("mobil", "mobil", "fuel"),
    ("bp ", "bp", "fuel"),
    ("arco", "arco", "fuel"),
    ("valero", "valero", "fuel"),
    ("sunoco", "sunoco", "fuel"),
    ("wawa", "wawa", "fuel"),
    ("speedway", "speedway", "fuel"),
    ("netflix", "netflix", "subscriptions"),
    ("spotify", "spotify", "subscriptions"),
    ("hulu", "hulu", "subscriptions"),
    ("disney plus", "disney+", "subscriptions"),
    ("disneyplus", "disney+", "subscriptions"),
    ("hbo max", "max", "subscriptions"),
    ("youtube", "youtube", "subscriptions"),
    ("itunes", "apple services", "subscriptions"),
    ("google storage", "google one", "subscriptions"),
    ("google one", "google one", "subscriptions"),
    ("microsoft", "microsoft", "subscriptions"),
    ("adobe", "adobe", "subscriptions"),
    ("dropbox", "dropbox", "subscriptions"),
    ("openai", "openai", "subscriptions"),
    ("anthropic", "anthropic", "subscriptions"),
    ("patreon", "patreon", "subscriptions"),
    ("audible", "audible", "subscriptions"),
    ("peloton", "peloton", "fitness"),
    ("planet fitness", "planet fitness", "fitness"),
    ("cvs", "cvs", "health"),
    ("walgreens", "walgreens", "health"),
    ("rite aid", "rite aid", "health"),
    ("comcast", "comcast", "utilities"),
    ("xfinity", "xfinity", "utilities"),
    ("verizon", "verizon", "utilities"),
    ("at&t", "at&t", "utilities"),
    ("t-mobile", "t-mobile", "utilities"),
    ("spectrum", "spectrum", "utilities"),
    ("pg&e", "pg&e", "utilities"),
    ("con ed", "con edison", "utilities"),
    ("duke energy", "duke energy", "utilities"),
    ("electric", "electric", "utilities"),
    ("water", "water", "utilities"),
    ("rent", "rent", "housing"),
    ("mortgage", "mortgage", "housing"),
    ("home depot", "home depot", "home"),
    ("lowe's", "lowe's", "home"),
    ("lowes", "lowe's", "home"),
    ("ikea", "ikea", "shopping"),
    ("best buy", "best buy", "shopping"),
    ("apple store", "apple store", "shopping"),
    ("ebay", "ebay", "shopping"),
    ("etsy", "etsy", "shopping"),
    ("shein", "shein", "shopping"),
    ("temu", "temu", "shopping"),
    ("nike", "nike", "shopping"),
    ("zara", "zara", "shopping"),
    ("h&m", "h&m", "shopping"),
    ("sephora", "sephora", "personal"),
    ("ulta", "ulta", "personal"),
    ("steam", "steam", "entertainment"),
    ("playstation", "playstation", "entertainment"),
    ("xbox", "xbox", "entertainment"),
    ("nintendo", "nintendo", "entertainment"),
    ("amc", "amc theatres", "entertainment"),
    ("ticketmaster", "ticketmaster", "entertainment"),
    ("airbnb", "airbnb", "travel"),
    ("delta air", "delta", "travel"),
    ("united air", "united", "travel"),
    ("american air", "american airlines", "travel"),
    ("southwest", "southwest", "travel"),
    ("jetblue", "jetblue", "travel"),
    ("marriott", "marriott", "travel"),
    ("hilton", "hilton", "travel"),
    ("expedia", "expedia", "travel"),
    ("booking", "booking.com", "travel"),
    ("geico", "geico", "insurance"),
    ("state farm", "state farm", "insurance"),
    ("progressive", "progressive", "insurance"),
    ("allstate", "allstate", "insurance"),
    ("lemonade", "lemonade", "insurance"),
    ("chewy", "chewy", "pets"),
    ("petco", "petco", "pets"),
    ("petsmart", "petsmart", "pets"),
    ("irs", "irs", "taxes"),
    ("tax", "tax", "taxes"),
    ("payroll", "payroll", "income"),
    ("direct dep", "payroll", "income"),
    ("salary", "payroll", "income"),
    ("interest paid", "interest", "income"),
    ("dividend", "dividend", "income"),
    ("venmo", "venmo", "transfers"),
    ("zelle", "zelle", "transfers"),
    ("cash app", "cash app", "transfers"),
    ("transfer", "transfer", "transfers"),
    ("autopay", "card payment", "transfers"),
    ("payment thank you", "card payment", "transfers"),
    ("atm", "atm", "cash"),
    ("overdraft", "bank fee", "fees"),
    ("monthly service fee", "bank fee", "fees"),
    ("foreign transaction fee", "bank fee", "fees"),
    ("coursera", "coursera", "education"),
    ("udemy", "udemy", "education"),
    ("tuition", "tuition", "education"),
    ("legalzoom", "legalzoom", "legal"),
    ("rocket lawyer", "rocket lawyer", "legal"),
    ("uscis", "uscis", "government"),
    ("dmv", "dmv", "government"),
    ("us passport", "passport", "government"),
    ("kindercare", "kindercare", "childcare"),
    ("bright horizons", "bright horizons", "childcare"),
    ("care.com", "care.com", "childcare"),
    ("navient", "navient", "debt"),
    ("nelnet", "nelnet", "debt"),
    ("mohela", "mohela", "debt"),
    ("sallie mae", "sallie mae", "debt"),
    ("affirm", "affirm", "debt"),
    ("klarna", "klarna", "debt"),
    ("afterpay", "afterpay", "debt"),
    ("equinox", "equinox", "fitness"),
    ("orangetheory", "orangetheory", "fitness"),
    ("24 hour fitness", "24 hour fitness", "fitness"),
    ("angi", "angi", "home"),
    ("terminix", "terminix", "home"),
];

pub fn default_categories() -> Vec<Category> {
    let c = |id: &str, name: &str, group: &str, color: &str, icon: &str| Category {
        id: id.into(),
        name: name.into(),
        group: group.into(),
        color: color.into(),
        icon: icon.into(),
        income: id == "income",
        excluded: id == "transfers",
    };
    vec![
        c("housing", "Housing", "Essentials", "#5e5ce6", "house"),
        c("utilities", "Utilities", "Essentials", "#64d2ff", "bolt"),
        c("groceries", "Groceries", "Essentials", "#30d158", "cart"),
        c("transport", "Transport", "Essentials", "#0a84ff", "car"),
        c("fuel", "Fuel", "Essentials", "#ff9f0a", "fuel"),
        c("insurance", "Insurance", "Essentials", "#8e8e93", "shield"),
        c("health", "Health", "Essentials", "#ff375f", "heart"),
        c("dining", "Dining out", "Lifestyle", "#ff6b3d", "fork"),
        c("coffee", "Coffee", "Lifestyle", "#a2845e", "cup"),
        c("shopping", "Shopping", "Lifestyle", "#bf5af2", "bag"),
        c("entertainment", "Entertainment", "Lifestyle", "#ff2d55", "ticket"),
        c("subscriptions", "Subscriptions", "Lifestyle", "#7d7aff", "repeat"),
        c("travel", "Travel", "Lifestyle", "#40c8e0", "plane"),
        c("personal", "Personal care", "Lifestyle", "#ff8fab", "sparkle"),
        c("pets", "Pets", "Lifestyle", "#c69c6d", "paw"),
        c("fitness", "Fitness", "Lifestyle", "#66d4cf", "heart"),
        c("home", "Home & repairs", "Essentials", "#ac8e68", "house"),
        c("childcare", "Childcare & kids", "Essentials", "#ffb340", "user"),
        c("education", "Education", "Growth", "#32ade6", "book"),
        c("gifts", "Gifts & giving", "Growth", "#ffd60a", "gift"),
        c("taxes", "Taxes", "Obligations", "#636366", "doc"),
        c("fees", "Fees", "Obligations", "#ff453a", "warn"),
        c("legal", "Legal", "Obligations", "#8e6cef", "doc"),
        c("government", "Government & licenses", "Obligations", "#5a7d9a", "flag"),
        c("debt", "Loan payments", "Obligations", "#d0544c", "card"),
        c("cash", "Cash", "Other", "#34c759", "cash"),
        c("other", "Other", "Other", "#98989d", "dots"),
        c("income", "Income", "Income", "#30d158", "arrow-down"),
        c("transfers", "Transfers", "Other", "#aeaeb2", "arrows"),
    ]
}

/// Presets for "Linked apps". On iOS the web link is a universal link: it opens the
/// bank's app when it's installed, and the website otherwise.
pub fn default_links() -> Vec<Link> {
    let l = |id: &str, name: &str, web: &str, android: &str, kind: &str| Link {
        id: id.into(),
        name: name.into(),
        web: web.into(),
        ios: String::new(),
        android: android.into(),
        kind: kind.into(),
    };
    vec![
        l("chase", "Chase", "https://www.chase.com", "com.chase.sig.android", "bank"),
        l("bofa", "Bank of America", "https://www.bankofamerica.com", "com.infonow.bofa", "bank"),
        l("wellsfargo", "Wells Fargo", "https://www.wellsfargo.com", "com.wf.wellsfargomobile", "bank"),
        l("capitalone", "Capital One", "https://www.capitalone.com", "com.konylabs.capitalone", "bank"),
        l("citi", "Citi", "https://online.citi.com", "com.citi.citimobile", "bank"),
        l("amex", "American Express", "https://www.americanexpress.com", "com.americanexpress.android.acctsvcs.us", "card"),
        l("discover", "Discover", "https://www.discover.com", "com.discoverfinancial.mobile", "card"),
        l("ally", "Ally", "https://www.ally.com", "com.ally.MobileBanking", "bank"),
        l("sofi", "SoFi", "https://www.sofi.com", "com.sofi.mobile", "bank"),
        l("schwab", "Charles Schwab", "https://www.schwab.com", "com.schwab.mobile", "broker"),
        l("fidelity", "Fidelity", "https://digital.fidelity.com", "com.fidelity.android", "broker"),
        l("vanguard", "Vanguard", "https://investor.vanguard.com", "com.vanguard", "broker"),
        l("robinhood", "Robinhood", "https://robinhood.com", "com.robinhood.android", "broker"),
        l("etrade", "E*TRADE", "https://us.etrade.com", "com.etrade.mobilepro.activity", "broker"),
        l("ibkr", "Interactive Brokers", "https://www.interactivebrokers.com", "atws.app", "broker"),
        l("webull", "Webull", "https://www.webull.com", "org.dayup.stocks", "broker"),
        l("coinbase", "Coinbase", "https://www.coinbase.com", "com.coinbase.android", "crypto"),
        l("paypal", "PayPal", "https://www.paypal.com", "com.paypal.android.p2pmobile", "payments"),
        l("venmo", "Venmo", "https://venmo.com", "com.venmo", "payments"),
        l("cashapp", "Cash App", "https://cash.app", "com.squareup.cash", "payments"),
        l("revolut", "Revolut", "https://www.revolut.com", "com.revolut.revolut", "bank"),
        l("monzo", "Monzo", "https://monzo.com", "co.uk.getmondo", "bank"),
        l("wise", "Wise", "https://wise.com", "com.transferwise.android", "bank"),
        l("simplefin", "SimpleFIN Bridge", "https://beta-bridge.simplefin.org", "", "sync"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_noisy_payees() {
        assert_eq!(vendor_key("SQ *BLUE BOTTLE COFFEE #123 SAN FRANCISCO CA"), "blue bottle");
        assert_eq!(vendor_key("AMZN Mktp US*2K4L19"), "amazon");
        assert_eq!(vendor_key("STARBUCKS STORE 08812"), "starbucks");
        assert_eq!(vendor_key("Joe's Diner 4412 Austin TX"), "joe's diner");
        assert_eq!(vendor_key("TST* Lucky Noodle"), "lucky noodle");
        assert_eq!(builtin_category("starbucks"), Some("coffee"));
        assert_eq!(builtin_category("joe's diner"), None);
        assert_eq!(display_name("joe's diner"), "Joe's Diner");
        assert_eq!(builtin_category(&vendor_key("FIRST WATCH 123")), None);
        assert_eq!(builtin_category(&vendor_key("Yellow Taxi")), None);
    }

    #[test]
    fn guesses_newer_categories() {
        assert_eq!(guess_category("SMITH & JONES LAW FIRM", "", -50_000), Some("legal"));
        assert_eq!(guess_category("CA DMV FEE", "", -9_000), Some("government"));
        assert_eq!(guess_category("COUNTY OF TRAVIS PERMIT", "", -12_000), Some("government"));
        assert_eq!(guess_category("SUNSHINE DAYCARE", "", -120_000), Some("childcare"));
        assert_eq!(guess_category("NAVIENT STUDENT LOAN", "", -30_000), Some("debt"));
        assert_eq!(guess_category("DOWNTOWN YOGA", "", -2_000), Some("fitness"));
        assert_eq!(guess_category("ACE PLUMBING CO", "", -25_000), Some("home"));
        assert_eq!(guess_category("IRS USATAXPYMT", "", -100_000), Some("taxes"));
        let ids: Vec<String> = default_categories().into_iter().map(|c| c.id).collect();
        for k in KEYWORDS.iter().map(|(_, c)| *c).chain(VENDORS.iter().map(|(_, _, c)| *c)) {
            assert!(ids.iter().any(|i| i == k), "{k} is not a default category");
        }
    }
}
