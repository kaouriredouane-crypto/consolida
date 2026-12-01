//! Simulated teaching budget of the demo (programme « Médecine »), for the
//! mock-up only. The real statistical and nominative engines, reverse-
//! engineered from the reference workbooks, arrive in phase 5.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SessionType {
    Cm,
    Td,
    Tp,
    App,
    Stage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Curriculum {
    New,
    Old,
}

struct TypeDef {
    kind: SessionType,
    group_size: i64,
    teachers: i64,
    /// Net hourly rate (MAD) — per session and group for internships.
    rate_mad: i64,
    hours_new: i64,
    hours_old: i64,
}

const TYPES: [TypeDef; 5] = [
    TypeDef {
        kind: SessionType::Cm,
        group_size: 250,
        teachers: 1,
        rate_mad: 320,
        hours_new: 160,
        hours_old: 210,
    },
    TypeDef {
        kind: SessionType::Td,
        group_size: 40,
        teachers: 1,
        rate_mad: 240,
        hours_new: 80,
        hours_old: 70,
    },
    TypeDef {
        kind: SessionType::Tp,
        group_size: 20,
        teachers: 1,
        rate_mad: 220,
        hours_new: 60,
        hours_old: 50,
    },
    TypeDef {
        kind: SessionType::App,
        group_size: 12,
        teachers: 2,
        rate_mad: 220,
        hours_new: 36,
        hours_old: 0,
    },
    TypeDef {
        kind: SessionType::Stage,
        group_size: 8,
        teachers: 1,
        rate_mad: 450,
        hours_new: 24,
        hours_old: 20,
    },
];

const COHORTS: [(&str, i64, Curriculum); 7] = [
    ("N1", 230, Curriculum::New),
    ("N2", 215, Curriculum::New),
    ("N3", 210, Curriculum::New),
    ("N4", 200, Curriculum::Old),
    ("N5", 190, Curriculum::Old),
    ("N6", 180, Curriculum::Old),
    ("N7", 175, Curriculum::Old),
];

