//! The Home brief: a plain-language read of your money, the way a person would explain it.
//! Spending by category against a comparable period, the purchases behind the change,
//! what's still pending and where that leaves you, how net worth moved and why, and a
//! short list of dated things to do. Sentences carry `**bold**` around the numbers.

use crate::date;
use crate::ledger::Ledger;
use crate::model::*;
use crate::reports::{self, Spending, TxnView};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// "$1,234.56" (always positive; callers say "up" or "down").
pub fn cents(minor: i64) -> String {
    let m = minor.abs();
    let whole = (m / 100).to_string();
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("${out}.{:02}", m % 100)
}

/// "a" or "an" before a dollar amount read aloud ("an $83.88 charge", "an $11 fee").
pub fn article(amount: &str) -> &'static str {
    let digits: String = amount.trim_start_matches('$').chars().take_while(|c| c.is_ascii_digit() || *c == ',').collect();
    let lead = digits.split(',').next().unwrap_or("");
    if lead.starts_with('8') || lead == "11" || lead == "18" {
        "an"
    } else {
        "a"
    }
}

/// Mark a phrase as good or bad news; the apps color it (`[[+…]]` green, `[[-…]]` red).
pub fn good(s: &str) -> String {
    format!("[[+{s}]]")
}
pub fn bad(s: &str) -> String {
    format!("[[-{s}]]")
}
fn tone(s: String, is_good: bool) -> String {
    if is_good {
        good(&s)
    } else {
        bad(&s)
    }
}

fn ymd(d: &str) -> (i64, u32, u32) {
    date::parse(d).map(date::civil_from_days).unwrap_or((2000, 1, 1))
}

fn short_month(m: u32) -> &'static str {
    &MONTHS[(m.clamp(1, 12) - 1) as usize][..3]
}

/// "Dec 9" (with the year when it isn't this year).
pub fn day_label(d: &str, today: &str) -> String {
    let (y, m, dd) = ymd(d);
    if y == ymd(today).0 {
        format!("{} {dd}", short_month(m))
    } else {
        format!("{} {dd}, {y}", short_month(m))
    }
}

/// "October", "Oct 1–28", "Sep 30 – Oct 29", with the year when it isn't this year.
pub fn range_label(from: &str, to: &str, today: &str) -> String {
    let ((fy, fm, fd), (ty, tm, td)) = (ymd(from), ymd(to));
    let this_year = ymd(today).0;
    let year = |y: i64| if y == this_year { String::new() } else { format!(", {y}") };
    if fy == ty && fm == tm {
        if fd == 1 && td == date::days_in_month(ty, tm) {
            return format!("{}{}", MONTHS[(fm - 1) as usize], if fy == this_year { String::new() } else { format!(" {fy}") });
        }
        if fd == td {
            return format!("{} {fd}{}", short_month(fm), year(fy));
        }
        return format!("{} {fd}–{td}{}", short_month(fm), year(fy));
    }
    if fy == ty {
        return format!("{} {fd} – {} {td}{}", short_month(fm), short_month(tm), year(fy));
    }
    format!("{} {fd}, {fy} – {} {td}, {ty}", short_month(fm), short_month(tm))
}

/// What to call the current period in a sentence.
pub fn now_label(kind: &str, from: &str, to: &str, today: &str) -> String {
    match kind {
        "month" | "month_yoy" => format!("{} so far", MONTHS[(ymd(from).1 - 1) as usize]),
        "ytd" => format!("{} so far", ymd(from).0),
        "30d" => "the last 30 days".into(),
        "3m" => "the last 3 months".into(),
        _ => range_label(from, to, today),
    }
}

fn pct(now: i64, then: i64) -> Option<f64> {
    (then != 0).then(|| ((now - then) as f64 / then.abs() as f64 * 1000.0).round() / 10.0)
}

fn pct_text(p: f64) -> String {
    format!("{:.1}%", p.abs())
}

/// Categories you can choose to spend less on (not rent, taxes, insurance and the like).
pub fn optional_category(c: &str) -> bool {
    !matches!(
        c,
        "housing"
            | "taxes"
            | "income"
            | "transfers"
            | "utilities"
            | "insurance"
            | "health"
            | "childcare"
            | "education"
            | "fees"
            | "legal"
            | "government"
            | "debt"
    )
}

fn txn_json(t: &TxnView, names: &HashMap<String, String>, today: &str) -> Value {
    json!({
        "id": t.txn.id,
        "date": t.txn.date,
        "when": day_label(&t.txn.date, today),
        "vendor": t.vendor_name,
        "amount": -t.txn.amount,
        "category": t.category_final,
        "category_name": names.get(&t.category_final).cloned().unwrap_or_else(|| t.category_final.clone()),
        "pending": t.txn.pending,
    })
}

fn category_names(l: &Ledger) -> HashMap<String, String> {
    l.list::<Category>(CATEGORY).into_iter().map(|c| (c.id, c.name)).collect()
}

