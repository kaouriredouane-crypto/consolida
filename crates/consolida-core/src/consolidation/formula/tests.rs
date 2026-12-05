use std::collections::BTreeMap;

use rust_decimal::Decimal;

use super::*;

/// Figures by (slot, month): amounts and drivers, one value per month.
struct Fake {
    amounts: BTreeMap<(Slot, String), Decimal>,
    drivers: BTreeMap<String, Decimal>,
}

impl Figures for Fake {
    fn amount(&self, sel: &Selector, f: &Frame) -> Option<Decimal> {
        let monthly = *self.amounts.get(&(f.slot, sel.code().to_owned()))?;
        Some(monthly * Decimal::from(f.to - f.from + 1))
    }
    fn driver(&self, code: &str, _: &Frame) -> Option<Decimal> {
        self.drivers.get(code).copied()
    }
}

fn fake() -> Fake {
    let mut amounts = BTreeMap::new();
    for (slot, rev, pers) in [
        (Slot::Compare, 110, 44),
        (Slot::Reference, 100, 40),
        (Slot::Prior, 88, 30),
    ] {
        amounts.insert((slot, "REVENUE".to_owned()), Decimal::from(rev));
        amounts.insert((slot, "PERSONNEL".to_owned()), Decimal::from(pers));
    }
    let drivers = [
        ("STUDENTS".to_owned(), Decimal::from(50)),
        ("ZERO".to_owned(), Decimal::ZERO),
    ];
    Fake {
        amounts,
        drivers: drivers.into_iter().collect(),
    }
}

const FRAME: Frame = Frame {
    slot: Slot::Compare,
    from: 2027 * 12,
    to: 2027 * 12 + 2,
    fiscal_from: 2026 * 12 + 8,
};

fn run(src: &str) -> Option<Decimal> {
    let e = parse(src).expect(src);
    evaluate(&e, &fake(), &FRAME)
}

fn err(src: &str) -> String {
    parse(src).expect_err(src).key
}

