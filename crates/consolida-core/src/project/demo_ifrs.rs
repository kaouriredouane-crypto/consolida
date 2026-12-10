//! IFRS registers of the demo (fictitious, v1.9.1): lease contracts of the
//! university and of the clinic (the school and the holding have none: their
//! rents give an estimate), a small staff census with codes only, and the
//! IAS 36 hypotheses of the clinic (v1.9.4).

use super::service::{ProjectService, ServiceResult};
use crate::ifrs::impairment::Dcf;
use crate::ifrs::{Employee, Frequency, Lease};

/// (entity, code, label, start, months, payment MAD, frequency, advance, rate bps).
type DemoLease = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u32,
    i64,
    Frequency,
    bool,
    u32,
);

const LEASES: &[DemoLease] = &[
    (
        "UA",
        "BAIL-CAMPUS",
        "Campus de Casablanca",
        "2022-09-01",
        144,
        900_000,
        Frequency::Monthly,
        true,
        600,
    ),
    (
        "UA",
        "BAIL-LABO",
        "Équipements des laboratoires",
        "2025-01-01",
        60,
        450_000,
        Frequency::Quarterly,
        false,
        700,
    ),
    (
        "CC",
        "BAIL-CLINIQUE",
        "Bâtiment de la clinique",
        "2023-01-01",
        120,
        300_000,
        Frequency::Monthly,
        true,
        650,
    ),
];

/// (entity, code, birth, hire, monthly gross salary MAD).
const STAFF: &[(&str, &str, &str, &str, i64)] = &[
    ("HO", "S-H01", "1968-04-12", "2004-09-01", 68_000),
    ("HO", "S-H02", "1979-11-03", "2012-02-15", 42_000),
    ("HO", "S-H03", "1990-06-21", "2019-05-02", 24_000),
    ("UA", "S-U01", "1965-02-08", "1998-09-01", 55_000),
    ("UA", "S-U02", "1972-09-17", "2006-09-01", 38_000),
    ("UA", "S-U03", "1984-01-29", "2014-09-01", 27_000),
    ("UA", "S-U04", "1993-12-05", "2021-09-01", 16_500),
    ("UB", "S-B01", "1975-07-14", "2010-10-01", 31_000),
    ("UB", "S-B02", "1988-03-30", "2018-09-01", 19_000),
    ("CC", "S-C01", "1970-05-22", "2003-01-06", 47_000),
    ("CC", "S-C02", "1981-10-10", "2011-03-01", 29_500),
    ("CC", "S-C03", "1995-08-18", "2022-01-10", 14_000),
];

pub(super) fn demo_ifrs(service: &mut ProjectService) -> ServiceResult<()> {
    for (entity, code, label, start, months, mad, frequency, advance, rate) in LEASES {
        service.put_lease(&Lease {
            entity: (*entity).into(),
            code: (*code).into(),
            label: (*label).into(),
            start: (*start).into(),
            months: *months,
            payment_cents: mad * 100,
            frequency: *frequency,
            advance: *advance,
            rate_bps: *rate,
        })?;
    }
    for (entity, code, birth, hire, mad) in STAFF {
        service.put_employee(&Employee {
            entity: (*entity).into(),
            code: (*code).into(),
            birth: (*birth).into(),
            hire: (*hire).into(),
            salary_cents: mad * 100,
        })?;
    }
    // IAS 36: the business plan of the clinic (1.78 M MAD a year) does not
    // cover its carrying amount; the university keeps its prefilled test.
    let mut settings = service.ifrs_settings()?;
    settings.impairment.insert(
        "CC".into(),
        Dcf {
            flows: vec![155_000_000, 165_000_000, 175_000_000, 185_000_000, 190_000_000],
            discount_bps: 1_050,
            growth_bps: 200,
        },
    );
    service.put_ifrs_settings(&settings)
}
