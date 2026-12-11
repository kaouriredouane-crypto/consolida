use std::collections::BTreeSet;

use proptest::prelude::*;

use super::*;

fn entry(entity: &str, code: &str, cents: i64) -> Entry {
    Entry {
        entity: entity.into(),
        code: code.into(),
        partner: None,
        cents,
    }
}

fn lease(start: &str, months: u32, payment: i64, rate_bps: u32, advance: bool) -> Lease {
    Lease {
        entity: "A".into(),
        code: "BAIL1".into(),
        label: "Siège".into(),
        start: start.into(),
        months,
        payment_cents: payment,
        frequency: Frequency::Monthly,
        advance,
        rate_bps,
    }
}

fn employee(birth: &str, hire: &str, salary: i64) -> Employee {
    Employee {
        entity: "A".into(),
        code: "E001".into(),
        birth: birth.into(),
        hire: hire.into(),
        salary_cents: salary,
    }
}

fn zero_rates() -> Hypotheses {
    Hypotheses {
        discount_bps: 0,
        salary_growth_bps: 0,
        turnover_bps: 0,
        ..Hypotheses::default()
    }
}

struct Case {
    entries: Vec<Entry>,
    opening: Option<Vec<Entry>>,
    leases: Vec<Lease>,
    employees: Vec<Employee>,
    settings: Settings,
    rejected: BTreeSet<(String, Standard)>,
}

impl Case {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            opening: None,
            leases: Vec::new(),
            employees: Vec::new(),
            settings: Settings::default(),
            rejected: BTreeSet::new(),
        }
    }
    fn run(&self) -> Vec<Proposal> {
        let entities = vec!["A".to_owned()];
        propose(&Input {
            entities: &entities,
            fiscal_start: "2026-01",
            closing: "2026-12",
            closing_entries: &self.entries,
            opening_entries: self.opening.as_deref(),
            leases: &self.leases,
            employees: &self.employees,
            settings: &self.settings,
            rejected: &self.rejected,
        })
        .expect("proposals")
    }
}

fn find(ps: &[Proposal], s: Standard) -> &Proposal {
    ps.iter().find(|p| p.standard == s).expect("proposal")
}

fn line(p: &Proposal, code: &str) -> i64 {
    p.lines.iter().filter(|l| l.code == code).map(|l| l.cents).sum()
}

fn balanced(p: &Proposal) -> bool {
    p.lines.iter().map(|l| l.cents).sum::<i64>() == 0
}

#[test]
fn the_liability_is_the_present_value_of_the_rents() {
    // 12 rents of 1 000 MAD paid at month end, 12 % a year (1 % a month).
    let l = lease("2026-01-01", 12, 100_000, 1_200, false);
    let f = figures(&l, (2026, 1), (2026, 12)).expect("figures");
    assert_eq!(f.cost, 1_125_508);
    assert_eq!(f.liability_opening, 0);
    assert_eq!(f.liability_closing, 0);
    assert_eq!(f.payments, 1_200_000);
    assert_eq!(f.interest, 1_200_000 - 1_125_508);
    assert_eq!(f.depreciation, f.cost);
    // Without interest, the liability is the sum of the rents.
    let free = figures(&lease("2026-01-01", 12, 100_000, 0, true), (2026, 1), (2026, 6)).expect("figures");
    assert_eq!(free.cost, 1_200_000);
    assert_eq!(free.liability_closing, 600_000);
    assert_eq!(free.rou_closing, 600_000);
    // Every remaining rent falls due within twelve months.
    assert_eq!(free.liability_current, 600_000);
}

#[test]
fn the_lease_liability_due_within_a_year_is_current() {
    let l = lease("2026-01-01", 36, 100_000, 0, true);
    let f = figures(&l, (2026, 1), (2026, 12)).expect("figures");
    assert_eq!(f.liability_closing, 2_400_000);
    assert_eq!(f.liability_current, 1_200_000);
    let before = figures(&l, (2025, 1), (2025, 12)).expect("figures");
    assert_eq!(before.liability_current, 0);
}

