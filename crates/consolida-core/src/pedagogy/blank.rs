//! A teaching budget started in the application, without a reference
//! workbook (roadmap after v1.1.0): an empty statistical model whose
//! parameters are proposals, to be adapted in the editors.

use std::collections::BTreeMap;

use super::stat::{InitiationMode, PermanentMethod, RateMode, StatModel, StatParams, StatScenario};
use super::{RasMethod, HOUR};

/// Name of the active scenario of a new budget.
pub const BASE_SCENARIO: &str = "Central";

/// Empty statistical model: no program, curriculum, cohort nor grade yet.
/// The group sizes and rates are only proposals (the demo values); nothing
/// is computed until programs, curricula and cohorts are entered.
pub fn blank_stat() -> StatModel {
    StatModel {
        programs: Vec::new(),
        params: StatParams {
            td_size: 60,
            tp_size: 40,
            app_size: 40,
            internship_size: 10,
            students_per_supervisor: 20,
            amphi_capacity: 0,
            opening_threshold: 1,
            vac_share_max_ppm: 400_000,
            session_rate_cents: 0,
            sessions_per_week: 5,
            hours_per_week: 20 * HOUR,
            s1_key_ppm: 500_000,
            surveillance_rate_cents: 0,
            ras_method: RasMethod::Majoration,
            ras_on_internships: true,
            other_charges_ppm: 0,
            initiation_mode: InitiationMode::Sessions,
            permanents_included: false,
            permanent_method: PermanentMethod::HourlyCost,
            permanents: Vec::new(),
        },
        rates: Vec::new(),
        lines: Vec::new(),
        cohorts: Vec::new(),
        scenario: StatScenario {
            code: BASE_SCENARIO.to_owned(),
            headcount_var_ppm: 0,
            cursors_ppm: BTreeMap::new(),
            vac_share_ppm: 400_000,
            rate_var_ppm: 0,
            rate_mode: RateMode::Average,
            internship_var_ppm: 0,
            size_var_ppm: 0,
            ras_rate_ppm: 0,
        },
        variants: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pedagogy::stat::run;
    use crate::pedagogy::stat_report::report;
    use crate::pedagogy::validate::check_stat;

    #[test]
    fn a_blank_budget_is_valid_and_computes_nothing() {
        let m = blank_stat();
        assert_eq!(check_stat(&m), Ok(()));
        let r = run(&m);
        let rep = report(&m, &r);
        assert!(rep.cohorts.is_empty() && rep.curricula.is_empty());
    }
}
