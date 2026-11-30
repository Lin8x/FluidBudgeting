//! Research-backed ways to spend less on your biggest costs, matched to your income,
//! household and state. When a cost can't really be cut (food on a tight income, say),
//! the tips point to programs that pay for part of it instead.
//!
//! Sources are linked on every tip. Benchmarks:
//! - Food: USDA Thrifty Food Plan, June 2026 (adult man $318.50, woman $253.40, family of
//!   four $1,023.20 a month). Moderate plans run about 1.6x thrifty.
//! - Car insurance: Florida full coverage averages about $2,726 a year vs $1,680
//!   nationally (The Zebra).

use crate::benefits::poverty_line;
use crate::econ::Profile;
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct Tip {
    pub id: &'static str,
    pub category: &'static str,
    pub title: String,
    pub detail: String,
    pub url: &'static str,
    /// Estimated yearly savings in minor units, 0 when unknown.
    pub saves: i64,
    /// "program" (someone else pays part), "habit" or "switch".
    pub kind: &'static str,
}

/// What we know about one spending category this month.
pub struct Spend<'a> {
    pub category: &'a str,
    /// Average monthly amount, minor units.
    pub monthly: i64,
    /// Share of all spending, percent.
    pub share: f64,
}

/// Monthly food-at-home benchmark (Thrifty plan) for the household, minor units.
pub fn thrifty_food(p: &Profile) -> i64 {
    let adults = p.household.saturating_sub(p.children).max(1) as i64;
    let kids = p.children as i64;
    // Average of the adult man and woman figures; children average ~$230.
    let per_adult = (31_850 + 25_340) / 2;
    let base = adults * per_adult + kids * 23_000;
    // Smaller households pay more per person (USDA adjustment: +20% for 1, +10% for 2).
    match p.household {
        0 | 1 => base * 120 / 100,
        2 => base * 110 / 100,
        3 => base * 105 / 100,
        _ => base,
    }
}

