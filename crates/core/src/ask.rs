//! Ask: plain questions about your money, answered from your own data on this device.
//! No network, no model; a small parser picks out what you're asking about (spending,
//! a category or vendor, a period, pending charges, bills, net worth...) and answers in
//! sentences with `**bold**` numbers, plus a table or list when that helps.

use crate::brief::{self, cents, day_label, join_and, range_label};
use crate::date;
use crate::ledger::Ledger;
use crate::model::*;
use crate::reports;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    pub from: String,
    pub to: String,
    /// The same span just before, for "compared with".
    pub prev_from: String,
    pub prev_to: String,
    /// "this month", "last week", "October"...
    pub label: String,
    pub prev_label: String,
}

fn month_range(y: i64, m: u32) -> (String, String) {
    (format!("{y:04}-{m:02}-01"), format!("{y:04}-{m:02}-{:02}", date::days_in_month(y, m)))
}

fn shift_month(y: i64, m: u32, n: i64) -> (i64, u32) {
    let t = y * 12 + (m as i64 - 1) + n;
    (t.div_euclid(12), (t.rem_euclid(12) + 1) as u32)
}

/// Find the period a question is about. `None` when it doesn't name one.
pub fn parse_range(q: &str, today: &str) -> Option<Range> {
    let t0 = date::parse(today)?;
    let (y, m, d) = date::civil_from_days(t0);
    let fmt = date::format;
    let days = |from: i64, to: i64, label: &str, prev_label: &str| {
        let n = to - from + 1;
        Some(Range { from: fmt(from), to: fmt(to), prev_from: fmt(from - n), prev_to: fmt(from - 1), label: label.into(), prev_label: prev_label.into() })
    };
    if q.contains("today") {
        return days(t0, t0, "today", "yesterday");
    }
    if q.contains("yesterday") {
        return days(t0 - 1, t0 - 1, "yesterday", "the day before");
    }
    let wd = date::weekday(t0) as i64; // 0 = Monday
    if q.contains("last week") {
        return days(t0 - wd - 7, t0 - wd - 1, "last week", "the week before");
    }
    if q.contains("this week") || q.contains("week") && !q.contains("weeks") {
        return Some(Range {
            from: fmt(t0 - wd),
            to: today.into(),
            prev_from: fmt(t0 - wd - 7),
            prev_to: fmt(t0 - 7),
            label: "this week".into(),
            prev_label: "the same days last week".into(),
        });
    }
    // "last 30 days", "past 3 months", "last 2 weeks"
    let words: Vec<&str> = q.split_whitespace().collect();
    for w in words.windows(3) {
        if matches!(w[0], "last" | "past") {
            if let Ok(n) = w[1].parse::<i64>() {
                let n = n.clamp(1, 3650);
                let span = match w[2].trim_end_matches('s') {
                    "day" => n,
                    "week" => n * 7,
                    "month" => n * 30,
                    "year" => n * 365,
                    _ => continue,
                };
                return days(t0 - span + 1, t0, &format!("the last {n} {}", w[2]), &format!("the {n} {} before", w[2]));
            }
        }
    }
    let prev_month = |yy: i64, mm: u32| {
        let (py, pm) = shift_month(yy, mm, -1);
        let (pf, pt) = month_range(py, pm);
        (pf, pt, cap(MONTHS[(pm - 1) as usize]))
    };
    if q.contains("last month") {
        let (ly, lm) = shift_month(y, m, -1);
        let (f, t) = month_range(ly, lm);
        let (pf, pt, pl) = prev_month(ly, lm);
        return Some(Range { from: f, to: t, prev_from: pf, prev_to: pt, label: format!("in {}", cap(MONTHS[(lm - 1) as usize])), prev_label: pl });
    }
    if q.contains("this month") || q.contains("so far") {
        let (ly, lm) = shift_month(y, m, -1);
        let dd = d.min(date::days_in_month(ly, lm));
        return Some(Range {
            from: format!("{y:04}-{m:02}-01"),
            to: today.into(),
            prev_from: format!("{ly:04}-{lm:02}-01"),
            prev_to: format!("{ly:04}-{lm:02}-{dd:02}"),
            label: "this month".into(),
            prev_label: range_label(&format!("{ly:04}-{lm:02}-01"), &format!("{ly:04}-{lm:02}-{dd:02}"), today),
        });
    }
    if q.contains("last year") {
        return Some(Range {
            from: format!("{}-01-01", y - 1),
            to: format!("{}-12-31", y - 1),
            prev_from: format!("{}-01-01", y - 2),
            prev_to: format!("{}-12-31", y - 2),
            label: format!("last year ({})", y - 1),
            prev_label: format!("{}", y - 2),
        });
    }
    if q.contains("this year") || q.contains("year to date") || q.contains("ytd") {
        let ly = format!("{}-{}", y - 1, &today[5..]);
        return Some(Range {
            from: format!("{y}-01-01"),
            to: today.into(),
            prev_from: format!("{}-01-01", y - 1),
            prev_to: if ly.ends_with("02-29") { format!("{}-02-28", y - 1) } else { ly },
            label: "this year".into(),
            prev_label: "the same time last year".into(),
        });
    }
    // A month by name: the most recent one that isn't in the future.
    for (i, name) in MONTHS.iter().enumerate() {
        let short = &name[..3];
        if words.iter().any(|w| *w == *name || (*w == short && short != "may") || (*w == "may" && name == &"may" && q.contains("in may"))) {
            let mm = i as u32 + 1;
            let yy = words.iter().find_map(|w| w.parse::<i64>().ok().filter(|n| (1990..=2100).contains(n))).unwrap_or(if mm > m { y - 1 } else { y });
            let (f, t) = month_range(yy, mm);
            let t = if t.as_str() > today { today.to_string() } else { t };
            let (pf, pt, pl) = prev_month(yy, mm);
            let label = if yy == y { format!("in {}", cap(name)) } else { format!("in {} {yy}", cap(name)) };
            return Some(Range { from: f, to: t, prev_from: pf, prev_to: pt, label, prev_label: pl });
        }
    }
    None
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn this_month(today: &str) -> Range {
    parse_range("this month", today).unwrap()
}

/// What the question is about: a set of category ids, or a vendor.
#[derive(Debug, PartialEq)]
pub enum Target {
    All,
    Categories(Vec<String>, String),
    Vendor(String, String),
}

const SYNONYMS: &[(&str, &[&str])] = &[
    ("eating out", &["dining"]),
    ("restaurants", &["dining"]),
    ("restaurant", &["dining"]),
    ("takeout", &["dining"]),
    ("food", &["dining", "groceries", "coffee"]),
    ("grocery", &["groceries"]),
    ("gas", &["fuel"]),
    ("car", &["transport", "fuel"]),
    ("auto", &["transport", "fuel"]),
    ("transportation", &["transport", "fuel"]),
    ("rent", &["housing"]),
    ("mortgage", &["housing"]),
    ("bills", &["utilities"]),
    ("streaming", &["subscriptions"]),
    ("fun", &["entertainment"]),
    ("medical", &["health"]),
    ("doctor", &["health"]),
    ("pharmacy", &["health"]),
    ("flights", &["travel"]),
    ("hotels", &["travel"]),
    ("clothes", &["shopping"]),
    ("amazon", &[]),
];

pub fn parse_target(l: &Ledger, q: &str) -> Target {
    let cats = l.list::<Category>(CATEGORY);
    let padded = format!(" {q} ");
    for (word, ids) in SYNONYMS {
        if !ids.is_empty() && padded.contains(&format!(" {word} ")) {
            let names: Vec<String> = ids.iter().filter_map(|id| cats.iter().find(|c| c.id == *id).map(|c| c.name.to_lowercase())).collect();
            return Target::Categories(ids.iter().map(|s| s.to_string()).collect(), join_and(&names));
        }
    }
    for c in &cats {
        if c.income || c.excluded {
            continue;
        }
        let name = c.name.to_lowercase();
        let first = name.split([' ', '&']).next().unwrap_or("").to_string();
        if padded.contains(&format!(" {name} ")) || padded.contains(&format!(" {} ", c.id)) || (first.len() >= 4 && padded.contains(&format!(" {first} "))) {
            return Target::Categories(vec![c.id.clone()], c.name.to_lowercase());
        }
    }
    // A vendor you've paid: the longest display name the question mentions.
    let mut best: Option<(String, String)> = None;
    let mut seen = std::collections::HashSet::new();
    for t in l.list::<Txn>(TXN) {
        if t.amount >= 0 || !seen.insert(t.vendor.clone()) {
            continue;
        }
        let name = crate::categorize::display_name(&t.vendor);
        let lname = name.to_lowercase();
        let key = t.vendor.to_lowercase();
        let hit =
            [lname.as_str(), key.as_str(), lname.split_whitespace().next().unwrap_or("")].iter().any(|n| n.len() >= 3 && padded.contains(&format!(" {n} ")));
        if hit && best.as_ref().is_none_or(|(_, b)| name.len() > b.len()) {
            best = Some((t.vendor.clone(), name));
        }
    }
    match best {
        Some((v, n)) => Target::Vendor(v, n),
        None => Target::All,
    }
}

fn normalize(q: &str) -> String {
    q.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '$' || c == '\'' || c == ' ' || c == '-' { c } else { ' ' })
        .collect::<String>()
        .replace('\'', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn has(q: &str, words: &[&str]) -> bool {
    let p = format!(" {q} ");
    words.iter().any(|w| p.contains(&format!(" {w} ")))
}

fn answer(text: String, extra: Value) -> Value {
    let mut v = json!({"answer": text});
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        for (k, x) in e {
            o.insert(k.clone(), x.clone());
        }
    }
    v
}

pub fn ask(l: &Ledger, today: &str, raw: &str) -> Value {
    let q = normalize(raw);
    let moving_to = (crate::feature(l, "moving") && has(&q, &["move", "moving", "moved", "relocate", "relocating", "live in", "living in"]))
        .then(|| crate::moving::find(raw))
        .flatten();
    let mut out = if q.is_empty() {
        help(l, today)
    } else if let Some(to) = moving_to {
        moving(l, today, &to)
    } else if crate::feature(l, "transfers")
        && (has(&q, &["50 30 20", "503020", "split", "automatic transfer", "automatic transfers", "auto transfer", "autopilot", "automate"])
            || (has(&q, &["transfer", "transfers"]) && has(&q, &["set up", "setup", "automatic", "recurring", "every payday"])))
    {
        transfers(l, today)
    } else if has(&q, &["pending", "clearing", "hasnt cleared", "not posted"]) {
        pending(l, today)
    } else if has(&q, &["subscription", "subscriptions", "recurring", "memberships"]) {
        subscriptions(l, today)
    } else if has(&q, &["coming up", "upcoming", "due", "next bills", "bills coming"]) || (has(&q, &["bills"]) && !has(&q, &["spend", "spent"])) {
        upcoming(l, today)
    } else if has(&q, &["net worth", "worth", "how much do i have", "balance", "balances", "accounts"]) {
        net_worth(l, today)
    } else if has(&q, &["debt", "debts", "owe", "utilization", "interest", "credit card", "card", "cards"]) {
        debts(l, today)
    } else if has(&q, &["income", "earn", "earned", "salary", "paycheck", "make", "made"]) {
        income(l, today, &q)
    } else if has(&q, &["budget", "budgets", "over budget", "limit", "limits"]) {
        budgets(l, today)
    } else if has(&q, &["afford", "left to spend", "safe to spend", "can i spend"]) {
        afford(l, today)
    } else if has(&q, &["save", "saving", "savings", "saved"]) {
        savings(l, today)
    } else if has(&q, &["biggest", "largest", "most expensive", "top purchases", "big purchases"]) {
        biggest(l, today, &q)
    } else if has(&q, &["why", "changed", "change", "compare", "compared", "increase", "decrease", "more than", "less than", "up", "down", "higher", "lower"]) {
        why(l, today, &q)
    } else if has(&q, &["spend", "spent", "spending", "cost", "pay", "paid", "where", "go", "went", "much"]) || parse_target(l, &q) != Target::All {
        spent(l, today, &q)
    } else {
        help(l, today)
    };
    if out.get("followups").is_none() {
        out["followups"] = json!(followups(&q));
    }
    out["question"] = json!(raw.trim());
    out
}

/// "How do I set up 50/30/20?"
fn transfers(l: &Ledger, today: &str) -> Value {
    let p = crate::transfers::plan(l, today, &json!({}));
    let (n, w, sv) = (p["split"]["needs"].as_i64().unwrap_or(50), p["split"]["wants"].as_i64().unwrap_or(30), p["split"]["save"].as_i64().unwrap_or(20));
    let b = |i: usize| p["buckets"][i]["per_pay"].as_i64().unwrap_or(0);
    let text = if p["income"].as_i64().unwrap_or(0) > 0 {
        format!(
            "With a {n}/{w}/{sv} split and pay {}, each paycheck is about {} for needs, {} for wants and {} for savings. Set up an automatic transfer of {} to savings the day after payday (or split your direct deposit at work), and the Automate screen walks you through it for your bank.",
            p["freq_name"].as_str().unwrap_or("").to_lowercase(),
            cents(b(0)),
            cents(b(1)),
            cents(b(2)),
            cents(b(2))
        )
    } else {
        format!("A {n}/{w}/{sv} split puts {n}% of take-home pay toward needs, {w}% toward wants and {sv}% into savings. Add your income and the Automate screen works out each transfer and shows how to set it up at your bank.")
    };
    answer(text, json!({"open": {"view": "transfers"}}))
}

/// "What if I move to Austin?"
fn moving(l: &Ledger, today: &str, to: &str) -> Value {
    let r = crate::moving::compare(l, today, None, to, None, "same");
    let mut text = r["headline"].as_str().unwrap_or("").to_string();
    if let Some(first) = r["why"].as_array().and_then(|w| w.first()).and_then(|x| x.as_str()) {
        text.push(' ');
        text.push_str(first);
    }
    let rows: Vec<Value> = r["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            let d = x["diff"].as_i64().unwrap_or(0);
            json!([
                x["name"],
                cents(x["now"].as_i64().unwrap_or(0)),
                cents(x["there"].as_i64().unwrap_or(0)),
                if d == 0 { "—".to_string() } else { format!("{}{}", if d > 0 { "+" } else { "−" }, cents(d.abs())) }
            ])
        })
        .collect();
    let table = json!({"columns": ["Monthly", "Now", "There", "Change"], "rows": rows});
    answer(text, json!({"table": table, "open": {"view": "moving", "to": to}}))
}

