//! Rows of the IFRS registers (v1.9.1): lease contracts (IFRS 16) and the
//! staff census (IAS 19). The census holds codes, never names.

use super::number::parse_amount;
use super::table::{asset_date, ownership, TableField, TableKind, TableRecord};
use super::text::fold;
use crate::ifrs::{validate_employee, validate_lease, Employee, Frequency, Lease};

type Refusal = (&'static str, Option<u32>);

/// Header texts of the fields of the two registers.
pub(super) fn synonyms(kind: TableKind, field: TableField) -> &'static [&'static str] {
    use TableField as F;
    match (kind, field) {
        (_, F::Entity) => &["entite", "code entite", "societe", "entity", "entity code"],
        (TableKind::Leases, F::Code) => &[
            "contrat",
            "code contrat",
            "n° contrat",
            "reference",
            "code",
            "lease",
            "contract",
            "contract code",
        ],
        (TableKind::Leases, F::Name) => &[
            "libelle",
            "designation",
            "objet",
            "bien loue",
            "description",
            "label",
            "name",
        ],
        (TableKind::Leases, F::Start) => &[
            "date de debut",
            "debut",
            "date d'effet",
            "prise d'effet",
            "start",
            "start date",
            "commencement date",
        ],
        (TableKind::Leases, F::Months) => &[
            "duree (mois)",
            "duree en mois",
            "duree",
            "term (months)",
            "term",
            "months",
        ],
        (TableKind::Leases, F::Amount) => &[
            "loyer par echeance",
            "loyer ht",
            "loyer",
            "montant du loyer",
            "rent per payment",
            "rent",
            "payment",
        ],
        (TableKind::Leases, F::Frequency) => &["periodicite", "frequence", "periodicity", "frequency"],
        (TableKind::Leases, F::Advance) => &[
            "terme a echoir",
            "a echoir",
            "paiement d'avance",
            "d'avance",
            "in advance",
            "advance",
        ],
        (TableKind::Leases, F::Rate) => &[
            "taux d'emprunt marginal",
            "taux marginal",
            "taux d'actualisation",
            "taux",
            "borrowing rate",
            "discount rate",
            "rate",
        ],
        (TableKind::Employees, F::Code) => &[
            "matricule",
            "code salarie",
            "code",
            "employee code",
            "employee id",
            "id",
        ],
        (TableKind::Employees, F::Birth) => &[
            "date de naissance",
            "naissance",
            "birth date",
            "date of birth",
            "birth",
        ],
        (TableKind::Employees, F::Hire) => &[
            "date d'embauche",
            "embauche",
            "date d'entree",
            "entree",
            "hire date",
            "hire",
        ],
        (TableKind::Employees, F::Salary) => &[
            "salaire brut mensuel",
            "salaire mensuel",
            "salaire brut",
            "salaire",
            "monthly salary",
            "gross salary",
            "salary",
        ],
        _ => &[],
    }
}

/// « 60 », « 60 mois », « 5 ans » → months.
fn months(text: &str) -> Option<u32> {
    let f = fold(text);
    let f = f.trim();
    let (n, factor) = if let Some(n) = f.strip_suffix("mois").or_else(|| f.strip_suffix("months")) {
        (n, 1)
    } else if let Some(n) = f.strip_suffix("ans").or_else(|| f.strip_suffix("years")) {
        (n, 12)
    } else {
        (f, 1)
    };
    n.trim()
        .parse::<u32>()
        .ok()
        .map(|v| v * factor)
        .filter(|v| *v > 0 && *v <= 1200)
}

fn frequency(text: &str) -> Option<Frequency> {
    match fold(text).trim() {
        "" | "m" | "mois" | "mensuel" | "mensuelle" | "monthly" | "month" => Some(Frequency::Monthly),
        "t" | "q" | "trimestre" | "trimestriel" | "trimestrielle" | "quarterly" | "quarter" => {
            Some(Frequency::Quarterly)
        }
        "a" | "y" | "an" | "annee" | "annuel" | "annuelle" | "yearly" | "annual" | "year" => {
            Some(Frequency::Yearly)
        }
        _ => None,
    }
}

/// Empty: paid in advance (the usual case for rents).
fn advance(text: &str) -> Option<bool> {
    match fold(text).trim() {
        "" | "oui" | "yes" | "o" | "y" | "1" | "vrai" | "true" | "x" | "a echoir" | "avance" | "advance" => {
            Some(true)
        }
        "non" | "no" | "n" | "0" | "faux" | "false" | "echu" | "a terme echu" | "arrears" | "in arrears" => {
            Some(false)
        }
        _ => None,
    }
}

/// Reads one row of the given register for the (known) entity.
pub(super) fn read<'g>(
    kind: TableKind,
    entity: &str,
    get: &dyn Fn(TableField) -> &'g str,
    col: &dyn Fn(TableField) -> Option<u32>,
) -> Result<(String, TableRecord), Refusal> {
    use TableField as F;
    let code = get(F::Code).trim().to_owned();
    if code.is_empty() {
        return Err(("ifrs.errors.code", col(F::Code)));
    }
    if kind == TableKind::Employees {
        let birth = asset_date(get(F::Birth)).ok_or(("ifrs.errors.date", col(F::Birth)))?;
        let hire = asset_date(get(F::Hire)).ok_or(("ifrs.errors.date", col(F::Hire)))?;
        let salary_cents = parse_amount(get(F::Salary))
            .ok()
            .flatten()
            .filter(|v| *v >= 0)
            .ok_or(("ifrs.errors.salary", col(F::Salary)))?;
        let e = Employee {
            entity: entity.to_owned(),
            code: code.clone(),
            birth,
            hire,
            salary_cents,
        };
        validate_employee(&e).map_err(|x| (x.key(), col(F::Hire)))?;
        return Ok((format!("{entity} {code}"), TableRecord::Employee(e)));
    }
    let start = asset_date(get(F::Start)).ok_or(("ifrs.errors.date", col(F::Start)))?;
    let months = months(get(F::Months)).ok_or(("ifrs.errors.months", col(F::Months)))?;
    let payment_cents = parse_amount(get(F::Amount))
        .ok()
        .flatten()
        .filter(|v| *v > 0)
        .ok_or(("ifrs.errors.payment", col(F::Amount)))?;
    let frequency = frequency(get(F::Frequency)).ok_or(("ifrs.errors.frequency", col(F::Frequency)))?;
    let advance = advance(get(F::Advance)).ok_or(("ifrs.errors.advance", col(F::Advance)))?;
    let rate_bps = ownership(get(F::Rate))
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(("ifrs.errors.rate", col(F::Rate)))?;
    let label = match get(F::Name).trim() {
        "" => code.clone(),
        t => t.chars().take(120).collect(),
    };
    let l = Lease {
        entity: entity.to_owned(),
        code: code.clone(),
        label,
        start,
        months,
        payment_cents,
        frequency,
        advance,
        rate_bps,
    };
    validate_lease(&l).map_err(|x| (x.key(), col(F::Months)))?;
    Ok((format!("{entity} {code}"), TableRecord::Lease(l)))
}