#[test]
fn reads_the_figures_and_follows_precedence() {
    // January to March 2027: 3 × 110 and 3 × 44.
    assert_eq!(
        run(r#"FAM("PERSONNEL") / FAM("REVENUE")"#),
        Some(Decimal::new(4, 1))
    );
    assert_eq!(run("1 + 2 * 3"), Some(Decimal::from(7)));
    assert_eq!(run("(1 + 2) * 3"), Some(Decimal::from(9)));
    assert_eq!(run("-2 - -3"), Some(Decimal::from(1)));
    assert_eq!(run("10 / 4"), Some(Decimal::new(25, 1)));
    assert_eq!(run("0.5 * 4"), Some(Decimal::from(2)));
    // Lower case, other quotes and the French operators are accepted.
    assert_eq!(run("fam(«revenue») ÷ 3"), Some(Decimal::from(110)));
}

#[test]
fn reads_other_versions_months_and_periods() {
    assert_eq!(run(r#"REF(FAM("REVENUE"))"#), Some(Decimal::from(300)));
    // Growth on N-1: (330 − 264) ÷ 264 = 25 %.
    assert_eq!(
        run(r#"SAFE_DIV(FAM("REVENUE") - PREV(FAM("REVENUE")), PREV(FAM("REVENUE")))"#),
        Some(Decimal::new(25, 2))
    );
    // September 2026 to March 2027: 7 months.
    assert_eq!(run(r#"YTD(FAM("REVENUE"))"#), Some(Decimal::from(770)));
    assert_eq!(run(r#"AVG(FAM("REVENUE"))"#), Some(Decimal::from(110)));
    assert_eq!(run("DAYS()"), Some(Decimal::from(31 + 28 + 31)));
    assert_eq!(run("MONTHS()"), Some(Decimal::from(3)));
    assert_eq!(run("ABS(-3)"), Some(Decimal::from(3)));
}

#[test]
fn a_division_by_zero_or_a_missing_figure_is_not_available() {
    assert_eq!(run(r#"FAM("REVENUE") / DRV("ZERO")"#), None);
    assert_eq!(run(r#"SAFE_DIV(FAM("REVENUE"), DRV("ZERO"))"#), None);
    assert_eq!(run(r#"DRV("MISSING") + 1"#), None);
    assert_eq!(
        run(r#"SAFE_DIV(FAM("REVENUE"), DRV("STUDENTS"))"#),
        Some(Decimal::new(66, 1))
    );
}

#[test]
fn an_invalid_formula_is_refused_with_its_reason_and_position() {
    assert_eq!(err(""), "kpiFormula.errors.empty");
    assert_eq!(err("(1 + 2"), "kpiFormula.errors.missingParen");
    assert_eq!(err("1 +"), "kpiFormula.errors.unexpectedEnd");
    assert_eq!(err("1 2"), "kpiFormula.errors.unexpected");
    assert_eq!(err("FOO(1)"), "kpiFormula.errors.unknownFunction");
    assert_eq!(err("SAFE_DIV(1)"), "kpiFormula.errors.arity");
    assert_eq!(err("FAM(REVENUE)"), "kpiFormula.errors.expectedCode");
    assert_eq!(err(r#"FAM("REVENUE""#), "kpiFormula.errors.missingParen");
    assert_eq!(err(r#"FAM("REVENUE)"#), "kpiFormula.errors.unclosedText");
    assert_eq!(err("1 $ 2"), "kpiFormula.errors.unexpectedChar");
    assert_eq!(err(&"(".repeat(40)), "kpiFormula.errors.tooDeep");
    assert_eq!(err(&"1+".repeat(600)), "kpiFormula.errors.tooLong");
    let e = parse("1 + FOO(2)").unwrap_err();
    assert_eq!((e.detail.as_str(), e.position), ("FOO", 4));
}

#[test]
fn names_are_checked_against_the_project() {
    let known = Known {
        families: &["REVENUE", "PERSONNEL"],
        accounts: vec!["6136", "61311"],
        groups: vec!["VACATIONS"],
        drivers: Some(vec!["STUDENTS"]),
    };
    let ok = |s: &str| check(&parse(s).unwrap(), &known).map_err(|e| e.key);
    assert_eq!(
        ok(r#"FAM("REVENUE") + ACC("613*") + ACC("6136") + GRP("VACATIONS")"#),
        Ok(())
    );
    assert_eq!(ok(r#"RUB("EBITDA") / DRV("STUDENTS")"#), Ok(()));
    assert_eq!(
        ok(r#"FAM("SALES")"#),
        Err("kpiFormula.errors.unknownFamily".into())
    );
    assert_eq!(ok(r#"ACC("7*")"#), Err("kpiFormula.errors.unknownAccount".into()));
    assert_eq!(ok(r#"GRP("X")"#), Err("kpiFormula.errors.unknownGroup".into()));
    assert_eq!(
        ok(r#"RUB("EBIT")"#),
        Err("kpiFormula.errors.unknownBalance".into())
    );
    assert_eq!(
        ok(r#"DRV("BEDS")"#),
        Err("kpiFormula.errors.unknownDriver".into())
    );
    // Library formulas: drivers are not checked.
    let lenient = Known {
        drivers: None,
        ..known.clone()
    };
    assert_eq!(check(&parse(r#"DRV("BEDS")"#).unwrap(), &lenient), Ok(()));
}

#[test]
fn lists_what_a_formula_reads() {
    let e = parse(r#"SAFE_DIV(GRP("A") + FAM("B"), PREV(DRV("C")) + GRP("A"))"#).unwrap();
    let inputs: Vec<String> = e.selectors().iter().map(Selector::input).collect();
    assert_eq!(inputs, ["G:A", "F:B", "D:C"]);
    assert!(e.uses(Func::Prev));
    assert!(!e.uses(Func::Ref));
}