fn followups(q: &str) -> Vec<&'static str> {
    let all = [
        "Why is my spending up?",
        "What's pending?",
        "What bills are coming up?",
        "What are my subscriptions?",
        "Where did my money go this week?",
        "How is my net worth doing?",
    ];
    all.into_iter().filter(|f| normalize(f) != q).take(3).collect()
}

fn help(l: &Ledger, today: &str) -> Value {
    let b = brief::brief(l, today, "month");
    answer(
        "I can answer questions about your spending, pending charges, bills, subscriptions, budgets, income, savings, cards and net worth, for any period you name (\"last month\", \"in October\", \"the last 30 days\"). Try one of these:".into(),
        json!({"followups": b["questions"]}),
    )
}

fn spending_on(l: &Ledger, target: &Target, from: &str, to: &str) -> (i64, u32, Vec<reports::TxnView>, Vec<reports::Bucket>) {
    let s = reports::spending(l, from, to, 100_000);
    let keep = |t: &reports::TxnView| match target {
        Target::All => true,
        Target::Categories(ids, _) => ids.contains(&t.category_final),
        Target::Vendor(v, _) => t.txn.vendor == *v,
    };
    let (total, count) = match target {
        Target::All => (s.spent, s.biggest.len() as u32),
        Target::Categories(ids, _) => s.by_category.iter().filter(|b| ids.contains(&b.category)).fold((0, 0), |a, b| (a.0 + b.amount, a.1 + b.count)),
        Target::Vendor(..) => s.biggest.iter().filter(|t| keep(t)).fold((0, 0), |a, t| (a.0 - t.txn.amount, a.1 + 1)),
    };
    let items: Vec<reports::TxnView> = s.biggest.into_iter().filter(|t| keep(t)).collect();
    let buckets = match target {
        Target::All => s.by_category,
        _ => {
            let mut by: BTreeMap<String, reports::Bucket> = BTreeMap::new();
            for t in &items {
                let b = by.entry(t.txn.vendor.clone()).or_insert_with(|| reports::Bucket {
                    id: t.txn.vendor.clone(),
                    name: t.vendor_name.clone(),
                    ..Default::default()
                });
                b.amount += -t.txn.amount;
                b.count += 1;
            }
            let mut v: Vec<reports::Bucket> = by.into_values().collect();
            v.sort_by_key(|b| -b.amount);
            v
        }
    };
    (total, count, items, buckets)
}