pub fn tips(p: &Profile, gross_yearly: i64, spend: &[Spend], flags: &[&str]) -> Vec<Tip> {
    let fpl = if gross_yearly > 0 { gross_yearly as f64 / 100.0 / poverty_line(p.household.max(1)) * 100.0 } else { 999.0 };
    let low = fpl <= 200.0;
    let fl = p.state == "FL";
    let get = |c: &str| spend.iter().find(|s| s.category == c);
    let has = |f: &str| flags.contains(&f);
    let mut out: Vec<Tip> = Vec::new();
    let mut add = |id, category, title: String, detail: String, url, saves, kind| out.push(Tip { id, category, title, detail, url, saves, kind });

    // --- Food ------------------------------------------------------------------------------
    let thrifty = thrifty_food(p);
    if let Some(g) = get("groceries") {
        if low {
            add(
                "food_snap",
                "groceries",
                "Let SNAP cover part of your groceries".into(),
                format!(
                    "At your income, cutting food further isn't realistic, and you don't have to. SNAP adds money to an EBT card each month (up to about $300 for one person, more for families). {}",
                    if fl { "Apply online through Florida ACCESS; it takes about 30 minutes." } else { "Apply through your state's SNAP office." }
                ),
                if fl { "https://www.myflorida.com/accessflorida/" } else { "https://www.fns.usda.gov/snap/state-directory" },
                if p.household <= 1 { 200_000 } else { 400_000 },
                "program",
            );
            add(
                "food_double",
                "groceries",
                "Double your SNAP at farmers markets".into(),
                if fl {
                    "Fresh Access Bucks matches SNAP dollar for dollar on Florida-grown produce at participating markets and stores.".into()
                } else {
                    "Many markets match SNAP spending on fruits and vegetables (GusNIP programs).".into()
                },
                if fl {
                    "https://feedingflorida.org/fresh-access-bucks"
                } else {
                    "https://www.nifa.usda.gov/grants/programs/gus-schanberg-nutrition-incentive-program"
                },
                30_000,
                "program",
            );
            add(
                "food_banks",
                "groceries",
                "Use a food bank or pantry".into(),
                "Pantries give free groceries with no paperwork at many locations. Feeding America's finder lists the ones near you.".into(),
                "https://www.feedingamerica.org/find-your-local-foodbank",
                60_000,
                "program",
            );
            if p.children > 0 {
                add("food_school", "groceries", "Free school meals and summer EBT".into(), "School breakfast and lunch can be free at your income, and SUN Bucks adds $120 per child for groceries in the summer where your state takes part.".into(), "https://www.fns.usda.gov/summer/sunbucks", 120_000 * p.children as i64, "program");
            }
        }
        if g.monthly > thrifty * 17 / 10 {
            let over = g.monthly - thrifty * 14 / 10;
            add(
                "food_store_brand",
                "groceries",
                format!("Groceries run {:.0}% above the USDA moderate plan for your household", (g.monthly as f64 / (thrifty as f64 * 1.6) - 1.0).max(0.0) * 100.0),
                "Store brands are often 20–30% cheaper for the same product. Plan meals around the weekly sale flyer, and shop discount grocers (Aldi, Lidl) for staples.".into(),
                "https://www.fns.usda.gov/cnpp/usda-food-plans",
                over * 12,
                "habit",
            );
        }
        if fl && g.monthly > 30_000 {
            add(
                "food_bogo",
                "groceries",
                "Stack Publix BOGO deals with digital coupons".into(),
                "Publix runs buy-one-get-one deals weekly; stocking up on non-perishables when they're BOGO cuts those items' cost in half.".into(),
                "https://www.publix.com/savings/weekly-ad",
                30_000,
                "habit",
            );
        }
    }
    if let Some(d) = get("dining") {
        let groceries = get("groceries").map_or(0, |g| g.monthly);
        if d.monthly > groceries && d.monthly > 20_000 {
            add(
                "dining_vs_groceries",
                "dining",
                "You spend more eating out than on groceries".into(),
                "A restaurant meal costs about 3–5 times the same meal cooked at home. Swapping two takeout dinners a week for home cooking usually saves $100–200 a month.".into(),
                "https://www.bls.gov/cpi/factsheets/food-away-from-home.htm",
                (d.monthly / 3) * 12,
                "habit",
            );
        }
        if d.monthly > 15_000 {
            add(
                "dining_delivery",
                "dining",
                "Skip delivery apps' markups".into(),
                "Menu prices on delivery apps are often 15–30% higher than in-store, before fees and tip. Order pickup directly from the restaurant.".into(),
                "https://www.consumerreports.org/money/food-delivery/",
                d.monthly / 5 * 12,
                "habit",
            );
        }
    }
    if let Some(c) = get("coffee") {
        if c.monthly > 6_000 {
            add(
                "coffee_home",
                "coffee",
                "Make most coffee at home".into(),
                format!("Coffee shops cost you about {} a month. Brewing at home costs well under a dollar a cup.", crate::advice_money(c.monthly)),
                "https://www.bls.gov/cpi/",
                c.monthly * 7 / 10 * 12,
                "habit",
            );
        }
    }

    // --- Housing -------------------------------------------------------------------------------
    if let Some(h) = get("housing") {
        let gm = gross_yearly / 12;
        if gm > 0 && h.monthly * 100 > gm * 30 {
            if low && !p.homeowner {
                add("housing_hcv", "housing", "Apply for rent help (Housing Choice Voucher)".into(), "Vouchers cap your rent near 30% of income. Waitlists are long, so get on them now; your local housing authority also knows about emergency rental help.".into(), "https://www.hud.gov/helping-americans/housing-choice-vouchers-tenants", 0, "program");
            }
            if !p.homeowner {
                add("housing_negotiate", "housing", "Negotiate before your lease renews".into(), "Ask for a renewal at the same rent, or a longer lease for a lower rate. Landlords often prefer that to a vacancy and turnover costs. A roommate halves rent outright.".into(), "https://www.consumerfinance.gov/consumer-tools/", h.monthly / 20 * 12, "habit");
            } else {
                add("housing_refi", "housing", "Check your mortgage rate and escrow".into(), "If your rate is a point or more above today's, a refinance can pay off. Also check your escrow: an over-estimated tax or insurance bill raises your payment.".into(), "https://www.consumerfinance.gov/owning-a-home/", 0, "switch");
            }
        }
        if fl && p.homeowner && !has("homestead") {
            add("housing_homestead", "housing", "File Florida's homestead exemption".into(), "Up to $50,000 off your home's assessed value, and Save Our Homes caps yearly assessment increases at 3%. File with your county property appraiser by March 1.".into(), "https://floridarevenue.com/property/Pages/Taxpayers_Exemptions.aspx", 75_000, "program");
        }
        if fl && p.homeowner {
            add("housing_mysafe", "housing", "Get a wind mitigation inspection".into(), "Florida insurers must give discounts for hurricane-resistant features. A wind mitigation inspection (about $100) often cuts homeowners premiums by hundreds a year.".into(), "https://www.floir.com/consumers/homeowners-insurance", 50_000, "switch");
        }
    }

    // --- Utilities, phone, internet -------------------------------------------------------------
    if let Some(u) = get("utilities") {
        if low {
            add("util_liheap", "utilities", if fl { "Get help with power bills (Florida LIHEAP)".into() } else { "Get help with power bills (LIHEAP)".into() }, "Pays part of your electric bill once a year, with extra crisis help if you get a shutoff notice. Apply through your local community action agency.".into(), if fl { "https://floridajobs.org/community-planning-and-development/community-services/low-income-home-energy-assistance-program" } else { "https://www.acf.hhs.gov/ocs/low-income-home-energy-assistance-program-liheap" }, 60_000, "program");
            add("util_lifeline", "utilities", "Cut phone or internet with Lifeline".into(), "$9.25 a month off phone or internet at your income, or if you're on SNAP or Medicaid. Internet providers also have low-income plans from about $10–30 a month.".into(), "https://www.lifelinesupport.org/", 11_100, "program");
        }
        if u.monthly > 25_000 {
            add(
                "util_ac",
                "utilities",
                if fl { "Set the AC to 78°F when you're home".into() } else { "Tune your thermostat".into() },
                "The Department of Energy suggests 78°F in summer when home and higher when away; each degree saves about 3% on cooling. A smart thermostat does it automatically.".into(),
                "https://www.energy.gov/energysaver/programmable-thermostats",
                u.monthly / 10 * 12,
                "habit",
            );
            add(
                "util_audit",
                "utilities",
                "Get a free home energy check".into(),
                if fl {
                    "FPL, Duke Energy and TECO offer free online or in-home energy surveys with rebates for insulation and AC tune-ups.".into()
                } else {
                    "Most utilities offer free energy audits and rebates.".into()
                },
                if fl { "https://www.fpl.com/save.html" } else { "https://www.energystar.gov/" },
                u.monthly / 12 * 12,
                "switch",
            );
        }
        if u.monthly > 15_000 {
            add(
                "util_phone_plan",
                "utilities",
                "Switch to a prepaid phone plan on the same network".into(),
                "Prepaid carriers run on the big three networks for about $15–30 a line, versus $60–90 on postpaid plans.".into(),
                "https://www.fcc.gov/consumers/guides/",
                40_000,
                "switch",
            );
        }
    }

    // --- Transport and car insurance ----------------------------------------------------------
    if let Some(ins) = get("insurance") {
        if ins.monthly > 15_000 {
            add(
                "ins_shop",
                "insurance",
                if fl { "Shop your car insurance: Florida pays about 60% above average".into() } else { "Shop your car insurance every year".into() },
                "Get three quotes at each renewal, raise your deductible to $1,000 if you have the savings, bundle home or renters, and ask about safe-driver (telematics) discounts.".into(),
                if fl { "https://www.floir.com/consumers/auto-insurance" } else { "https://content.naic.org/consumer/auto-insurance.htm" },
                ins.monthly * 15 / 100 * 12,
                "switch",
            );
        }
    }
    if let Some(f) = get("fuel") {
        if f.monthly > 15_000 {
            add("fuel_apps", "fuel", "Pay less per gallon".into(), "Gas prices can vary 30–50 cents a gallon within a few miles. Warehouse-club stations and price apps find the cheap ones; paying cash or with a gas rewards card saves more.".into(), "https://www.fueleconomy.gov/feg/gasprices/", f.monthly / 10 * 12, "habit");
        }
    }
    if let Some(t) = get("transport") {
        if fl && t.monthly > 5_000 {
            add(
                "toll_sunpass",
                "transport",
                "Use a SunPass transponder for tolls".into(),
                "Toll-By-Plate costs more per toll and adds an invoice fee; a SunPass Mini sticker is about $5 and pays the lowest rate.".into(),
                "https://www.sunpass.com/",
                12_000,
                "switch",
            );
        }
        if low {
            add(
                "transit_reduced",
                "transport",
                "Ask about reduced transit fares".into(),
                "Most transit agencies cut fares by half or more for people on SNAP or Medicaid, seniors and people with disabilities.".into(),
                "https://www.transit.dot.gov/",
                30_000,
                "program",
            );
        }
    }

    // --- Health ---------------------------------------------------------------------------
    if let Some(h) = get("health") {
        if h.monthly > 10_000 {
            add("health_rx", "health", "Pay less for prescriptions".into(), "Ask for generics, compare cash prices with discount cards, and check Mark Cuban Cost Plus Drugs. Cash prices are sometimes lower than your copay.".into(), "https://costplusdrugs.com/", h.monthly / 5 * 12, "switch");
        }
        if low {
            add(
                "health_clinics",
                "health",
                "Use a community health center".into(),
                "Federally funded health centers charge on a sliding scale by income, including dental and mental health.".into(),
                "https://findahealthcenter.hrsa.gov/",
                0,
                "program",
            );
        }
        if !p.has_health_insurance {
            add(
                "health_aca",
                "health",
                "Price a Marketplace plan".into(),
                "Premium tax credits can bring a plan's cost way down, and preventive care is free on every plan.".into(),
                "https://www.healthcare.gov/",
                0,
                "program",
            );
        }
    }

    // --- Kids, school, pets, subscriptions, fees ----------------------------------------------
    if p.children > 0 && fl {
        add(
            "vpk",
            "education",
            "Free pre-K for 4-year-olds (Florida VPK)".into(),
            "Every Florida 4-year-old can attend Voluntary Prekindergarten for free, at any income.".into(),
            "https://www.floridaearlylearning.com/vpk",
            0,
            "program",
        );
        if low {
            add(
                "school_readiness",
                "education",
                "Child care help (School Readiness)".into(),
                "Pays much of child care for working families with lower incomes.".into(),
                "https://www.floridaearlylearning.com/school-readiness",
                0,
                "program",
            );
        }
    }
    if let Some(s) = get("subscriptions") {
        if s.monthly > 5_000 {
            add("subs_rotate", "subscriptions", "Rotate streaming services".into(), "Keep one or two at a time and switch monthly; you'll watch the same shows for half the price. Check for annual plans and bundles you already pay for (phone and card perks).".into(), "https://consumer.ftc.gov/articles/how-cancel-subscriptions", s.monthly / 2 * 12, "habit");
        }
    }
    if let Some(pets) = get("pets") {
        if pets.monthly > 10_000 {
            add(
                "pets_clinic",
                "pets",
                "Use low-cost vet clinics".into(),
                "Humane societies and shelters run vaccine and spay/neuter clinics at a fraction of private-practice prices.".into(),
                "https://www.aspca.org/pet-care/general-pet-care/low-cost-spayneuter-programs",
                30_000,
                "switch",
            );
        }
    }
    if let Some(f) = get("fees") {
        if f.monthly > 1_000 {
            add("fees_bank", "fees", "Stop paying bank fees".into(), "Overdraft and monthly fees are optional: many banks and credit unions have no-fee accounts with no overdraft charges. Ask your bank to refund recent fees; they often do once.".into(), "https://www.consumerfinance.gov/consumer-tools/bank-accounts/", f.monthly * 12, "switch");
        }
    }
    if has("card_debt") {
        add(
            "debt_counseling",
            "fees",
            "Talk to a nonprofit credit counselor".into(),
            "NFCC member agencies can set up a debt management plan that lowers card interest rates, often to under 10%.".into(),
            "https://www.nfcc.org/",
            0,
            "program",
        );
        add(
            "debt_transfer",
            "fees",
            "Move card debt to a 0% balance transfer".into(),
            "With good credit, a 0% intro APR card (usually 3–5% transfer fee) stops interest for 12–21 months while you pay it down.".into(),
            "https://www.consumerfinance.gov/ask-cfpb/what-is-a-balance-transfer-en-49/",
            0,
            "switch",
        );
    }
    if fl {
        add(
            "fl_tax_holiday",
            "shopping",
            "Time big purchases for Florida's tax holidays".into(),
            "Florida runs a back-to-school sales tax holiday every August, and hurricane supplies like generators and batteries are tax-free.".into(),
            "https://floridarevenue.com/taxes/taxesfees/Pages/sales_tax.aspx",
            5_000,
            "habit",
        );
    }

    // Rank: programs first when money is tight, then biggest savings in your biggest categories.
    let share = |c: &str| spend.iter().find(|s| s.category == c).map_or(0.0, |s| s.share);
    out.sort_by(|a, b| {
        let w = |t: &Tip| (if low && t.kind == "program" { 1e9 } else { 0.0 }) + t.saves as f64 * (1.0 + share(t.category) / 25.0);
        w(b).total_cmp(&w(a))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tight_food_budget_points_to_snap() {
        let p = Profile { state: "FL".into(), household: 2, children: 1, ..Default::default() };
        let spend = [Spend { category: "groceries", monthly: 70_000, share: 35.0 }, Spend { category: "utilities", monthly: 30_000, share: 15.0 }];
        let t = tips(&p, 2_500_000, &spend, &[]);
        assert_eq!(t[0].kind, "program");
        assert!(t.iter().any(|x| x.id == "food_snap"));
        assert!(t.iter().any(|x| x.id == "util_liheap"));
        assert!(t.iter().all(|x| x.url.starts_with("https://")));
    }

    #[test]
    fn comfortable_income_gets_habits_not_programs() {
        let p = Profile { state: "FL".into(), household: 1, has_health_insurance: true, ..Default::default() };
        let spend = [Spend { category: "groceries", monthly: 120_000, share: 30.0 }, Spend { category: "dining", monthly: 150_000, share: 30.0 }];
        let t = tips(&p, 15_000_000, &spend, &[]);
        assert!(t.iter().all(|x| x.kind != "program" || x.id == "vpk"));
        assert!(t.iter().any(|x| x.id == "food_store_brand"));
        assert!(t.iter().any(|x| x.id == "dining_vs_groceries"));
    }

    #[test]
    fn thrifty_food_scales_with_household() {
        let one = thrifty_food(&Profile { household: 1, ..Default::default() });
        let four = thrifty_food(&Profile { household: 4, children: 2, ..Default::default() });
        assert!(one > 30_000 && one < 40_000, "{one}");
        assert!(four > 95_000 && four < 115_000, "{four}");
    }
}
