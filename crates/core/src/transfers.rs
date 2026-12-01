//! Automate a budget split (50/30/20 and friends): how much goes where each payday, and
//! step-by-step guides for setting up the automatic transfers at common banks, apps and
//! payroll systems. Nothing here moves money; it only tells you what to set up.

use serde_json::{json, Value};

use crate::advice::{self, money};
use crate::econ;
use crate::ledger::Ledger;

/// Ready-made splits: id, needs %, wants %, save %, name, who it's for.
pub const PRESETS: &[(&str, u32, u32, u32, &str, &str)] = &[
    ("50_30_20", 50, 30, 20, "50/30/20", "The classic: half for needs, a little fun, a fifth saved."),
    ("60_20_20", 60, 20, 20, "60/20/20", "For high-rent cities where needs take more."),
    ("70_20_10", 70, 20, 10, "70/20/10", "A gentler start when money is tight."),
    ("40_30_30", 40, 30, 30, "40/30/30", "Saving hard for a house, FIRE or a big goal."),
    ("80_20", 80, 0, 20, "Pay yourself first", "Save 20% the day you're paid; spend the rest freely."),
];

/// How often you're paid: id, paychecks a year, name.
pub const PAY_FREQS: &[(&str, u32, &str)] =
    &[("weekly", 52, "Every week"), ("biweekly", 26, "Every two weeks"), ("semimonthly", 24, "Twice a month"), ("monthly", 12, "Once a month")];

/// A setup guide. Steps may use {save}, {wants}, {needs}, {save_pct}, {wants_pct} and {when},
/// which are filled in with your numbers.
pub struct Guide {
    pub id: &'static str,
    pub name: &'static str,
    /// payroll, bank or app
    pub kind: &'static str,
    pub url: &'static str,
    pub steps: &'static [&'static str],
    /// Something specific to this one that helps with a split, if any.
    pub tip: &'static str,
}

const PAYROLL_SPLIT: &str = "Splitting your paycheck at work is the most automatic option: the money never sits in checking, so there's nothing to forget.";