pub struct SpendingRead {
    pub json: Value,
    pub posted: Spending,
    pub pending: Spending,
    pub then: Spending,
    pub now_label: String,
    pub then_label: String,
    pub complete: bool,
}

/// The spending part of the brief for an arbitrary pair of ranges.
pub fn spending_read(l: &Ledger, today: &str, kind: &str, (af, at): (&str, &str), (bf, bt): (&str, &str)) -> SpendingRead {
    let names = category_names(l);
    let complete = crate::goals::first_txn_date(l).is_some_and(|d| d.as_str() <= bf);
    let posted = reports::spending_where(l, af, at, 100_000, &|t| !t.pending);
    let pending = reports::spending_where(l, af, at, 100_000, &|t| t.pending);
    let then = reports::spending(l, bf, bt, 100_000);
    let now_l = now_label(kind, af, at, today);
    let then_l = range_label(bf, bt, today);

    // Category table: this period, the comparable one, the change.
    let mut cats: BTreeMap<String, (String, String, i64, i64, i64)> = BTreeMap::new();
    for b in &posted.by_category {
        cats.entry(b.category.clone()).or_insert((b.name.clone(), b.color.clone(), 0, 0, 0)).2 = b.amount;
    }
    for b in &then.by_category {
        cats.entry(b.category.clone()).or_insert((b.name.clone(), b.color.clone(), 0, 0, 0)).3 = b.amount;
    }
    for b in &pending.by_category {
        cats.entry(b.category.clone()).or_insert((b.name.clone(), b.color.clone(), 0, 0, 0)).4 = b.amount;
    }
    let mut rows: Vec<(String, String, String, i64, i64, i64)> = cats.into_iter().map(|(id, (n, c, now, then, p))| (id, n, c, now, then, p)).collect();
    rows.sort_by(|a, b| b.3.cmp(&a.3).then(b.4.cmp(&a.4)));
    let categories: Vec<Value> = rows
        .iter()
        .map(|(id, n, c, now, then, p)| {
            json!({"category": id, "name": n, "color": c, "now": now, "then": then, "diff": now - then,
                   "pct": if complete { pct(*now, *then) } else { None }, "pending": p})
        })
        .collect();

    let (now, was) = (posted.spent, then.spent);
    let diff = now - was;
    let p = if complete { pct(now, was) } else { None };
    let headline = if now == 0 && was == 0 && pending.spent == 0 {
        format!("No spending yet in {now_l}.")
    } else {
        let change = match p {
            Some(x) if x.abs() < 1.0 => "about the same".to_string(),
            Some(x) => tone(format!("{} **{}**, or **{}**", if diff > 0 { "up" } else { "down" }, cents(diff), pct_text(x)), diff < 0),
            None if diff == 0 => "the same".to_string(),
            None => tone(format!("{} **{}**", if diff > 0 { "up" } else { "down" }, cents(diff)), diff < 0),
        };
        let mut s = format!("Posted spending for {now_l} is **{}**, versus **{}** during {then_l}, {change}.", cents(now), cents(was));
        if !complete {
            if let Some(first) = crate::goals::first_txn_date(l) {
                s.push_str(&format!(" Your history starts {}, so that comparison is partial.", day_label(&first, today)));
            }
        }
        s.push_str(" Transfers and card payments are left out.");
        s
    };

    // The purchases behind the change.
    let mut drivers: Vec<Value> = Vec::new();
    let mut why = String::new();
    if diff > 0 {
        let up: HashSet<&str> = rows.iter().filter(|r| r.3 > r.4).map(|r| r.0.as_str()).collect();
        let floor = (diff / 20).max(2_000);
        let picks: Vec<&TxnView> = posted.biggest.iter().filter(|t| up.contains(t.category_final.as_str()) && -t.txn.amount >= floor).take(3).collect();
        if picks.is_empty() {
            let mut ups: Vec<&(String, String, String, i64, i64, i64)> = rows.iter().filter(|r| r.3 > r.4).collect();
            ups.sort_by_key(|r| -(r.3 - r.4));
            let parts: Vec<String> = ups.iter().take(2).map(|r| format!("{} {}", r.1, bad(&format!("(+**{}**)", cents(r.3 - r.4))))).collect();
            if !parts.is_empty() {
                why = format!("The increase is spread out, mostly {}.", parts.join(" and "));
            }
        } else {
            let parts: Vec<String> = picks.iter().map(|t| format!("**{}** at {}", cents(t.txn.amount), t.vendor_name)).collect();
            why = format!("The increase is mainly {}.", join_and(&parts));
            drivers = picks.iter().map(|t| txn_json(t, &names, today)).collect();
        }
    } else if diff < 0 {
        let mut downs: Vec<&(String, String, String, i64, i64, i64)> = rows.iter().filter(|r| r.3 < r.4).collect();
        downs.sort_by_key(|r| r.3 - r.4);
        let parts: Vec<String> = downs.iter().take(2).map(|r| format!("{} {}", r.1, good(&format!("(−**{}**)", cents(r.4 - r.3))))).collect();
        if !parts.is_empty() {
            why = format!("Most of the drop is in {}.", parts.join(" and "));
            if let Some(top) = downs.first() {
                if let Some(t) = then.biggest.iter().find(|t| t.category_final == top.0 && -t.txn.amount >= 2_000) {
                    why.push_str(&format!(" Last time included **{}** at {}.", cents(t.txn.amount), t.vendor_name));
                    drivers.push(txn_json(t, &names, today));
                }
            }
        }
    }

    // Pending charges and where they'd leave you.
    let mut pending_text = String::new();
    let projected = now + pending.spent;
    if pending.spent > 0 {
        let top_cat = pending.by_category.first();
        let top_txn = pending.biggest.first();
        let mut bits: Vec<String> = Vec::new();
        if let Some(c) = top_cat.filter(|c| c.amount * 2 >= pending.spent && pending.by_category.len() > 1) {
            bits.push(format!("**{}** of {}", cents(c.amount), c.name));
        }
        if let Some(t) = top_txn.filter(|t| top_cat.is_none_or(|c| c.category != t.category_final || pending.by_category.len() == 1)) {
            let a = cents(t.txn.amount);
            bits.push(format!("{} **{a}** {} charge", article(&a), t.vendor_name));
        }
        pending_text = format!("Another **{}** is pending", cents(pending.spent));
        if let [only] = pending.biggest.as_slice() {
            pending_text = format!("Another **{}** charge from {} is pending", cents(only.txn.amount), only.vendor_name);
        } else if !bits.is_empty() {
            pending_text.push_str(&format!(", including {}", join_and(&bits)));
        }
        pending_text.push_str(&format!(". If everything clears, spending for {now_l} reaches about **{}**", cents(projected)));
        match (complete, pct(projected, was)) {
            (true, Some(x)) if x.abs() >= 1.0 => {
                pending_text.push_str(&format!(", {} {then_l}.", tone(format!("**{}** {}", pct_text(x), if x > 0.0 { "above" } else { "below" }), x < 0.0)));
            }
            _ => pending_text.push('.'),
        }
    }
    let pending_items: Vec<Value> = pending.biggest.iter().take(8).map(|t| txn_json(t, &names, today)).collect();

    let json = json!({
        "headline": headline,
        "why": why,
        "now": now,
        "then": was,
        "diff": diff,
        "pct": p,
        "now_label": now_l,
        "then_label": then_l,
        "now_range": range_label(af, at, today),
        "complete": complete,
        "categories": categories,
        "drivers": drivers,
        "pending": {"total": pending.spent, "count": pending.biggest.len(), "text": pending_text, "items": pending_items, "projected": projected,
                    "projected_pct": if complete { pct(projected, was) } else { None }},
    });
    SpendingRead { json, posted, pending, then, now_label: now_l, then_label: then_l, complete }
}