fn txn_rows(items: &[reports::TxnView], today: &str, n: usize) -> Value {
    json!(items.iter().take(n).map(|t| json!({"date": t.txn.date, "when": day_label(&t.txn.date, today), "name": t.vendor_name, "amount": -t.txn.amount, "category": t.category_final, "pending": t.txn.pending})).collect::<Vec<_>>())
}

fn compare_phrase(now: i64, then: i64, prev_label: &str) -> String {
    compare_phrase_t(now, then, prev_label, false)
}

/// "That's $X more than …", colored: more is bad for spending, good for income.
fn compare_phrase_t(now: i64, then: i64, prev_label: &str, more_is_good: bool) -> String {
    let diff = now - then;
    if then == 0 && now == 0 {
        return String::new();
    }
    if then == 0 {
        return format!(" There was nothing in {prev_label}.");
    }
    let p = (diff as f64 / then as f64 * 100.0).round();
    if p.abs() < 2.0 {
        return format!(" That's about the same as {prev_label} (**{}**).", cents(then));
    }
    let body = format!(
        "**{}** {} than {prev_label} (**{}**), {} **{}%**",
        cents(diff),
        if diff > 0 { "more" } else { "less" },
        cents(then),
        if diff > 0 { "up" } else { "down" },
        p.abs()
    );
    let body = if (diff > 0) == more_is_good { brief::good(&body) } else { brief::bad(&body) };
    format!(" That's {body}.")
}