pub const GUIDES: &[Guide] = &[
    // --- Payroll: split the paycheck itself ---------------------------------------------
    Guide {
        id: "adp",
        name: "ADP (myADP)",
        kind: "payroll",
        url: "https://my.adp.com",
        steps: &[
            "Open the myADP app or my.adp.com and sign in.",
            "Go to **Pay**, then **Direct deposit** (sometimes under **Pay profile**).",
            "Add your savings account with its routing and account numbers.",
            "Choose a **percentage** and enter **{save_pct}%** (or a fixed **{save}** per paycheck).",
            "If you keep a separate spending account, add it the same way with **{wants_pct}%**.",
            "Leave your main checking account as the one that gets **the rest**, then save.",
        ],
        tip: PAYROLL_SPLIT,
    },
    Guide {
        id: "workday",
        name: "Workday",
        kind: "payroll",
        url: "https://www.workday.com",
        steps: &[
            "Sign in to Workday through your employer's link (or the Workday app).",
            "Search for **Payment Elections** and open it.",
            "Add your savings account under **Payment accounts** if it isn't there yet.",
            "Edit your payment election and split **Regular pay**: **{save_pct}%** (or **{save}**) to savings.",
            "Optionally send **{wants_pct}%** to a spending account. Keep the balance going to checking.",
            "Submit. The change usually applies from the next pay run.",
        ],
        tip: PAYROLL_SPLIT,
    },
    Guide {
        id: "gusto",
        name: "Gusto",
        kind: "payroll",
        url: "https://app.gusto.com",
        steps: &[
            "Sign in to Gusto (or the Gusto Wallet app).",
            "Open your profile and find **Payment method** (bank accounts for direct deposit).",
            "Choose to **split** your paycheck across accounts.",
            "Add your savings account with **{save_pct}%** or a fixed **{save}**.",
            "Keep checking as the account that gets the remainder, then save.",
        ],
        tip: PAYROLL_SPLIT,
    },
    Guide {
        id: "paychex",
        name: "Paychex Flex",
        kind: "payroll",
        url: "https://myapps.paychex.com",
        steps: &[
            "Sign in to Paychex Flex (app or web).",
            "Find **Direct deposit**, usually under **Pay** or your profile.",
            "Add your savings account and set **{save_pct}%** or **{save}** per paycheck.",
            "Add a spending account with **{wants_pct}%** if you use one.",
            "Make sure checking gets **the rest**, then submit.",
        ],
        tip: PAYROLL_SPLIT,
    },
    Guide {
        id: "payroll_form",
        name: "Any employer (direct deposit form)",
        kind: "payroll",
        url: "",
        steps: &[
            "Ask HR or payroll for a **direct deposit form** (many are in your HR portal).",
            "List your savings account first with **{save}** per paycheck (a fixed amount is easiest to read).",
            "List your spending account next with **{wants}** if you use one.",
            "List your checking account last as **remainder** or **balance of net pay**.",
            "Attach a voided check or your bank's direct deposit letter for each account and hand it in.",
        ],
        tip: PAYROLL_SPLIT,
    },
    // --- Banks ---------------------------------------------------------------------------
    Guide {
        id: "chase",
        name: "Chase",
        kind: "bank",
        url: "https://www.chase.com",
        steps: &[
            "Open the Chase app and tap **Pay & transfer**.",
            "Tap **Transfer** (add an outside account first with **Add external account** if your savings is at another bank).",
            "Pick **From**: your checking, **To**: your savings.",
            "Enter **{save}** and set **Frequency** to repeat **{when}**.",
            "Choose a start date the day after payday, then **Transfer**.",
            "Repeat for **{wants}** to a spending account if you keep one.",
        ],
        tip: "Chase also has Autosave, which can move money to Chase Savings on a schedule you pick.",
    },
    Guide {
        id: "bofa",
        name: "Bank of America",
        kind: "bank",
        url: "https://www.bankofamerica.com",
        steps: &[
            "Open the Bank of America app and tap **Pay & Transfer**.",
            "Choose **Between my accounts** (or **To/From other banks** for outside savings).",
            "Pick checking as **From** and savings as **To**.",
            "Enter **{save}** and set it to **repeat {when}**.",
            "Start it the day after payday and confirm.",
        ],
        tip: "Keep the Change rounds up debit card purchases and moves the difference to savings, a nice extra on top of your split.",
    },
    Guide {
        id: "wells",
        name: "Wells Fargo",
        kind: "bank",
        url: "https://www.wellsfargo.com",
        steps: &[
            "Open the Wells Fargo app and tap **Pay & Transfer**, then **Transfer**.",
            "Choose checking as **From** and savings as **To** (add an outside account under **Manage accounts** if needed).",
            "Enter **{save}**.",
            "Set **Frequency** to **{when}** and pick the day after payday.",
            "Review and submit.",
        ],
        tip: "",
    },
    Guide {
        id: "capitalone",
        name: "Capital One",
        kind: "bank",
        url: "https://www.capitalone.com",
        steps: &[
            "Open the Capital One app and tap **Move money**.",
            "Pick checking as the **From** account and your savings as **To**.",
            "Enter **{save}** and turn on a **recurring** transfer, **{when}**.",
            "Start the day after payday and confirm.",
        ],
        tip: "You can open several 360 Performance Savings accounts and nickname them (Emergency, Travel, House) to keep each goal separate.",
    },
    Guide {
        id: "citi",
        name: "Citi",
        kind: "bank",
        url: "https://www.citi.com",
        steps: &[
            "Open the Citi app and go to **Payments & Transfers**, then **Transfer money**.",
            "Pick checking as **From** and savings as **To** (link an outside bank first if needed).",
            "Enter **{save}** and choose to **repeat {when}**.",
            "Set the first date to the day after payday and confirm.",
        ],
        tip: "",
    },
    Guide {
        id: "usbank",
        name: "U.S. Bank",
        kind: "bank",
        url: "https://www.usbank.com",
        steps: &[
            "Open the U.S. Bank app and tap **Transfer & send**, then **Transfer funds**.",
            "Pick checking as **From** and savings as **To**.",
            "Enter **{save}** and set **Frequency** to **{when}**.",
            "Start the day after payday and submit.",
        ],
        tip: "",
    },
    Guide {
        id: "pnc",
        name: "PNC (Virtual Wallet)",
        kind: "bank",
        url: "https://www.pnc.com",
        steps: &[
            "Open the PNC app and go to **Transfers**.",
            "Move from **Spend** (checking) to **Growth** (savings): enter **{save}**.",
            "Set it to **repeat {when}**, starting the day after payday.",
            "Optionally set **{wants}** from Spend to **Reserve** to keep fun money apart.",
        ],
        tip: "Virtual Wallet's Spend, Reserve and Growth accounts line up neatly with needs, wants and savings.",
    },
    Guide {
        id: "truist",
        name: "Truist",
        kind: "bank",
        url: "https://www.truist.com",
        steps: &[
            "Open the Truist app and tap **Transfers**.",
            "Choose checking as **From** and savings as **To**.",
            "Enter **{save}**, set it to **repeat {when}** and start the day after payday.",
            "Review and submit.",
        ],
        tip: "",
    },
    Guide {
        id: "navyfed",
        name: "Navy Federal",
        kind: "bank",
        url: "https://www.navyfederal.org",
        steps: &[
            "Open the Navy Federal app and tap **Transfer**.",
            "Choose checking as **From** and savings as **To**.",
            "Enter **{save}** and make it a **recurring** transfer, **{when}**.",
            "Start the day after payday and submit.",
        ],
        tip: "If you're paid through military pay, an allotment can send part of each check straight to savings.",
    },
    Guide {
        id: "usaa",
        name: "USAA",
        kind: "bank",
        url: "https://www.usaa.com",
        steps: &[
            "Open the USAA app and tap **Transfer**.",
            "Choose checking as **From** and savings as **To**.",
            "Enter **{save}**, set it to **repeat {when}** and start the day after payday.",
            "Review and submit.",
        ],
        tip: "",
    },
    // --- Online banks and apps -----------------------------------------------------------
    Guide {
        id: "ally",
        name: "Ally",
        kind: "app",
        url: "https://www.ally.com",
        steps: &[
            "Open the Ally app and tap **Transfers**.",
            "Choose your checking (at Ally or linked from another bank) as **From** and Ally savings as **To**.",
            "Enter **{save}** and set **Frequency** to **{when}**.",
            "Start the day after payday and confirm.",
        ],
        tip: "Savings buckets let you split one Ally savings account into goals without opening more accounts.",
    },
    Guide {
        id: "discover",
        name: "Discover",
        kind: "app",
        url: "https://www.discover.com",
        steps: &[
            "Open the Discover app and go to **Transfer money**.",
            "Pick checking as **From** and Online Savings as **To**.",
            "Enter **{save}** and choose a **recurring** schedule, **{when}**.",
            "Start the day after payday and confirm.",
        ],
        tip: "",
    },
    Guide {
        id: "sofi",
        name: "SoFi",
        kind: "app",
        url: "https://www.sofi.com",
        steps: &[
            "Open the SoFi app and go to your **Savings**.",
            "Create a **Vault** for each goal (for example Emergency and Travel).",
            "From **Checking**, set up a recurring transfer of **{save}** to savings, **{when}**.",
            "Optionally turn on round-ups for a little extra.",
        ],
        tip: "Vaults keep goals apart inside one savings account.",
    },
    Guide {
        id: "marcus",
        name: "Marcus by Goldman Sachs",
        kind: "app",
        url: "https://www.marcus.com",
        steps: &[
            "Sign in to Marcus and link your checking account if you haven't.",
            "Open **Transfers** and choose to transfer **into** your Marcus savings.",
            "Enter **{save}** and set it to **repeat {when}**.",
            "Start the day after payday. Marcus pulls the money from your checking.",
        ],
        tip: "",
    },
    Guide {
        id: "amex",
        name: "American Express Savings",
        kind: "app",
        url: "https://www.americanexpress.com",
        steps: &[
            "Sign in to American Express and open your **High Yield Savings** account.",
            "Choose **Transfer** and make sure your checking account is linked.",
            "Enter **{save}**, set it to **recurring**, **{when}**, and start the day after payday.",
        ],
        tip: "",
    },
    Guide {
        id: "chime",
        name: "Chime",
        kind: "app",
        url: "https://www.chime.com",
        steps: &[
            "Open the Chime app and go to **Settings**, then **Savings**.",
            "Turn on **Save When I Get Paid** and choose **{save_pct}%** of each direct deposit.",
            "Turn on **Round Ups** too if you want a little extra.",
        ],
        tip: "Save When I Get Paid moves a percentage of each paycheck to savings automatically, which is exactly a split.",
    },
    Guide {
        id: "schwab",
        name: "Charles Schwab",
        kind: "app",
        url: "https://www.schwab.com",
        steps: &[
            "Open the Schwab app and tap **Move money**, then **Transfers**.",
            "Choose your bank as **From** and your Schwab account as **To**.",
            "Enter **{save}** and set it to **recurring**, **{when}**.",
            "Inside the account, set up automatic investing so the cash doesn't sit idle.",
        ],
        tip: "Good for the investing part of your savings (IRA or brokerage) once your emergency fund is full.",
    },
    Guide {
        id: "fidelity",
        name: "Fidelity",
        kind: "app",
        url: "https://www.fidelity.com",
        steps: &[
            "Open the Fidelity app and tap **Transfer**.",
            "Choose your bank as **From** and your Fidelity account (for example your IRA) as **To**.",
            "Enter **{save}** and set **Frequency** to **{when}**.",
            "Turn on **automatic investments** for the account so each deposit buys your fund.",
        ],
        tip: "Good for the investing part of your savings (IRA or brokerage) once your emergency fund is full.",
    },
    Guide {
        id: "vanguard",
        name: "Vanguard",
        kind: "app",
        url: "https://investor.vanguard.com",
        steps: &[
            "Sign in to Vanguard and open **Transfer money**.",
            "Choose **Automatic investing** (or a recurring transfer from your bank).",
            "Pick the account and fund, enter **{save}** and choose **{when}**.",
            "Start the day after payday and confirm.",
        ],
        tip: "Good for the investing part of your savings (IRA or brokerage) once your emergency fund is full.",
    },
    Guide {
        id: "other",
        name: "Any other bank or credit union",
        kind: "bank",
        url: "",
        steps: &[
            "Open your bank's app and look for **Transfer** (often under **Pay & transfer** or **Move money**).",
            "Link your savings account first if it's at a different bank.",
            "Transfer **{save}** from checking to savings.",
            "Look for **Frequency**, **Repeat** or **Recurring** and choose **{when}**.",
            "Start the day after payday so the money is there.",
            "Can't find it? Search the app for \"recurring transfer\" or ask the bank to set one up.",
        ],
        tip: "",
    },
];