pub fn join_and(parts: &[String]) -> String {
    match parts.len() {
        0 => String::new(),
        1 => parts[0].clone(),
        2 => format!("{} and {}", parts[0], parts[1]),
        n => format!("{}, and {}", parts[..n - 1].join(", "), parts[n - 1]),
    }
}

fn group_of(kind: &str) -> &'static str {
    match kind {
        "checking" | "savings" | "cash" => "cash",
        "credit" => "cards",
        "investment" | "retirement" | "crypto" => "investments",
        "loan" | "mortgage" => "loans",
        _ => "property",
    }
}

/// How net worth moved over the last `days` days, account by account, and why.
pub fn net_worth_read(l: &Ledger, today: &str, days: i64) -> Value {
    let t0 = date::parse(today).unwrap_or(0);
    let since = date::format(t0 - days);
    let holdings = l.holdings_by_account();
    let mut moved: HashMap<String, i64> = HashMap::new();
    let mut pending_cards = 0i64;
    let accts: Vec<Account> = l.accounts().into_iter().filter(|a| !a.archived && !a.hidden).collect();
    let kinds: HashMap<String, String> = accts.iter().map(|a| (a.id.clone(), a.kind.clone())).collect();
    for t in l.list::<Txn>(TXN) {
        if t.date.as_str() > since.as_str() && t.date.as_str() <= today && !t.pending {
            *moved.entry(t.account.clone()).or_insert(0) += t.amount;
        }
        if t.pending && t.amount < 0 && kinds.get(&t.account).is_some_and(|k| k == "credit") {
            pending_cards += -t.amount;
        }
    }
    let mut accounts = Vec::new();
    let mut groups: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    let (mut net, mut change) = (0i64, 0i64);
    let (mut card_owed, mut card_limit) = (0i64, 0i64);
    for a in &accts {
        let rate = l.rate(&a.currency);
        let now = l.account_value(a, today, &holdings);
        let past = if a.is_estimated_asset() { l.account_value(a, &since, &holdings) } else { now - moved.get(&a.id).copied().unwrap_or(0) };
        let (now, past) = ((now as f64 * rate).round() as i64, (past as f64 * rate).round() as i64);
        let g = group_of(&a.kind);
        let e = groups.entry(g).or_insert((0, 0));
        e.0 += now;
        e.1 += now - past;
        net += now;
        change += now - past;
        let mut util = Value::Null;
        if a.kind == "credit" {
            card_owed += (-now).max(0);
            if a.credit_limit > 0 {
                card_limit += a.credit_limit;
                util = json!(((-now).max(0) as f64 / a.credit_limit as f64 * 1000.0).round() / 10.0);
            }
        }
        accounts.push(
            json!({"id": a.id, "name": a.name, "kind": a.kind, "subtype": crate::acct_types::effective(a).id, "group": g, "value": now, "change": now - past, "utilization": util, "limit": a.credit_limit}),
        );
    }
    let utilization = (card_limit > 0).then(|| (card_owed as f64 / card_limit as f64 * 1000.0).round() / 10.0);
    let span = if days == 7 { "a week ago".to_string() } else { format!("{days} days ago") };
    let mut headline = if change.abs() < 100 {
        format!("Net worth is **{}**, about the same as {span}.", signed(net))
    } else {
        format!(
            "Net worth is **{}**, {} from {span}.",
            signed(net),
            tone(format!("{} **{}**", if change > 0 { "up" } else { "down" }, cents(change)), change > 0)
        )
    };
    // Every group's change is good news when it raises net worth (c > 0).
    let phrase = |g: &str, c: i64| -> String {
        let a = format!("**{}**", cents(c));
        let p = match g {
            "cash" => format!("cash {} {a}", if c > 0 { "rising" } else { "falling" }),
            "cards" => format!("card balances {} {a}", if c < 0 { "rising" } else { "falling" }),
            "investments" => format!("investments {} {a}", if c > 0 { "gaining" } else { "losing" }),
            "loans" => format!("loan balances {} {a}", if c < 0 { "rising" } else { "falling" }),
            _ => format!("estimated property value {} {a}", if c > 0 { "rising" } else { "falling" }),
        };
        tone(p, c > 0)
    };
    let mut why = String::new();
    if change.abs() >= 100 {
        let mut gs: Vec<(&str, i64)> = groups.iter().map(|(g, (_, c))| (*g, *c)).filter(|(_, c)| *c != 0).collect();
        gs.sort_by_key(|(_, c)| -c.abs());
        let cash = groups.get("cash").map_or(0, |x| x.1);
        if let Some(&(top, tc)) = gs.first() {
            if top != "cash" && cash != 0 && cash.abs() * 4 < change.abs() {
                why = format!(
                    "Cash {} only {}; almost all of the {} came from {}.",
                    if cash > 0 { "rose" } else { "fell" },
                    tone(format!("**{}**", cents(cash)), cash > 0),
                    if change > 0 { "rise" } else { "drop" },
                    phrase(top, tc)
                );
            } else {
                why = format!("Most of it came from {}", phrase(top, tc));
                if let Some(&(g2, c2)) = gs.get(1).filter(|(_, c)| c.abs() * 10 >= change.abs()) {
                    why.push_str(&format!(", with {}", phrase(g2, c2)));
                }
                why.push('.');
            }
        }
    }
    if pending_cards > 0 {
        let p = format!(" Pending card charges of **{}** aren't in the balance yet.", cents(pending_cards));
        if why.is_empty() {
            headline.push_str(&p);
        } else {
            why.push_str(&p);
        }
    }
    let g = |k: &str| groups.get(k).map_or(json!({"value": 0, "change": 0}), |(v, c)| json!({"value": v, "change": c}));
    // What you own split by account type (cash, investments, retirement, property).
    let by = crate::reports::net_worth(l, today);
    json!({
        "net": net, "change": change, "days": days, "since": since,
        "headline": headline, "why": why,
        "accounts": accounts,
        "groups": {"cash": g("cash"), "cards": g("cards"), "investments": g("investments"), "loans": g("loans"), "property": g("property")},
        "card_owed": card_owed, "card_limit": card_limit, "utilization": utilization, "pending_cards": pending_cards,
        "by_type": by.by_type, "needs_type": by.needs_type,
    })
}

