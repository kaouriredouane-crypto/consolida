//! Register of fixed assets of the demo (fictitious, v1.7.0), sized on
//! the balance-sheet positions of R2027 at its last closing: the
//! buildings match account 2321 and, within one day of depreciation,
//! their depreciation 2832; the equipment matches account 2332, but its
//! depreciation is missing from the balance (no account 2833): the gap
//! the reconciliation shows. An old machine sold in January shows a
//! disposal. Two planned investments feed the investment budget.

use std::collections::BTreeMap;

use super::service::{ProjectService, ServiceResult, POSITIONS_KIND};
use crate::assets::investment::{Investment, Payment};
use crate::assets::{self, Asset, Method};
use crate::demo::facts::{CURRENT_FY, LAST_ACTUAL_MONTH};
use crate::demo::views::period;

/// Buildings: 25 years, linear.
const BUILDING_LIFE: i32 = 300;

pub(super) fn demo_assets(service: &mut ProjectService) -> ServiceResult<()> {
    let closing = period(CURRENT_FY, LAST_ACTUAL_MONTH);
    let Some(close) = assets::month_end(&closing) else {
        return Ok(());
    };
    // (entity) → (2321, 2332, 2832) at the last closing.
    let mut positions: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
    for f in service
        .repository_mut()
        .active_facts(POSITIONS_KIND, "R2027")
        .map_err(super::service::store_error)?
    {
        if f.data.period != closing {
            continue;
        }
        let p = positions.entry(f.data.entity.clone()).or_default();
        match f.data.source_code.as_str() {
            "2321" => p.0 += f.data.cents,
            "2332" => p.1 += f.data.cents,
            "2832" => p.2 -= f.data.cents,
            _ => {}
        }
    }
    for (entity, (buildings, equipment, depreciation)) in positions {
        if buildings <= 0 || equipment <= 0 {
            continue;
        }
        // Put in service on the day whose depreciation is closest to the
        // balance's.
        let guess =
            close + 1 - i64::try_from(i128::from(depreciation) * 9_131 / i128::from(buildings)).unwrap_or(0);
        let mut building = Asset {
            entity: entity.clone(),
            code: format!("{entity}-BAT-01"),
            label: "Bâtiment principal".into(),
            account: "2321".into(),
            in_service: String::new(),
            cost: buildings,
            life_months: BUILDING_LIFE,
            method: Method::Linear,
            disposal_date: None,
            disposal_price: None,
        };
        let start = (guess - 3..=guess + 3)
            .min_by_key(|d| {
                building.in_service = assets::date(*d);
                (assets::depreciation_at(&building, 1, close) - depreciation).abs()
            })
            .unwrap_or(guess);
        building.in_service = assets::date(start);
        let list = [
            building,
            Asset {
                entity: entity.clone(),
                code: format!("{entity}-MAT-01"),
                label: "Équipements pédagogiques et techniques".into(),
                account: "2332".into(),
                in_service: "2024-09-02".into(),
                cost: equipment * 7 / 10,
                life_months: 120,
                method: Method::Linear,
                disposal_date: None,
                disposal_price: None,
            },
            Asset {
                entity: entity.clone(),
                code: format!("{entity}-MAT-02"),
                label: "Matériel informatique".into(),
                account: "2332".into(),
                in_service: "2026-11-16".into(),
                cost: equipment - equipment * 7 / 10,
                life_months: 60,
                method: Method::Declining,
                disposal_date: None,
                disposal_price: None,
            },
            Asset {
                entity: entity.clone(),
                code: format!("{entity}-MAT-00"),
                label: "Ancienne machine (cédée)".into(),
                account: "2332".into(),
                in_service: "2018-10-01".into(),
                cost: equipment / 20,
                life_months: 120,
                method: Method::Linear,
                disposal_date: Some("2027-01-31".into()),
                disposal_price: Some(equipment / 100),
            },
        ];
        for a in &list {
            service.put_asset(a)?;
        }
        // Investment budget of B2027 (v1.7.1): an extension paid over three
        // months and IT equipment paid when delivered (not published: the
        // demo budget already holds its depreciation).
        let projects = [
            Investment {
                version: "B2027".into(),
                entity: entity.clone(),
                code: format!("{entity}-INV-01"),
                label: "Extension des salles de cours".into(),
                account: "2321".into(),
                in_service: "2027-06-01".into(),
                cost: buildings / 10,
                life_months: BUILDING_LIFE,
                method: Method::Linear,
                vat_bps: None,
                schedule: vec![
                    Payment {
                        period: "2027-04".into(),
                        bps: 3_000,
                    },
                    Payment {
                        period: "2027-05".into(),
                        bps: 4_000,
                    },
                    Payment {
                        period: "2027-06".into(),
                        bps: 3_000,
                    },
                ],
            },
            Investment {
                version: "B2027".into(),
                entity: entity.clone(),
                code: format!("{entity}-INV-02"),
                label: "Renouvellement du parc informatique".into(),
                account: "2355".into(),
                in_service: "2027-05-03".into(),
                cost: equipment / 5,
                life_months: 60,
                method: Method::Declining,
                vat_bps: None,
                schedule: vec![],
            },
        ];
        for i in &projects {
            service.put_investment(i)?;
        }
    }
    Ok(())
}
