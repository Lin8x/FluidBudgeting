//! Government programs you might qualify for, from your profile and income. Florida is
//! covered in detail; federal programs apply everywhere. This is a starting point, not a
//! decision: each result links to the official place to apply.

use crate::econ::Profile;
use serde::Serialize;

/// 2026 HHS poverty guidelines, 48 contiguous states and DC (dollars per year).
pub fn poverty_line(household: u32) -> f64 {
    15_960.0 + 5_680.0 * (household.max(1) - 1) as f64
}

#[derive(Debug, Serialize, Clone)]
pub struct Benefit {
    pub id: &'static str,
    pub name: &'static str,
    /// "likely" or "maybe"
    pub fit: &'static str,
    pub why: String,
    pub what: &'static str,
    pub url: &'static str,
    /// "federal" or a state code
    pub scope: &'static str,
}

/// `income` is gross yearly income in minor units.
pub fn recommend(p: &Profile, income_minor: i64) -> Vec<Benefit> {
    let income = income_minor as f64 / 100.0;
    let hh = p.household.max(1);
    let fpl = income / poverty_line(hh) * 100.0;
    let pct = |x: f64| format!("{:.0}% of the poverty line for a household of {hh}", x);
    let fl = p.state == "FL";
    let kids = p.children > 0;
    let mut out: Vec<Benefit> = Vec::new();
    let mut add = |id, name, fit, why: String, what, url, scope| out.push(Benefit { id, name, fit, why, what, url, scope });

    // --- Food ---------------------------------------------------------------------------
    if fpl <= 200.0 {
        add(
            "snap",
            if fl { "SNAP food assistance (Florida ACCESS)" } else { "SNAP food assistance" },
            if fpl <= 130.0 { "likely" } else { "maybe" },
            format!(
                "Your income is about {}. {} counts households up to 200% when it uses broad eligibility.",
                pct(fpl),
                if fl { "Florida" } else { "Many states" }
            ),
            "Money on an EBT card for groceries every month.",
            if fl { "https://www.myflorida.com/accessflorida/" } else { "https://www.fns.usda.gov/snap/state-directory" },
            if fl { "FL" } else { "federal" },
        );
    }
    if (kids || p.pregnant) && fpl <= 185.0 {
        add(
            "wic",
            "WIC (women, infants and children)",
            if p.pregnant || p.children > 0 { "likely" } else { "maybe" },
            format!("For pregnant people and children under 5 in households up to 185% of the poverty line. You're at about {fpl:.0}%."),
            "Healthy food, formula and nutrition help.",
            if fl { "https://www.floridahealth.gov/programs-and-services/wic/" } else { "https://www.fns.usda.gov/wic" },
            if fl { "FL" } else { "federal" },
        );
    }
    if kids && fpl <= 185.0 {
        add(
            "school_meals",
            "Free or reduced-price school meals",
            if fpl <= 130.0 { "likely" } else { "maybe" },
            format!("Free at 130% of the poverty line, reduced price up to 185%. You're at about {fpl:.0}%."),
            "Breakfast and lunch at school, and summer meals.",
            if fl { "https://www.fdacs.gov/Food-Nutrition/School-Meals" } else { "https://www.fns.usda.gov/cn/applicant-recipient-eligibility" },
            if fl { "FL" } else { "federal" },
        );
    }

    // --- Health -------------------------------------------------------------------------
    if kids && fpl <= 300.0 && fl {
        add(
            "kidcare",
            "Florida KidCare",
            "likely",
            format!("Covers children in Florida households up to about 300% of the poverty line; free or low monthly premiums. You're at about {fpl:.0}%."),
            "Health and dental coverage for kids under 19.",
            "https://www.floridakidcare.org/",
            "FL",
        );
    } else if kids && fpl <= 250.0 {
        add(
            "chip",
            "Medicaid or CHIP for children",
            "likely",
            format!("Children are covered at higher incomes than adults. You're at about {fpl:.0}%."),
            "Free or low-cost health coverage for kids.",
            "https://www.insurekidsnow.gov/",
            "federal",
        );
    }
    if p.pregnant && fpl <= 191.0 {
        add(
            "medicaid_pregnancy",
            "Medicaid for pregnant women",
            "likely",
            format!("{} covers pregnancy up to about 191% of the poverty line. You're at about {fpl:.0}%.", if fl { "Florida" } else { "Your state" }),
            "Prenatal care, delivery and a year of postpartum coverage.",
            if fl { "https://www.myflorida.com/accessflorida/" } else { "https://www.medicaid.gov/about-us/beneficiary-resources/index.html" },
            if fl { "FL" } else { "federal" },
        );
    }
    if p.age >= 65 || p.disability {
        if fpl <= 135.0 {
            add(
                "msp",
                "Medicare Savings Program",
                "maybe",
                "Helps pay Medicare premiums and copays for people with limited income.".into(),
                "Pays your Medicare Part B premium and more.",
                if fl { "https://www.myflorida.com/accessflorida/" } else { "https://www.medicare.gov/basics/costs/help/medicare-savings-programs" },
                if fl { "FL" } else { "federal" },
            );
        }
        if fpl <= 150.0 {
            add(
                "extra_help",
                "Extra Help with Medicare drug costs",
                "maybe",
                "For Medicare enrollees with limited income and savings.".into(),
                "Lowers prescription costs.",
                "https://www.ssa.gov/medicare/part-d-extra-help",
                "federal",
            );
        }
    }
    if !p.has_health_insurance && p.age < 65 && (100.0..=400.0).contains(&fpl) {
        add(
            "aca",
            "Health insurance tax credits (HealthCare.gov)",
            "likely",
            format!("Premium tax credits go to households between 100% and 400% of the poverty line who don't get affordable coverage at work. You're at about {fpl:.0}%."),
            "Lower monthly premiums on a Marketplace plan.",
            "https://www.healthcare.gov/",
            "federal",
        );
    }
    if fl && !p.has_health_insurance && fpl < 100.0 && !kids && !p.pregnant && !p.disability && p.age < 65 {
        add(
            "fl_coverage_gap",
            "Low-cost clinics (Florida has no Medicaid expansion)",
            "maybe",
            "Florida doesn't cover most adults without children through Medicaid, and Marketplace credits start at 100% of the poverty line. Community health centers charge on a sliding scale.".into(),
            "Care priced by what you earn.",
            "https://findahealthcenter.hrsa.gov/",
            "FL",
        );
    }

    // --- Money back at tax time -----------------------------------------------------------
    let eitc_limit = match (p.children.min(3), p.filing == "married") {
        (0, false) => 19_500.0,
        (0, true) => 26_800.0,
        (1, false) => 51_500.0,
        (1, true) => 58_600.0,
        (2, false) => 58_500.0,
        (2, true) => 65_600.0,
        (_, false) => 62_900.0,
        (_, true) => 70_000.0,
    };
    if income > 0.0 && income <= eitc_limit && (p.employed || p.self_employed || income > 0.0) {
        add(
            "eitc",
            "Earned Income Tax Credit",
            if income <= eitc_limit * 0.8 { "likely" } else { "maybe" },
            format!(
                "For working people earning under about ${:.0}k with your family size. It's refundable, so you can get it even if you owe no tax.",
                eitc_limit / 1000.0
            ),
            "A refund of up to several thousand dollars when you file.",
            "https://www.irs.gov/credits-deductions/individuals/earned-income-tax-credit-eitc",
            "federal",
        );
    }
    if kids && income < if p.filing == "married" { 400_000.0 } else { 200_000.0 } {
        add(
            "ctc",
            "Child Tax Credit",
            "likely",
            format!("Up to $2,200 for each child under 17 ({} in your household).", p.children),
            "Lowers your tax bill, partly refundable.",
            "https://www.irs.gov/credits-deductions/individuals/child-tax-credit",
            "federal",
        );
    }
    if income > 0.0 && income <= 84_000.0 {
        add(
            "vita",
            "Free tax filing (IRS Free File and VITA)",
            "likely",
            "Free help and free filing for incomes up to about $84,000.".into(),
            "File your taxes without paying for software.",
            "https://www.irs.gov/filing/free-file-do-your-federal-taxes-for-free",
            "federal",
        );
    }

    // --- Bills and housing -----------------------------------------------------------------
    if fpl <= 150.0 {
        add(
            "liheap",
            if fl { "Help with power bills (Florida LIHEAP)" } else { "Help with power bills (LIHEAP)" },
            "maybe",
            format!("Energy assistance for lower-income households. You're at about {fpl:.0}% of the poverty line."),
            "A payment toward heating or cooling bills, and crisis help.",
            if fl {
                "https://floridajobs.org/community-planning-and-development/community-services/low-income-home-energy-assistance-program"
            } else {
                "https://www.acf.hhs.gov/ocs/low-income-home-energy-assistance-program-liheap"
            },
            if fl { "FL" } else { "federal" },
        );
    }
    if fpl <= 135.0 {
        add(
            "lifeline",
            "Lifeline phone and internet discount",
            "likely",
            format!("For households at or below 135% of the poverty line, or on SNAP or Medicaid. You're at about {fpl:.0}%."),
            "About $9.25 off phone or internet every month.",
            "https://www.lifelinesupport.org/",
            "federal",
        );
    }
    if fpl <= 200.0 && !p.homeowner {
        add(
            "hcv",
            "Housing Choice Voucher (Section 8)",
            "maybe",
            "Rent help for households under 50% of the local median income. Waitlists are long, so apply early.".into(),
            "Pays part of your rent to a private landlord.",
            "https://www.hud.gov/helping-americans/housing-choice-vouchers-tenants",
            "federal",
        );
    }
    if fl && p.homeowner {
        add(
            "fl_homestead",
            "Florida homestead exemption",
            "likely",
            "If it's your permanent home, up to $50,000 comes off its assessed value, and yearly increases in assessed value are capped at 3%.".into(),
            "Lower property taxes every year.",
            "https://floridarevenue.com/property/Pages/Taxpayers_Exemptions.aspx",
            "FL",
        );
    }
    if fl && p.first_home_buyer && !p.homeowner {
        add(
            "fl_housing",
            "Florida Housing first-time buyer programs",
            "maybe",
            "Down payment and closing cost help for first-time buyers under the county income limit (Hometown Heroes and others, when funded).".into(),
            "Help with the down payment and a lower-rate mortgage.",
            "https://www.floridahousing.org/programs/homebuyer-overview-page",
            "FL",
        );
    }

    // --- Work, school, service ---------------------------------------------------------------
    if !p.employed && !p.self_employed && !p.student && p.age < 65 {
        add(
            "ui",
            if fl { "Reemployment Assistance (Florida unemployment)" } else { "Unemployment insurance" },
            "maybe",
            "If you lost your job through no fault of your own, you can get weekly payments while you look for work.".into(),
            "Weekly payments while you job hunt.",
            if fl { "https://floridajobs.org/Reemployment-Assistance-Service-Center" } else { "https://www.dol.gov/general/topic/unemployment-insurance" },
            if fl { "FL" } else { "federal" },
        );
        if fl {
            add(
                "careersource",
                "CareerSource Florida job training",
                "maybe",
                "Free job search help, and paid training for in-demand jobs.".into(),
                "Training and job placement.",
                "https://careersourceflorida.com/",
                "FL",
            );
        }
    }
    if p.student {
        add(
            "fafsa",
            "Federal student aid (FAFSA)",
            "likely",
            "Grants, work-study and loans for college. Pell Grants don't have to be paid back.".into(),
            "Money for school.",
            "https://studentaid.gov/h/apply-for-aid/fafsa",
            "federal",
        );
        if fl {
            add(
                "bright_futures",
                "Florida Bright Futures and state grants",
                "maybe",
                "Merit scholarships and need-based Florida grants for Florida residents.".into(),
                "Tuition help at Florida schools.",
                "https://www.floridastudentfinancialaidsg.org/",
                "FL",
            );
        }
    }
    if kids && fpl <= 100.0 {
        add(
            "head_start",
            "Head Start and Early Head Start",
            "likely",
            "Free preschool and family services for children under 5 below the poverty line.".into(),
            "Free early education.",
            "https://headstart.gov/",
            "federal",
        );
    }
    if kids && fl && fpl <= 150.0 {
        add(
            "fl_school_readiness",
            "Florida School Readiness (child care help)",
            "maybe",
            "Helps working families pay for child care.".into(),
            "Lower child care costs.",
            "https://www.floridaearlylearning.com/",
            "FL",
        );
    }
    if p.veteran {
        add(
            "va",
            "VA health care and benefits",
            "likely",
            "Veterans can get health care, disability pay, the GI Bill and home loans.".into(),
            "Health care, education and housing benefits.",
            "https://www.va.gov/",
            "federal",
        );
        if fl && p.homeowner {
            add(
                "fl_vet_exemption",
                "Florida property tax exemptions for veterans",
                "maybe",
                "Extra exemptions for disabled veterans and their surviving spouses.".into(),
                "Lower or no property taxes.",
                "https://floridarevenue.com/property/Pages/Taxpayers_Exemptions.aspx",
                "FL",
            );
        }
    }
    if p.disability {
        add(
            "ssi_ssdi",
            "SSI or Social Security Disability",
            "maybe",
            "Monthly payments if a disability keeps you from working.".into(),
            "Monthly income.",
            "https://www.ssa.gov/disability",
            "federal",
        );
        if fl {
            add(
                "fl_vr",
                "Florida Vocational Rehabilitation",
                "maybe",
                "Help finding and keeping a job with a disability.".into(),
                "Job training and support.",
                "https://www.rehabworks.org/",
                "FL",
            );
        }
    }
    if p.age >= 62 {
        add(
            "social_security",
            "Social Security retirement",
            "maybe",
            "You can start benefits at 62; waiting until 70 raises them for life.".into(),
            "Monthly retirement income.",
            "https://www.ssa.gov/benefits/retirement/",
            "federal",
        );
    }
    if fl {
        add(
            "fl_211",
            "Florida 211",
            "maybe",
            "Free, confidential help finding local food, rent, utility and crisis programs, 24/7.".into(),
            "Call or text 211.",
            "https://www.211.org/",
            "FL",
        );
    }
    out.sort_by_key(|b| if b.fit == "likely" { 0 } else { 1 });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn florida_family_gets_food_and_kidcare() {
        let p = Profile { state: "FL".into(), household: 3, children: 1, employed: true, ..Default::default() };
        let b = recommend(&p, 3_000_000);
        let ids: Vec<&str> = b.iter().map(|x| x.id).collect();
        for want in ["snap", "wic", "kidcare", "eitc", "ctc", "school_meals"] {
            assert!(ids.contains(&want), "missing {want}: {ids:?}");
        }
        assert!(b.iter().all(|x| x.url.starts_with("https://")));
    }

    #[test]
    fn high_income_gets_little() {
        let p = Profile { state: "FL".into(), household: 1, employed: true, has_health_insurance: true, ..Default::default() };
        let b = recommend(&p, 25_000_000);
        assert!(b.iter().all(|x| x.id == "fl_211"));
    }

    #[test]
    fn poverty_line_2026() {
        assert_eq!(poverty_line(1), 15_960.0);
        assert_eq!(poverty_line(4), 33_000.0);
    }
}