fn spent(l: &Ledger, today: &str, q: &str) -> Value {
    let r = parse_range(q, today).unwrap_or_else(|| this_month(today));
    let target = parse_target(l, q);
    let (total, count, items, buckets) = spending_on(l, &target, &r.from, &r.to);
    let (then, _, _, _) = spending_on(l, &target, &r.prev_from, &r.prev_to);
    let what = match &target {
        Target::All => String::new(),
        Target::Categories(_, n) => format!(" on {n}"),
        Target::Vendor(_, n) => format!(" at {n}"),
    };
    let mut text = if total == 0 && count == 0 {
        format!("You haven't spent anything{what} {}.", r.label)
    } else {
        format!("You spent **{}**{what} {} ({} {}).", cents(total), r.label, count, if count == 1 { "purchase" } else { "purchases" })
    };
    text.push_str(&compare_phrase(total, then, &r.prev_label));
    if let Some(b) = buckets.first().filter(|b| b.amount > 0 && buckets.len() > 1) {
        let share = (b.amount as f64 / total.max(1) as f64 * 100.0).round();
        text.push_str(&format!(" The most went to {} (**{}**, {}%).", b.name, cents(b.amount), share));
    }
    let table = json!({
        "columns": [if matches!(target, Target::All) { "Category" } else { "Where" }, "Amount", "Count"],
        "rows": buckets.iter().take(8).map(|b| json!([b.name, cents(b.amount), b.count.to_string()])).collect::<Vec<_>>(),
    });
    let view = match &target {
        Target::Categories(ids, _) if ids.len() == 1 => json!({"view": "transactions", "category": ids[0]}),
        _ => json!({"view": "spending"}),
    };
    answer(text, json!({"table": table, "items": txn_rows(&items, today, 6), "open": view, "range": {"from": r.from, "to": r.to}}))
}