fn signed(m: i64) -> String {
    if m < 0 {
        format!("−{}", cents(m))
    } else {
        cents(m)
    }
}

/// The next date on or after `today` that falls on `day` of the month (clamped to short months).
pub fn next_due(today: &str, day: u32) -> String {
    let (y, m, d) = ymd(today);
    let this = day.min(date::days_in_month(y, m));
    if d <= this {
        return format!("{y:04}-{m:02}-{this:02}");
    }
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    format!("{ny:04}-{nm:02}-{:02}", day.min(date::days_in_month(ny, nm)))
}

/// Money sent out by transfer that never arrived in any account you track.
pub fn untracked_transfers(l: &Ledger, today: &str, days: i64) -> Vec<Txn> {
    let t0 = date::parse(today).unwrap_or(0);
    let since = date::format(t0 - days);
    let rules = l.rules();
    let txns = l.list::<Txn>(TXN);
    let has_card = l.accounts().iter().any(|a| a.kind == "credit");
    let mut out: Vec<Txn> = txns
        .iter()
        .filter(|t| t.date >= since && t.amount <= -10_000 && !t.pending)
        .filter(|t| l.category_of(t, &rules) == "transfers")
        .filter(|t| !(has_card && t.vendor == "card payment"))
        .filter(|t| {
            let d = date::parse(&t.date).unwrap_or(0);
            !txns.iter().any(|o| o.account != t.account && (o.amount + t.amount).abs() <= 100 && date::parse(&o.date).is_some_and(|od| (od - d).abs() <= 5))
        })
        .cloned()
        .collect();
    out.sort_by_key(|t| t.amount);
    out
}

