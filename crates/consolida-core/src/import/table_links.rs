//! Rows of the register of the holding links (v1.9.0).

use super::number::parse_amount;
use super::table::{asset_date, ownership, TableField, TableRecord};
use super::text::fold;
use crate::statutory::Link;

type Refusal = (&'static str, Option<u32>);

/// Header texts of the fields of the register.
pub(super) fn synonyms(field: TableField) -> &'static [&'static str] {
    use TableField as F;
    match field {
        F::Holder => &[
            "detentrice",
            "societe detentrice",
            "entite detentrice",
            "mere",
            "societe mere",
            "holder",
            "parent",
            "owner entity",
        ],
        F::Subsidiary => &[
            "filiale",
            "participation",
            "societe detenue",
            "entite detenue",
            "subsidiary",
            "investee",
        ],
        F::Interest => &[
            "% interet",
            "% d'interet",
            "pourcentage d'interet",
            "% detention",
            "detention",
            "% capital",
            "interest",
            "% interest",
            "ownership",
        ],
        F::Control => &[
            "% controle",
            "% de controle",
            "pourcentage de controle",
            "droits de vote",
            "% droits de vote",
            "control",
            "% control",
            "voting rights",
        ],
        F::Joint => &[
            "controle conjoint",
            "conjoint",
            "co-entreprise",
            "joint control",
            "joint",
        ],
        F::Acquired => &[
            "date d'acquisition",
            "date acquisition",
            "acquisition",
            "date",
            "acquisition date",
        ],
        F::Cost => &[
            "cout des titres",
            "valeur des titres",
            "prix d'acquisition",
            "cout",
            "cost",
            "cost of shares",
        ],
        F::Equity => &[
            "capitaux propres a l'acquisition",
            "capitaux propres",
            "situation nette",
            "equity at acquisition",
            "equity",
        ],
        F::GoodwillYears => &[
            "duree d'amortissement",
            "duree d'amortissement de l'ecart (ans)",
            "duree d'amortissement de l'ecart",
            "goodwill amortization (years)",
            "goodwill amortization",
            "duree ecart d'acquisition",
            "amortissement (ans)",
            "goodwill years",
            "amortization years",
        ],
        _ => &[],
    }
}

fn yes(text: &str) -> Option<bool> {
    match fold(text).as_str() {
        "" | "non" | "no" | "n" | "0" | "faux" | "false" => Some(false),
        "oui" | "yes" | "o" | "y" | "1" | "vrai" | "true" | "x" => Some(true),
        _ => None,
    }
}

/// Reads one link; `entities` are the codes of the project.
pub(super) fn read<'g>(
    entities: &dyn Fn(&str) -> bool,
    get: &dyn Fn(TableField) -> &'g str,
    col: &dyn Fn(TableField) -> Option<u32>,
) -> Result<(String, TableRecord), Refusal> {
    use TableField as F;
    let holder = get(F::Holder).to_ascii_uppercase();
    let subsidiary = get(F::Subsidiary).to_ascii_uppercase();
    for (code, f) in [(&holder, F::Holder), (&subsidiary, F::Subsidiary)] {
        if !entities(code) {
            return Err(("import.issues.unknownEntity", col(f)));
        }
    }
    if holder == subsidiary {
        return Err(("statutory.errors.selfHolding", col(F::Subsidiary)));
    }
    let interest = ownership(get(F::Interest))
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| *v > 0)
        .ok_or(("statutory.errors.percentage", col(F::Interest)))?;
    let control = match get(F::Control) {
        "" => interest,
        t => ownership(t)
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(("statutory.errors.percentage", col(F::Control)))?,
    };
    let joint = yes(get(F::Joint)).ok_or(("statutory.errors.joint", col(F::Joint)))?;
    let acquired = asset_date(get(F::Acquired)).ok_or(("statutory.errors.date", col(F::Acquired)))?;
    let amount = |f: TableField, key: &'static str| -> Result<i64, Refusal> {
        match get(f) {
            "" => Ok(0),
            t => parse_amount(t).ok().flatten().ok_or((key, col(f))),
        }
    };
    let cost = amount(F::Cost, "statutory.errors.cost")?;
    if cost < 0 {
        return Err(("statutory.errors.cost", col(F::Cost)));
    }
    let equity = amount(F::Equity, "statutory.errors.equity")?;
    let years = match get(F::GoodwillYears) {
        "" => 0,
        t => t
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|y| *y <= 40)
            .ok_or(("statutory.errors.years", col(F::GoodwillYears)))?,
    };
    let link = Link {
        holder: holder.clone(),
        subsidiary: subsidiary.clone(),
        interest_bps: interest,
        control_bps: control,
        joint,
        acquired,
        cost_cents: cost,
        equity_cents: equity,
        goodwill_years: years,
    };
    Ok((format!("{holder} → {subsidiary}"), TableRecord::Link(link)))
}