fn why(l: &Ledger, today: &str, q: &str) -> Value {
    let r = parse_range(q, today);
    let (now, then, kind) = match &r {
        Some(r) => ((r.from.clone(), r.to.clone()), (r.prev_from.clone(), r.prev_to.clone()), "custom"),
        None => {
            let ((af, at), (bf, bt), _) = crate::goals::period("month", today);
            ((af, at), (bf, bt), "month")
        }
    };
    let sp = brief::spending_read(l, today, kind, (&now.0, &now.1), (&then.0, &then.1));
    let s = &sp.json;
    let mut text = s["headline"].as_str().unwrap_or("").to_string();
    if let Some(x) = s["why"].as_str().filter(|x| !x.is_empty()) {
        text.push(' ');
        text.push_str(x);
    }
    if let Some(x) = s["pending"]["text"].as_str().filter(|x| !x.is_empty()) {
        text.push(' ');
        text.push_str(x);
    }
    let rows: Vec<Value> = s["categories"]
        .as_array()
        .map(|a| {
            a.iter()
                .take(10)
                .map(|c| {
                    let d = c["diff"].as_i64().unwrap_or(0);
                    json!([
                        c["name"],
                        cents(c["now"].as_i64().unwrap_or(0)),
                        cents(c["then"].as_i64().unwrap_or(0)),
                        format!(
                            "{}{}",
                            if d > 0 {
                                "+"
                            } else if d < 0 {
                                "−"
                            } else {
                                ""
                            },
                            cents(d)
                        )
                    ])
                })
                .collect()
        })
        .unwrap_or_default();
    let table = json!({"columns": ["Category", cap(&sp.now_label), sp.then_label, "Change"], "rows": rows});
    answer(text, json!({"table": table, "items": s["drivers"], "open": {"view": "spending"}}))
}