/// The split you've chosen (`split` setting), or 50/30/20.
pub fn split_of(l: &Ledger) -> (u32, u32, u32) {
    let get = |k: &str| l.setting("split").and_then(|s| s.get(k).and_then(|v| v.as_u64())).map(|v| v as u32);
    match (get("needs"), get("wants"), get("save")) {
        (Some(n), Some(w), Some(s)) if n + w + s == 100 => (n, w, s),
        _ => (50, 30, 20),
    }
}

fn freq_of(id: &str) -> (&'static str, u32, &'static str) {
    PAY_FREQS.iter().find(|f| f.0 == id).copied().unwrap_or(PAY_FREQS[1])
}

/// Fill a step's placeholders.
fn fill(step: &str, vals: &[(&str, String)]) -> String {
    let mut s = step.to_string();
    for (k, v) in vals {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// Everything the Transfers screen shows. `v` may override `needs`/`wants`/`save`, `freq`
/// and `income` (monthly take-home in minor units).
pub fn plan(l: &Ledger, today: &str, v: &Value) -> Value {
    let (mut needs, mut wants, mut save) = split_of(l);
    if let (Some(n), Some(w), Some(s)) =
        (v.get("needs").and_then(|x| x.as_u64()), v.get("wants").and_then(|x| x.as_u64()), v.get("save").and_then(|x| x.as_u64()))
    {
        if n + w + s == 100 {
            (needs, wants, save) = (n as u32, w as u32, s as u32);
        }
    }
    let freq_id = v
        .get("freq")
        .and_then(|x| x.as_str())
        .map(str::to_string)
        .or_else(|| l.setting("pay_freq").and_then(|x| x.as_str().map(str::to_string)))
        .unwrap_or_else(|| "biweekly".into());
    let (freq_id, per_year, freq_name) = freq_of(&freq_id);

    // Take-home pay: what you told us, else what lands in your accounts, else the profile salary.
    let f = advice::flow(l, today);
    let p = econ::profile(l);
    let (income, source) = match v.get("income").and_then(|x| x.as_i64()).filter(|x| *x > 0) {
        Some(i) => (i, "entered"),
        None if f.income > 0 => (f.income, "deposits"),
        None if p.income > 0 => (econ::take_home(p.income, &p.filing, &p.state, p.children).monthly, "profile"),
        None => (0, "none"),
    };
    let per_pay = |pct: u32| (income as f64 * 12.0 / per_year as f64 * pct as f64 / 100.0 / 100.0).round() as i64 * 100;
    let monthly = |pct: u32| income * pct as i64 / 100;

    let buckets = vec![
        json!({"id": "needs", "pct": needs, "monthly": monthly(needs), "per_pay": per_pay(needs),
            "where": "Stays in checking for rent, bills, groceries and minimum debt payments."}),
        json!({"id": "wants", "pct": wants, "monthly": monthly(wants), "per_pay": per_pay(wants),
            "where": "Moves to a separate spending account or card, so fun money has a clear limit."}),
        json!({"id": "save", "pct": save, "monthly": monthly(save), "per_pay": per_pay(save),
            "where": "Moves to high-yield savings until you have 3 to 6 months of expenses, then to retirement and investing."}),
    ];

    let when = match freq_id {
        "weekly" => "every week",
        "biweekly" => "every two weeks",
        "semimonthly" => "twice a month",
        _ => "every month",
    };
    let vals = [
        ("save", money(per_pay(save))),
        ("wants", money(per_pay(wants))),
        ("needs", money(per_pay(needs))),
        ("save_pct", save.to_string()),
        ("wants_pct", wants.to_string()),
        ("when", when.to_string()),
    ];

    let mut transfers = vec![json!({"id": "save", "amount": per_pay(save), "from": "Checking", "to": "Savings", "when": when,
        "text": format!("Move **{}** from checking to savings {when}, the day after payday.", money(per_pay(save)))})];
    if wants > 0 {
        transfers.push(json!({"id": "wants", "amount": per_pay(wants), "from": "Checking", "to": "Spending account", "when": when,
            "text": format!("Move **{}** to a separate spending account {when}. Spend from that account or card only.", money(per_pay(wants)))}));
    }
    transfers.push(json!({"id": "needs", "amount": per_pay(needs), "from": "Checking", "to": "Bills", "when": when,
        "text": format!("Leave about **{}** in checking and put your bills on autopay from it.", money(per_pay(needs)))}));

    let now = if f.income > 0 {
        let pct = |x: i64| (x as f64 / f.income as f64 * 100.0).round() as i64;
        Some(json!({"needs": pct(f.needs), "wants": pct(f.wants), "save": pct(f.saved.max(0))}))
    } else {
        None
    };

    let done: Vec<Value> = l.setting("transfers_done").and_then(|x| x.as_array().cloned()).unwrap_or_default();
    let guides: Vec<Value> = GUIDES
        .iter()
        .map(|g| {
            json!({"id": g.id, "name": g.name, "kind": g.kind, "url": g.url, "tip": g.tip,
                "steps": g.steps.iter().map(|s| fill(s, &vals)).collect::<Vec<_>>()})
        })
        .collect();

    json!({
        "split": {"needs": needs, "wants": wants, "save": save},
        "presets": PRESETS.iter().map(|p| json!({"id": p.0, "needs": p.1, "wants": p.2, "save": p.3, "name": p.4, "about": p.5})).collect::<Vec<_>>(),
        "freq": freq_id,
        "freq_name": freq_name,
        "freqs": PAY_FREQS.iter().map(|f| json!({"id": f.0, "name": f.2})).collect::<Vec<_>>(),
        "paychecks": per_year,
        "income": income,
        "income_source": source,
        "buckets": buckets,
        "transfers": transfers,
        "done": done,
        "now": now,
        "bank": l.setting("transfer_bank").and_then(|x| x.as_str().map(str::to_string)).unwrap_or_default(),
        "guides": guides,
        "note": "Menus change from time to time. If a step doesn't match what you see, search the app for \"recurring transfer\".",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_income_per_paycheck_and_fills_guides() {
        let mut l = Ledger::new(1);
        l.set_setting(1, "split", json!({"needs": 60, "wants": 20, "save": 20}));
        let p = plan(&l, "2026-06-15", &json!({"income": 520_000, "freq": "biweekly"}));
        assert_eq!(p["split"]["needs"], 60);
        // $5,200 a month = $62,400 a year = $2,400 a paycheck; 20% = $480.
        assert_eq!(p["buckets"][2]["per_pay"], 48_000);
        assert_eq!(p["buckets"][0]["monthly"], 312_000);
        let chase = p["guides"].as_array().unwrap().iter().find(|g| g["id"] == "chase").unwrap();
        assert!(chase["steps"].as_array().unwrap().iter().any(|s| s.as_str().unwrap().contains("$480") && s.as_str().unwrap().contains("every two weeks")));
        assert!(!p.to_string().contains("{save"), "unfilled placeholder");
        // A bad split falls back to 50/30/20.
        let p = plan(&l, "2026-06-15", &json!({"income": 100_000, "needs": 90, "wants": 30, "save": 20}));
        assert_eq!(p["split"]["needs"], 60);
    }

    #[test]
    fn guide_ids_are_unique() {
        let mut ids: Vec<&str> = GUIDES.iter().map(|g| g.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), GUIDES.len());
    }
}