#[test]
fn a_running_lease_is_restated_from_the_opening() {
    let mut c = Case::new();
    c.leases.push(lease("2025-07-01", 36, 50_000, 600, true));
    let ps = c.run();
    let p = find(&ps, Standard::Ifrs16);
    assert_eq!(p.basis, Basis::Register);
    assert!(balanced(p));
    let f = figures(&c.leases[0], (2026, 1), (2026, 12)).expect("figures");
    assert_eq!(f.payments, 600_000);
    assert_eq!(line(p, lease::RENT), -600_000);
    assert_eq!(
        line(p, lease::LIABILITY) + line(p, lease::CURRENT_LIABILITY),
        -f.liability_closing
    );
    assert_eq!(line(p, lease::CURRENT_LIABILITY), -f.liability_current);
    assert!(f.liability_current > 0 && f.liability_current < f.liability_closing);
    assert_eq!(
        line(p, lease::ROU) + line(p, lease::ROU_DEPRECIATION),
        f.rou_closing
    );
    assert_eq!(p.result, f.payments - f.depreciation - f.interest);
    assert_eq!(p.equity_opening, f.rou_opening - f.liability_opening);
    assert_eq!(p.paragraphs[0], "IFRS 16 §22");
}

#[test]
fn rents_of_6131_are_estimated_without_a_register() {
    let mut c = Case::new();
    c.entries.push(entry("A", "6131", 1_200_000));
    let ps = c.run();
    let p = find(&ps, Standard::Ifrs16);
    assert_eq!(p.basis, Basis::Estimate);
    assert!(balanced(p));
    assert_eq!(line(p, lease::RENT), -1_200_000);
    assert_eq!(p.equity_opening, 0);
    // A registered contract replaces the estimate.
    c.leases.push(lease("2026-01-01", 24, 100_000, 0, true));
    let ps = c.run();
    assert_eq!(find(&ps, Standard::Ifrs16).basis, Basis::Register);
}

#[test]
fn the_retirement_indemnity_follows_the_scale() {
    // 119 months of seniority at retirement (60 at end 2026): 60 months at
    // 96 h a year and 59 at 144 h = 1 188 h of a 100 MAD hourly salary.
    let mut c = Case::new();
    c.settings.hypotheses = zero_rates();
    c.employees.push(employee("1966-12-15", "2017-01-02", 1_910_000));
    c.entries.push(entry("A", "1555", -5_000_000));
    let ps = c.run();
    let p = find(&ps, Standard::Ias19);
    assert!(balanced(p));
    let dbo = p.details.iter().find(|d| d.key == "dboClosing").map(|d| d.cents);
    assert_eq!(dbo, Some(11_880_000));
    assert_eq!(line(p, benefits::PROVISION), 5_000_000 - 11_880_000);
}

#[test]
fn discounting_and_turnover_lower_the_obligation() {
    let dbo = |h: Hypotheses| {
        let mut c = Case::new();
        c.settings.hypotheses = h;
        c.employees.push(employee("1980-03-10", "2010-09-01", 1_500_000));
        let ps = c.run();
        let p = find(&ps, Standard::Ias19).clone();
        let get = |k: &str| p.details.iter().find(|d| d.key == k).map_or(0, |d| d.cents);
        assert_eq!(
            get("dboClosing") - get("dboOpening"),
            get("serviceCost") + get("interestCost") + get("remeasurement")
        );
        assert!(balanced(&p));
        get("dboClosing")
    };
    let flat = dbo(zero_rates());
    let discounted = dbo(Hypotheses {
        discount_bps: 400,
        ..zero_rates()
    });
    let leaving = dbo(Hypotheses {
        turnover_bps: 500,
        ..zero_rates()
    });
    let growing = dbo(Hypotheses {
        salary_growth_bps: 300,
        ..zero_rates()
    });
    assert!(discounted < flat && leaving < flat && growing > flat);
}