fn biggest(l: &Ledger, today: &str, q: &str) -> Value {
    let r = parse_range(q, today).unwrap_or_else(|| this_month(today));
    let target = parse_target(l, q);
    let (_, _, items, _) = spending_on(l, &target, &r.from, &r.to);
    if items.is_empty() {
        return answer(format!("No purchases {}.", r.label), json!({}));
    }
    let top: Vec<String> =
        items.iter().take(3).map(|t| format!("**{}** at {} on {}", cents(t.txn.amount), t.vendor_name, day_label(&t.txn.date, today))).collect();
    answer(
        format!("Your biggest purchases {} were {}.", r.label, join_and(&top)),
        json!({"items": txn_rows(&items, today, 10), "open": {"view": "transactions"}}),
    )
}

fn pending(l: &Ledger, today: &str) -> Value {
    let s = reports::spending_where(l, "0000-01-01", today, 100_000, &|t| t.pending);
    if s.biggest.is_empty() {
        return answer("Nothing is pending right now; everything has posted.".into(), json!({}));
    }
    let mut text = format!("**{}** is pending across {} {}.", cents(s.spent), s.biggest.len(), if s.biggest.len() == 1 { "charge" } else { "charges" });
    if let Some(c) = s.by_category.first().filter(|_| s.by_category.len() > 1) {
        text.push_str(&format!(" The most is {} (**{}**).", c.name, cents(c.amount)));
    }
    text.push_str(" Pending charges can still change or drop off before they post.");
    answer(text, json!({"items": txn_rows(&s.biggest, today, 12), "open": {"view": "transactions"}}))
}

fn subscriptions(l: &Ledger, today: &str) -> Value {
    let rec = reports::recurring(l, today);
    if rec.is_empty() {
        return answer(
            "I haven't found any repeating charges yet. They show up after a vendor charges you about the same amount three times on a schedule.".into(),
            json!({}),
        );
    }
    let yearly: i64 = rec.iter().map(|r| r.yearly).sum();
    let top: Vec<String> = rec.iter().take(3).map(|r| format!("{} (**{}**)", r.name, cents(r.amount))).collect();
    let text = format!(
        "You have **{}** repeating charges costing about **{}** a month, **{}** a year. The biggest are {}.",
        rec.len(),
        cents(yearly / 12),
        cents(yearly),
        join_and(&top)
    );
    let table = json!({"columns": ["Charge", "Amount", "Every", "Next", "A year"],
        "rows": rec.iter().take(15).map(|r| json!([r.name, cents(r.amount), every(r.every_days), day_label(&r.next, today), cents(r.yearly)])).collect::<Vec<_>>()});
    answer(text, json!({"table": table, "open": {"view": "spending"}}))
}

fn every(d: i64) -> &'static str {
    match d {
        7 => "week",
        14 => "2 weeks",
        91 => "quarter",
        365 => "year",
        _ => "month",
    }
}

fn upcoming(l: &Ledger, today: &str) -> Value {
    let up = crate::advice::upcoming(l, today, 30);
    if up.is_empty() {
        return answer("No repeating bills are expected in the next 30 days.".into(), json!({}));
    }
    let total: i64 = up.iter().map(|r| r.amount).sum();
    let first: Vec<String> = up.iter().take(3).map(|r| format!("{} **{}** on {}", r.name, cents(r.amount), day_label(&r.next, today))).collect();
    let mut text = format!("About **{}** in {} bills is expected over the next 30 days. Next up: {}.", cents(total), up.len(), join_and(&first));
    let cards: Vec<Account> = l.accounts().into_iter().filter(|a| a.kind == "credit" && a.due_day > 0 && a.balance < 0 && !a.archived).collect();
    for a in cards {
        let due = brief::next_due(today, a.due_day);
        text.push_str(&format!(" {} is due {}.", a.name, day_label(&due, today)));
    }
    let table = json!({"columns": ["Bill", "Amount", "When"], "rows": up.iter().map(|r| json!([r.name, cents(r.amount), day_label(&r.next, today)])).collect::<Vec<_>>()});
    answer(text, json!({"table": table}))
}

fn net_worth(l: &Ledger, today: &str) -> Value {
    let nw = brief::net_worth_read(l, today, 7);
    let mut text = nw["headline"].as_str().unwrap_or("").to_string();
    if let Some(w) = nw["why"].as_str().filter(|w| !w.is_empty()) {
        text.push(' ');
        text.push_str(w);
    }
    let rows: Vec<Value> = nw["accounts"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    let v = x["value"].as_i64().unwrap_or(0);
                    let c = x["change"].as_i64().unwrap_or(0);
                    json!([
                        x["name"],
                        format!("{}{}", if v < 0 { "−" } else { "" }, cents(v)),
                        if c == 0 { "—".to_string() } else { format!("{}{}", if c > 0 { "+" } else { "−" }, cents(c)) }
                    ])
                })
                .collect()
        })
        .unwrap_or_default();
    answer(text, json!({"table": {"columns": ["Account", "Balance", "This week"], "rows": rows}, "open": {"view": "accounts"}}))
}