const VACATAIRE_SHARE_BPS: i64 = 4_000;
const WITHHOLDING_BPS: i64 = 3_000;
const PERMANENT_HOURLY_COST_MAD: i64 = 410;
const SEMI_PERMANENT_RATE_MAD: i64 = 300;
const TUITION_MAD: i64 = 70_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CohortView {
    pub level: String,
    pub headcount: i32,
    pub curriculum: Curriculum,
    /// Hours to deliver, in hundredths of an hour.
    pub hours: i32,
    pub cost: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TypeView {
    pub session_type: SessionType,
    pub groups: i32,
    /// Hundredths of an hour (sessions for internships).
    pub hours: i32,
    pub hours_vacataires: i32,
    pub hours_permanents: i32,
    pub cost: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyTotals {
    pub headcount: i32,
    pub hours: i32,
    pub hours_per_student: i32,
    pub vacations_net: Money,
    pub internships_net: Money,
    pub withholding: Money,
    pub permanents_valued: Money,
    pub total_cost: Money,
    pub cost_per_student: Money,
    pub cost_per_hour: Money,
    pub vacataire_share_bps: i32,
    pub revenue: Money,
    pub margin: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ScenarioView {
    /// `LOW`, `CENTRAL`, `HIGH` or `SEMI_PERMANENT_300`.
    pub code: String,
    pub totals: PedagogyTotals,
    pub delta_vs_central: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurriculumView {
    pub curriculum: Curriculum,
    pub by_type: Vec<TypeView>,
    pub totals: PedagogyTotals,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PedagogyView {
    pub program_bu_code: String,
    pub entity_code: String,
    pub cohorts: Vec<CohortView>,
    /// Sum of the cohorts' net cost (before withholding and permanents).
    pub cohorts_net_cost: Money,
    pub by_type: Vec<TypeView>,
    pub totals: PedagogyTotals,
    pub scenarios: Vec<ScenarioView>,
    pub curricula: Vec<CurriculumView>,
}

#[derive(Clone, Copy)]
struct Assumptions {
    headcount_bps: i64,
    semi_permanent: bool,
    force_curriculum: Option<Curriculum>,
}

const BASE: Assumptions = Assumptions {
    headcount_bps: 0,
    semi_permanent: false,
    force_curriculum: None,
};

fn ceil_div(a: i64, b: i64) -> i64 {
    if a <= 0 {
        0
    } else {
        (a + b - 1) / b
    }
}

/// Gross cost of a net fee under the « majoration » method: net ÷ (1 − rate),
/// rounded to the cent once.
fn gross_up(net_cents: i64) -> i64 {
    let rate = Decimal::new(WITHHOLDING_BPS, 4);
    let gross = Decimal::from(net_cents) / (Decimal::ONE - rate);
    gross
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .unwrap_or(net_cents)
}

fn to_i32(v: i64) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

struct Computation {
    cohorts: Vec<CohortView>,
    by_type: Vec<TypeView>,
    totals: PedagogyTotals,
}

fn compute(a: Assumptions) -> Computation {
    let mut by_type: Vec<(i64, i64, i64, i64)> = vec![(0, 0, 0, 0); TYPES.len()]; // groups, hours, vac, net cost
    let mut cohorts = Vec::new();
    let mut headcount_total = 0;
    let mut vacations_net = 0;
    let mut internships_net = 0;
    let mut semi_cost = 0;
    let mut perm_hours = 0;
    let mut teaching_hours = 0;
    let mut vac_hours = 0;

    for (level, base_headcount, curriculum) in COHORTS {
        let headcount = base_headcount + (base_headcount * a.headcount_bps + 5_000) / 10_000;
        let curriculum = a.force_curriculum.unwrap_or(curriculum);
        headcount_total += headcount;
        let mut cohort_hours = 0;
        let mut cohort_cost = 0;
        for (i, t) in TYPES.iter().enumerate() {
            let hours = if curriculum == Curriculum::New {
                t.hours_new
            } else {
                t.hours_old
            };
            if hours == 0 {
                continue;
            }
            let groups = ceil_div(headcount, t.group_size);
            let delivered = hours * 100 * groups * t.teachers; // centi-hours
            let entry = &mut by_type[i];
            entry.0 += groups;
            entry.1 += delivered;
            if t.kind == SessionType::Stage {
                let cost = delivered * t.rate_mad; // sessions × rate (cents)
                internships_net += cost;
                entry.3 += cost;
                cohort_cost += cost;
                continue;
            }
            let vac = (delivered * VACATAIRE_SHARE_BPS + 5_000) / 10_000;
            let perm = delivered - vac;
            entry.2 += vac;
            teaching_hours += delivered;
            vac_hours += vac;
            perm_hours += perm;
            cohort_hours += delivered;
            let replaced = a.semi_permanent && t.kind != SessionType::Cm;
            let cost = if replaced {
                vac * SEMI_PERMANENT_RATE_MAD
            } else {
                vac * t.rate_mad
            };
            if replaced {
                semi_cost += cost;
            } else {
                vacations_net += cost;
            }
            entry.3 += cost;
            cohort_cost += cost;
        }
        cohorts.push(CohortView {
            level: level.to_owned(),
            headcount: to_i32(headcount),
            curriculum,
            hours: to_i32(cohort_hours),
            cost: Money::from_cents(cohort_cost),
        });
    }

    let gross = gross_up(vacations_net + internships_net);
    let withholding = gross - vacations_net - internships_net;
    let permanents_valued = perm_hours * PERMANENT_HOURLY_COST_MAD;
    let total = gross + semi_cost + permanents_valued;
    let revenue = headcount_total * TUITION_MAD * 100;
    let totals = PedagogyTotals {
        headcount: to_i32(headcount_total),
        hours: to_i32(teaching_hours),
        hours_per_student: to_i32(teaching_hours / headcount_total.max(1)),
        vacations_net: Money::from_cents(vacations_net + semi_cost),
        internships_net: Money::from_cents(internships_net),
        withholding: Money::from_cents(withholding),
        permanents_valued: Money::from_cents(permanents_valued),
        total_cost: Money::from_cents(total),
        cost_per_student: Money::from_cents(total / headcount_total.max(1)),
        cost_per_hour: Money::from_cents(total * 100 / teaching_hours.max(1)),
        vacataire_share_bps: to_i32(vac_hours * 10_000 / teaching_hours.max(1)),
        revenue: Money::from_cents(revenue),
        margin: Money::from_cents(revenue - total),
    };
    let by_type = TYPES
        .iter()
        .zip(by_type)
        .filter(|(_, (_, hours, _, _))| *hours > 0)
        .map(|(t, (groups, hours, vac, cost))| TypeView {
            session_type: t.kind,
            groups: to_i32(groups),
            hours: to_i32(hours),
            hours_vacataires: to_i32(vac),
            hours_permanents: to_i32(if t.kind == SessionType::Stage {
                0
            } else {
                hours - vac
            }),
            cost: Money::from_cents(cost),
        })
        .collect();
    Computation {
        cohorts,
        by_type,
        totals,
    }
}

pub fn view() -> PedagogyView {
    let central = compute(BASE);
    let central_total = central.totals.total_cost.cents();
    let scenarios = [
        (
            "LOW",
            Assumptions {
                headcount_bps: -600,
                ..BASE
            },
        ),
        ("CENTRAL", BASE),
        (
            "HIGH",
            Assumptions {
                headcount_bps: 500,
                ..BASE
            },
        ),
        (
            "SEMI_PERMANENT_300",
            Assumptions {
                semi_permanent: true,
                ..BASE
            },
        ),
    ]
    .into_iter()
    .map(|(code, a)| {
        let totals = compute(a).totals;
        let delta = totals.total_cost.cents() - central_total;
        ScenarioView {
            code: code.to_owned(),
            totals,
            delta_vs_central: Money::from_cents(delta),
        }
    })
    .collect();
    let curricula = [Curriculum::New, Curriculum::Old]
        .into_iter()
        .map(|c| {
            let r = compute(Assumptions {
                force_curriculum: Some(c),
                ..BASE
            });
            CurriculumView {
                curriculum: c,
                by_type: r.by_type,
                totals: r.totals,
            }
        })
        .collect();
    let cohorts_net_cost = Money::from_cents(central.cohorts.iter().map(|c| c.cost.cents()).sum());
    PedagogyView {
        program_bu_code: "MED".into(),
        entity_code: "UA".into(),
        cohorts_net_cost,
        cohorts: central.cohorts,
        by_type: central.by_type,
        totals: central.totals,
        scenarios,
        curricula,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn central_scenario_is_consistent() {
        let v = view();
        assert_eq!(v.totals.headcount, 1_400);
        let cohort_hours: i32 = v.cohorts.iter().map(|c| c.hours).sum();
        assert_eq!(cohort_hours, v.totals.hours);
        assert_eq!(v.totals.vacataire_share_bps, 4_000);
        // Majoration: withholding = 30 % of the gross cost.
        let net = v.totals.vacations_net.cents() + v.totals.internships_net.cents();
        let gross = net + v.totals.withholding.cents();
        assert!((gross * 3 - v.totals.withholding.cents() * 10).abs() <= 10);
    }

    #[test]
    fn scenarios_move_in_the_expected_direction() {
        let v = view();
        let cost = |code: &str| {
            v.scenarios
                .iter()
                .find(|s| s.code == code)
                .unwrap()
                .totals
                .total_cost
                .cents()
        };
        assert!(cost("LOW") < cost("CENTRAL"));
        assert!(cost("HIGH") > cost("CENTRAL"));
        assert!(cost("SEMI_PERMANENT_300") < cost("CENTRAL"));
        assert_eq!(
            v.scenarios
                .iter()
                .find(|s| s.code == "CENTRAL")
                .unwrap()
                .delta_vs_central,
            Money::ZERO
        );
    }

    #[test]
    fn new_curriculum_adds_small_group_teaching() {
        let v = view();
        let new = v
            .curricula
            .iter()
            .find(|c| c.curriculum == Curriculum::New)
            .unwrap();
        let old = v
            .curricula
            .iter()
            .find(|c| c.curriculum == Curriculum::Old)
            .unwrap();
        assert!(new.by_type.iter().any(|t| t.session_type == SessionType::App));
        assert!(old.by_type.iter().all(|t| t.session_type != SessionType::App));
    }
}