fn tidy_payee(p: &str) -> String {
    let words: Vec<String> = p
        .split_whitespace()
        .filter(|w| !w.chars().any(|c| c.is_ascii_digit()) || w.len() <= 2)
        .map(|w| {
            let lw = w.to_lowercase();
            let mut c = lw.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect();
    words.join(" ")
}

/// Dated, concrete things to do, most urgent first.
pub fn actions(l: &Ledger, today: &str, sp: &SpendingRead, nw: &Value) -> Vec<Value> {
    let dismissed: HashSet<String> =
        l.setting("dismissed_tips").and_then(|v| serde_json::from_value::<Vec<String>>(v).ok()).unwrap_or_default().into_iter().collect();
    let t0 = date::parse(today).unwrap_or(0);
    let mut out: Vec<(u8, String, Value)> = Vec::new();
    let mut push = |prio: u8, due: &str, v: Value| {
        let id = v["id"].as_str().unwrap_or("").to_string();
        if !dismissed.contains(&id) {
            out.push((prio, due.to_string(), v));
        }
    };
    let accts: Vec<Account> = l.accounts().into_iter().filter(|a| !a.archived && !a.hidden).collect();

    // Card payments with a known due date.
    let mut first_due: Option<String> = None;
    let mut missing_due: Option<&Account> = None;
    for a in accts.iter().filter(|a| matches!(a.kind.as_str(), "credit" | "loan") && a.balance < 0) {
        if a.due_day == 0 {
            if a.kind == "credit" {
                missing_due.get_or_insert(a);
            }
            continue;
        }
        let due = next_due(today, a.due_day);
        let left = date::parse(&due).unwrap_or(t0) - t0;
        if first_due.as_ref().is_none_or(|d| due < *d) {
            first_due = Some(due.clone());
        }
        let owed = -a.balance;
        let min = if a.min_payment > 0 { a.min_payment } else { (owed / 100).max(2_500).min(owed) };
        let mut detail = if a.kind == "credit" {
            format!(
                "The minimum is **{}**. Paying the statement balance in full by the due date avoids purchase interest when you have a grace period; the card owes **{}** right now.",
                cents(min),
                cents(owed)
            )
        } else {
            format!("The payment is **{}**.", cents(min))
        };
        if a.apr > 0.0 && a.kind == "credit" {
            let monthly = (owed as f64 * a.apr / 1200.0).round() as i64;
            detail.push_str(&format!(" Carrying it at {}% APR costs about **{}** a month.", a.apr, cents(monthly)));
        }
        push(
            if left <= 10 { 1 } else { 2 },
            &due,
            json!({"id": format!("brief:pay:{}:{due}", a.id), "kind": "pay", "icon": "card",
                   "title": format!("Pay {} by {}", a.name, day_label(&due, today)),
                   "detail": detail, "due": due, "days": left, "amount": min, "view": "accounts"}),
        );
    }

    // Bills expected before the next card payment (or the next two weeks).
    let window = first_due.as_ref().and_then(|d| date::parse(d)).map(|d| d - t0).filter(|d| (3..=35).contains(d)).unwrap_or(14);
    let until = date::format(t0 + window);
    let up = crate::advice::upcoming(l, today, window);
    if !up.is_empty() {
        let total: i64 = up.iter().map(|r| r.amount).sum();
        let lead = up.iter().max_by_key(|r| r.amount).unwrap();
        let items: Vec<Value> = up.iter().map(|r| json!({"name": r.name, "amount": r.amount, "date": r.next, "when": day_label(&r.next, today)})).collect();
        push(
            2,
            &until,
            json!({"id": format!("brief:reserve:{until}"), "kind": "reserve", "icon": "calendar",
                   "title": format!("Keep {} for bills through {}", cents(total), day_label(&until, today)),
                   "detail": format!("{} expected {}, led by {} (**{}**) on {}.",
                        up.len(), if up.len() == 1 { "charge" } else { "charges" }, lead.name, cents(lead.amount), day_label(&lead.next, today)),
                   "due": until, "amount": total, "items": items, "view": "spending"}),
        );
    }

    // Pending charges on a card that's already carrying a lot, or in a month that's running high.
    let util = nw["utilization"].as_f64();
    if sp.pending.spent > 0 && (util.is_some_and(|u| u >= 30.0) || sp.posted.spent > sp.then.spent) {
        let mut detail = String::new();
        if let Some(c) = sp.pending.by_category.first() {
            let posted = sp.posted.by_category.iter().find(|b| b.category == c.category).map_or(0, |b| b.amount);
            detail = format!("{} would reach **{}** once it posts.", c.name, cents(posted + c.amount));
        }
        push(
            2,
            "",
            json!({"id": format!("brief:pending:{today}"), "kind": "pending", "icon": "clock",
                   "title": format!("Hold off on optional card spending until {} pending clears", cents(sp.pending.spent)),
                   "detail": detail, "amount": sp.pending.spent, "view": "transactions"}),
        );
    }

    // Subscriptions worth a second look.
    let rec = reports::recurring(l, today);
    let pending_vendors: HashMap<String, i64> = sp.pending.biggest.iter().map(|t| (t.txn.vendor.clone(), -t.txn.amount)).collect();
    let mut subs: Vec<&reports::Recurring> = rec
        .iter()
        .filter(|r| matches!(r.category.as_str(), "subscriptions" | "entertainment" | "shopping" | "personal" | "other" | "education"))
        .filter(|r| r.yearly >= 12_000)
        .collect();
    subs.sort_by_key(|r| (!pending_vendors.contains_key(&r.vendor), -r.yearly));
    if !subs.is_empty() {
        let top: Vec<&&reports::Recurring> = subs.iter().take(2).collect();
        let names: Vec<String> = top.iter().map(|r| r.name.clone()).collect();
        let parts: Vec<String> = top
            .iter()
            .map(|r| match pending_vendors.get(&r.vendor) {
                Some(p) => format!("{} has **{}** pending", r.name, cents(*p)),
                None => format!("{} costs **{}** {} (**{}** a year)", r.name, cents(r.amount), every(r.every_days), cents(r.yearly)),
            })
            .collect();
        let id = format!("brief:subs:{}", top.iter().map(|r| r.vendor.as_str()).collect::<Vec<_>>().join("+"));
        push(
            3,
            "",
            json!({"id": id, "kind": "subs", "icon": "repeat",
                   "title": format!("Make sure {} {} still worth it", join_and(&names), if names.len() == 1 { "is" } else { "are" }),
                   "detail": format!("{}.", join_and(&parts)), "amount": top.iter().map(|r| r.yearly).sum::<i64>(), "view": "spending"}),
        );
    }

    // Card utilization.
    if let Some(u) = util.filter(|u| *u >= 30.0) {
        let limit = nw["card_limit"].as_i64().unwrap_or(0);
        let owed = nw["card_owed"].as_i64().unwrap_or(0);
        let target = limit * 3 / 10;
        push(
            2,
            "",
            json!({"id": format!("brief:util:{}", (u / 10.0).floor()), "kind": "util", "icon": "card",
                   "title": "Bring card use under 30%",
                   "detail": format!("You're using **{:.1}%** of your **{}** limit. Paying it down by **{}** (to **{}** or less) tends to help your credit score.",
                        u, cents(limit), cents(owed - target), cents(target)),
                   "amount": owed - target, "view": "accounts"}),
        );
    }

    // Money that left by transfer and isn't in any account here.
    if let Some(t) = untracked_transfers(l, today, 45).first() {
        let net = nw["net"].as_i64().unwrap_or(0);
        push(
            2,
            "",
            json!({"id": format!("brief:untracked:{}", t.id), "kind": "untracked", "icon": "plus",
                   "title": format!("Add the account that received {} on {}", cents(t.amount), day_label(&t.date, today)),
                   "detail": format!("\"{}\" left your accounts and doesn't show up in any account here. If it's still your money, add that account so it counts; net worth would be about **{}**.",
                        tidy_payee(&t.payee), signed(net - t.amount)),
                   "amount": -t.amount, "view": "accounts"}),
        );
    }

    // The category that grew the most, if there's no limit on it yet.
    let budgets: HashSet<String> = l.list::<Budget>(BUDGET).into_iter().map(|b| b.category).collect();
    if sp.complete {
        let mut grew: Vec<(String, String, i64, i64)> = Vec::new();
        for c in &sp.posted.by_category {
            let then = sp.then.by_category.iter().find(|b| b.category == c.category).map_or(0, |b| b.amount);
            let diff = c.amount - then;
            if optional_category(&c.category) && diff >= (then * 15 / 100).max(3_000) && !budgets.contains(&c.category) {
                grew.push((c.category.clone(), c.name.clone(), diff, then));
            }
        }
        grew.sort_by_key(|g| -g.2);
        if let Some((cat, name, diff, then)) = grew.first() {
            let usual = usual_month(l, today, cat).max(*then);
            if usual > 0 {
                push(
                    3,
                    "",
                    json!({"id": format!("brief:limit:{cat}:{}", date::month_of(today)), "kind": "limit", "icon": "target",
                       "title": format!("Set a monthly limit for {name}"),
                       "detail": format!("It's up **{}** compared with {}. A limit of **{}**, about a usual month, keeps it in view.", cents(*diff), sp.then_label, cents(usual)),
                       "category": cat, "amount": usual, "view": "budgets"}),
                );
            }
        }
    }

    // A budget that's already over.
    if let Some(b) = reports::budgets(l, date::month_of(today), today).into_iter().filter(|b| b.over).max_by_key(|b| -b.remaining) {
        push(
            2,
            "",
            json!({"id": format!("brief:over:{}:{}", b.category, date::month_of(today)), "kind": "over", "icon": "warn",
                   "title": format!("{} is over budget by {}", b.name, cents(-b.remaining)),
                   "detail": format!("You've spent **{}** of a **{}** limit this month.", cents(b.spent), cents(b.limit + b.carried)),
                   "category": b.category, "view": "budgets"}),
        );
    }

    if let Some(a) = missing_due {
        push(
            3,
            "",
            json!({"id": format!("brief:dueday:{}", a.id), "kind": "dueday", "icon": "calendar",
                   "title": format!("Add {}'s payment due date", a.name),
                   "detail": "With it, Home tells you what to pay and when, and sets aside money for bills before then.",
                   "account": a.id, "view": "accounts"}),
        );
    }

    out.sort_by(|a, b| {
        a.0.cmp(&b.0).then_with(|| match (a.1.is_empty(), b.1.is_empty()) {
            (false, false) => a.1.cmp(&b.1),
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => std::cmp::Ordering::Equal,
        })
    });
    out.into_iter().map(|(_, _, v)| v).collect()
}

fn every(days: i64) -> &'static str {
    match days {
        7 => "a week",
        14 => "every two weeks",
        91 => "a quarter",
        365 => "a year",
        _ => "a month",
    }
}

/// Median of the last three full months for a category.
fn usual_month(l: &Ledger, today: &str, category: &str) -> i64 {
    let first = format!("{}-01", date::month_of(today));
    let mut v: Vec<i64> = (1..=3)
        .map(|i| {
            let f = date::add_months(&first, -i);
            let t = date::format(date::parse(&date::add_months(&f, 1)).unwrap_or(0) - 1);
            reports::spending(l, &f, &t, 0).by_category.iter().find(|b| b.category == category).map_or(0, |b| b.amount)
        })
        .collect();
    v.sort_unstable();
    (v[1] + 99) / 100 * 100
}

/// Questions worth asking about this data, for the Ask box.
pub fn questions(sp: &SpendingRead) -> Vec<String> {
    let mut q = vec![if sp.posted.spent >= sp.then.spent { "Why is my spending up?" } else { "Why is my spending down?" }.to_string()];
    if sp.pending.spent > 0 {
        q.push("What's pending?".into());
    }
    q.push("What bills are coming up?".into());
    if let Some(c) = sp.posted.by_category.first() {
        q.push(format!("How much did I spend on {} last month?", c.name.to_lowercase()));
    }
    q.push("What are my subscriptions?".into());
    q.push("Where did my money go this week?".into());
    q
}

pub fn brief(l: &Ledger, today: &str, kind: &str) -> Value {
    let ((af, at), (bf, bt), label) = crate::goals::period(kind, today);
    let sp = spending_read(l, today, kind, (&af, &at), (&bf, &bt));
    let nw = net_worth_read(l, today, 7);
    let actions = actions(l, today, &sp, &nw);
    json!({
        "kind": kind,
        "label": label,
        "today": today,
        "now": {"from": af, "to": at},
        "then": {"from": bf, "to": bt},
        "spending": sp.json,
        "net_worth": nw,
        "actions": actions,
        "questions": questions(&sp),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Imported;

    fn row(d: &str, amt: i64, p: &str) -> Imported {
        Imported { date: d.into(), amount: amt, payee: p.into(), memo: String::new(), external_id: format!("{d}{amt}{p}") }
    }

    fn ledger() -> Ledger {
        let mut l = Ledger::with_defaults(1, 0);
        let checking =
            Account { id: "chk".into(), name: "Checking".into(), kind: "checking".into(), currency: "USD".into(), balance: 200_000, ..Default::default() };
        let card = Account {
            id: "card".into(),
            name: "Card".into(),
            kind: "credit".into(),
            currency: "USD".into(),
            balance: -300_000,
            credit_limit: 750_000,
            min_payment: 3_500,
            due_day: 9,
            apr: 24.0,
            ..Default::default()
        };
        l.put(0, ACCOUNT, "chk", &checking);
        l.put(0, ACCOUNT, "card", &card);
        let mut rows = vec![];
        for m in ["2026-08", "2026-09", "2026-10", "2026-11"] {
            rows.push(row(&format!("{m}-03"), -1_500, "NETFLIX.COM"));
            rows.push(row(&format!("{m}-05"), -6_000, "TRADER JOE'S #552"));
            rows.push(row(&format!("{m}-10"), -4_000, "CHIPOTLE 2231"));
        }
        rows.push(row("2026-10-12", -30_000, "TICKETMASTER"));
        rows.push(row("2026-11-14", -92_529, "FIRESTONE AUTO CARE 0042"));
        rows.push(row("2026-11-27", -8_388, "PROTON AG"));
        l.import(0, "card", &rows);
        l.import(0, "chk", &[row("2026-11-25", -400_000, "ONLINE TRANSFER TO AXOS XXXX1234")]);
        let pend: Vec<Txn> = l.list::<Txn>(TXN).into_iter().filter(|t| t.date == "2026-11-27").collect();
        for mut t in pend {
            t.pending = true;
            l.put(0, TXN, &t.id.clone(), &t);
        }
        l
    }

    #[test]
    fn labels_read_like_a_person_wrote_them() {
        assert_eq!(cents(352317), "$3,523.17");
        assert_eq!(cents(-1649), "$16.49");
        assert_eq!(article("$83.88"), "an");
        assert_eq!(article("$11.00"), "an");
        assert_eq!(article("$1,100.00"), "a");
        assert_eq!(range_label("2026-10-01", "2026-10-28", "2026-11-29"), "Oct 1–28");
        assert_eq!(range_label("2026-10-01", "2026-10-31", "2026-11-29"), "October");
        assert_eq!(range_label("2026-09-30", "2026-10-29", "2026-11-29"), "Sep 30 – Oct 29");
        assert_eq!(range_label("2025-11-01", "2025-11-28", "2026-11-29"), "Nov 1–28, 2025");
        assert_eq!(next_due("2026-11-29", 9), "2026-12-09");
        assert_eq!(next_due("2026-02-03", 31), "2026-02-28");
        assert_eq!(join_and(&["a".into(), "b".into(), "c".into()]), "a, b, and c");
    }

    #[test]
    fn brief_explains_the_month() {
        let l = ledger();
        let b = brief(&l, "2026-11-29", "month");
        let s = &b["spending"];
        // Posted November: 1,500 + 6,000 + 4,000 + 92,529; Oct 1-29: 1,500 + 6,000 + 4,000 + 30,000.
        assert_eq!(s["now"], 104_029);
        assert_eq!(s["then"], 41_500);
        let h = s["headline"].as_str().unwrap();
        assert!(h.contains("**$1,040.29**") && h.contains("Oct 1–29") && h.contains("[[-up **$625.29**"), "{h}");
        assert!(s["why"].as_str().unwrap().contains("**$925.29** at Firestone"), "{}", s["why"]);
        assert_eq!(s["pending"]["total"], 8_388);
        assert!(s["pending"]["text"].as_str().unwrap().contains("Another **$83.88** charge from Proton"), "{}", s["pending"]["text"]);
        assert_eq!(s["pending"]["projected"], 104_029 + 8_388);

        let nw = &b["net_worth"];
        assert_eq!(nw["utilization"], 40.0);
        // The transfer and the card charges in the last week.
        assert_eq!(nw["change"], -400_000);

        let kinds: Vec<&str> = b["actions"].as_array().unwrap().iter().map(|a| a["kind"].as_str().unwrap()).collect();
        assert_eq!(kinds[0], "pay", "{kinds:?}");
        assert!(kinds.contains(&"untracked") && kinds.contains(&"util") && kinds.contains(&"pending"), "{kinds:?}");
        let pay = &b["actions"][0];
        assert_eq!(pay["due"], "2026-12-09");
        assert!(pay["title"].as_str().unwrap().contains("Dec 9"));
    }

    #[test]
    fn dismissed_actions_stay_gone() {
        let mut l = ledger();
        let b = brief(&l, "2026-11-29", "month");
        let id = b["actions"][0]["id"].as_str().unwrap().to_string();
        l.set_setting(0, "dismissed_tips", json!([id.clone()]));
        let b = brief(&l, "2026-11-29", "month");
        assert!(b["actions"].as_array().unwrap().iter().all(|a| a["id"] != id.as_str()));
    }
}

#[cfg(test)]
mod sample {
    #[test]
    fn sample_data_has_a_story() {
        let l = crate::decoy::generate(1, 1_796_000_000_000, 7, crate::decoy::Profile::Modest);
        let today = crate::date::from_unix_ms(1_796_000_000_000);
        let b = super::brief(&l, &today, "month");
        assert!(!b["actions"].as_array().unwrap().is_empty());
    }
}