fn debts(l: &Ledger, _today: &str) -> Value {
    let d = crate::advice::debts(l, 0);
    if d.total == 0 {
        return answer("You don't owe anything on the accounts here.".into(), json!({}));
    }
    let mut text = format!("You owe **{}** in total.", cents(d.total));
    if d.card_limit > 0 {
        let u = d.cards as f64 / d.card_limit as f64 * 100.0;
        text.push_str(&format!(
            " Cards are at **{:.1}%** of their **{}** limit{}.",
            u,
            cents(d.card_limit),
            if u >= 30.0 { ", above the 30% that's usually advised" } else { "" }
        ));
    }
    if d.monthly_interest > 0 {
        text.push_str(&format!(" Interest costs about **{}** a month if balances aren't paid in full.", cents(d.monthly_interest)));
    }
    let rows: Vec<Value> = d.debts.iter().map(|x| json!([x.name, cents(x.balance), format!("{}%", x.apr), cents(x.min_payment)])).collect();
    answer(text, json!({"table": {"columns": ["Debt", "Owed", "APR", "Minimum"], "rows": rows}, "open": {"view": "accounts"}}))
}

fn income(l: &Ledger, today: &str, q: &str) -> Value {
    let r = parse_range(q, today).unwrap_or_else(|| this_month(today));
    let now = reports::spending(l, &r.from, &r.to, 0);
    let then = reports::spending(l, &r.prev_from, &r.prev_to, 0);
    let mut text = format!("You brought in **{}** {}.", cents(now.income), r.label);
    text.push_str(&compare_phrase_t(now.income, then.income, &r.prev_label, true));
    text.push_str(&format!(" After spending **{}**, that leaves **{}**{}.", cents(now.spent), cents(now.net), if now.net < 0 { " short" } else { "" }));
    answer(text, json!({}))
}

fn budgets(l: &Ledger, today: &str) -> Value {
    let b = reports::budgets(l, date::month_of(today), today);
    if b.is_empty() {
        return answer("You don't have any budgets yet. Plan → Budgets lets you set monthly limits.".into(), json!({"open": {"view": "budgets"}}));
    }
    let over: Vec<String> = b.iter().filter(|x| x.over).map(|x| format!("{} (over by **{}**)", x.name, cents(-x.remaining))).collect();
    let ahead: Vec<String> = b.iter().filter(|x| !x.over && x.spent > x.pace && x.pace > 0).map(|x| x.name.clone()).collect();
    let mut text = if over.is_empty() { "No budget is over this month.".to_string() } else { format!("Over budget this month: {}.", join_and(&over)) };
    if !ahead.is_empty() {
        text.push_str(&format!(" Spending faster than planned: {}.", join_and(&ahead)));
    }
    let rows: Vec<Value> = b
        .iter()
        .map(|x| {
            json!([x.name, cents(x.spent), cents(x.limit + x.carried), if x.remaining < 0 { format!("−{}", cents(x.remaining)) } else { cents(x.remaining) }])
        })
        .collect();
    answer(text, json!({"table": {"columns": ["Budget", "Spent", "Limit", "Left"], "rows": rows}, "open": {"view": "budgets"}}))
}

fn afford(l: &Ledger, today: &str) -> Value {
    let f = crate::advice::flow(l, today);
    let up = crate::advice::upcoming(l, today, 30);
    let bills: i64 = up.iter().map(|r| r.amount).sum();
    let cash = crate::advice::liquid(l);
    let first = format!("{}-01", date::month_of(today));
    let month = reports::spending(l, &first, today, 0);
    let mut text = format!("You have **{}** in cash and savings, and about **{}** of bills due in the next 30 days.", cents(cash), cents(bills));
    if f.income > 0 {
        let left = f.income - month.spent - bills;
        text.push_str(&format!(
            " In a typical month you bring in **{}**; you've spent **{}** so far this month, so after the bills about **{}** is {}.",
            cents(f.income),
            cents(month.spent),
            cents(left),
            if left >= 0 { "left" } else { "missing" }
        ));
    }
    text.push_str(" Keep a few months of expenses aside before a big purchase.");
    answer(text, json!({}))
}