#[test]
fn non_values_are_written_off() {
    let mut c = Case::new();
    c.entries.extend([
        entry("A", "2111", 10_000),
        entry("A", "28111", -4_000),
        entry("A", "6191", 2_000),
    ]);
    let ps = c.run();
    let p = find(&ps, Standard::Ias38);
    assert!(balanced(p));
    assert_eq!(line(p, "2111"), -10_000);
    assert_eq!(line(p, "28111"), 4_000);
    assert_eq!(p.equity_opening, -8_000);
    assert_eq!(p.result, 2_000);
    // A charge capitalised in the year is expensed again.
    c.opening = Some(vec![entry("A", "2111", 5_000), entry("A", "28111", -2_000)]);
    let ps = c.run();
    let p = find(&ps, Standard::Ias38);
    assert_eq!(line(p, nonvalue::TRANSFER), 6_000 - 3_000 + 2_000);
    assert_eq!(p.result, 2_000 - 5_000);
}

#[test]
fn deferred_taxes_follow_the_restatements_kept() {
    let mut c = Case::new();
    c.entries
        .extend([entry("A", "2121", 10_000), entry("A", "6191", 1_000)]);
    let ps = c.run();
    let nv = find(&ps, Standard::Ias38);
    let tax = find(&ps, Standard::Ias12);
    assert!(balanced(tax));
    // 10 000 of assets removed: a deferred tax asset of 20 %.
    assert_eq!(line(tax, tax::ASSET), 2_000);
    assert_eq!(tax.result, -(nv.result * 2 / 10));
    c.settings.entity_tax_bps.insert("A".into(), 3_100);
    assert_eq!(line(find(&c.run(), Standard::Ias12), tax::ASSET), 3_100);
    c.rejected.insert(("A".into(), Standard::Ias38));
    assert!(c.run().iter().all(|p| p.standard != Standard::Ias12));
}

#[test]
fn invalid_registers_and_settings_are_refused() {
    let mut l = lease("2026-02-30", 12, 1, 0, true);
    assert_eq!(validate_lease(&l), Err(IfrsError::Date("2026-02-30".into())));
    l.start = "2026-02-01".into();
    l.frequency = Frequency::Quarterly;
    l.months = 10;
    assert!(matches!(validate_lease(&l), Err(IfrsError::Lease(_))));
    assert!(validate_employee(&employee("2000-01-01", "1999-01-01", 1)).is_err());
    let mut s = Settings::default();
    assert_eq!(validate_settings(&s), Ok(()));
    s.hypotheses.scale = vec![Band {
        up_to_years: Some(5),
        hours_x100: 1,
    }];
    assert_eq!(validate_settings(&s), Err(IfrsError::Hypotheses));
    s = Settings {
        tax_rate_bps: 10_001,
        ..Settings::default()
    };
    assert_eq!(validate_settings(&s), Err(IfrsError::Rate));
}

proptest! {
    #[test]
    fn every_proposal_is_balanced(
        start_month in 1u32..=12,
        start_year in 2018i32..2027,
        months in 1u32..120,
        payment in 1i64..10_000_000,
        rate in 0u32..2_000,
        advance in any::<bool>(),
        rents in 0i64..50_000_000,
        provision in -10_000_000i64..0,
        salary in 0i64..5_000_000,
    ) {
        let mut c = Case::new();
        c.leases.push(lease(&format!("{start_year:04}-{start_month:02}-01"), months, payment, rate, advance));
        c.entries.extend([entry("A", "6131", rents), entry("A", "1555", provision), entry("A", "2121", rents / 7)]);
        c.employees.push(employee("1975-05-05", "2005-05-05", salary));
        for p in c.run() {
            prop_assert!(balanced(&p), "{:?}", p.standard);
            prop_assert_eq!(p.lines.iter().filter(|l| l.cents == 0).count(), 0);
        }
    }
}