fn savings(l: &Ledger, today: &str) -> Value {
    let f = crate::advice::flow(l, today);
    if f.income == 0 {
        return answer("I need a few months of income to work out your savings rate.".into(), json!({}));
    }
    let rate = f.saved as f64 / f.income as f64 * 100.0;
    let text = format!(
        "Over a typical month you bring in **{}** and spend **{}**, so you save **{}** ({:.0}% of income). Planners usually aim for 15–20%.",
        cents(f.income),
        cents(f.spent),
        cents(f.saved),
        rate
    );
    answer(text, json!({"open": {"view": "insights"}}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Imported;

    fn ledger() -> Ledger {
        let mut l = Ledger::with_defaults(1, 0);
        l.put(
            0,
            ACCOUNT,
            "card",
            &Account { id: "card".into(), name: "Card".into(), kind: "credit".into(), currency: "USD".into(), balance: -50_000, ..Default::default() },
        );
        let rows: Vec<Imported> = [
            ("2026-10-05", -4_000, "CHIPOTLE 2231"),
            ("2026-11-05", -6_000, "CHIPOTLE 2231"),
            ("2026-11-06", -2_500, "SHELL OIL 57444"),
            ("2026-11-20", -1_000, "TRADER JOE'S #552"),
        ]
        .iter()
        .map(|(d, a, p)| Imported { date: d.to_string(), amount: *a, payee: p.to_string(), memo: String::new(), external_id: format!("{d}{a}") })
        .collect();
        l.import(0, "card", &rows);
        l
    }

    #[test]
    fn periods() {
        let r = parse_range("how much last month", "2026-11-29").unwrap();
        assert_eq!((r.from.as_str(), r.to.as_str(), r.prev_from.as_str()), ("2026-10-01", "2026-10-31", "2026-09-01"));
        let r = parse_range("spent in december", "2026-11-29").unwrap();
        assert_eq!(r.from, "2025-12-01");
        let r = parse_range("the last 30 days", "2026-11-29").unwrap();
        assert_eq!((r.from.as_str(), r.prev_to.as_str()), ("2026-10-31", "2026-10-30"));
        assert!(parse_range("what's pending", "2026-11-29").is_none());
        // 2026-11-29 is a Sunday.
        let r = parse_range("last week", "2026-11-29").unwrap();
        assert_eq!((r.from.as_str(), r.to.as_str()), ("2026-11-16", "2026-11-22"));
    }

    #[test]
    fn answers_moving_questions() {
        let l = ledger();
        let a = ask(&l, "2026-11-29", "What if I move to Denver?");
        assert!(a["answer"].as_str().unwrap().contains("to Denver"), "{}", a["answer"]);
        assert_eq!(a["open"]["view"], "moving");
        // "move" without a place falls through to the usual answers.
        assert_ne!(ask(&l, "2026-11-29", "move money to savings")["open"]["view"], "moving");
    }

    #[test]
    fn answers_split_questions() {
        let l = ledger();
        let a = ask(&l, "2026-11-29", "How do I set up 50/30/20?");
        assert_eq!(a["open"]["view"], "transfers", "{a}");
        assert!(a["answer"].as_str().unwrap().contains("50/30/20"), "{}", a["answer"]);
        assert_ne!(ask(&l, "2026-11-29", "How much did I spend on groceries?")["open"]["view"], "transfers");
    }

    #[test]
    fn answers_spending_questions() {
        let l = ledger();
        let a = ask(&l, "2026-11-29", "How much did I spend on eating out this month?");
        let t = a["answer"].as_str().unwrap();
        assert!(t.contains("**$60.00** on dining out this month") && t.contains("[[-**$20.00** more"), "{t}");
        let a = ask(&l, "2026-11-29", "what did I spend at chipotle last month");
        assert!(a["answer"].as_str().unwrap().contains("**$40.00** at Chipotle in October"), "{}", a["answer"]);
        let a = ask(&l, "2026-11-29", "gas in november?");
        assert!(a["answer"].as_str().unwrap().contains("**$25.00** on fuel"), "{}", a["answer"]);
        let a = ask(&l, "2026-11-29", "why is my spending up");
        assert!(a["table"]["rows"].as_array().unwrap().len() >= 2, "{a}");
        let a = ask(&l, "2026-11-29", "blorp");
        assert!(a["followups"].as_array().is_some_and(|f| !f.is_empty()));
    }
}
