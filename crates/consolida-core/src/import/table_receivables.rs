//! Rows of the customer-account imports (v1.8.0): a line of the customer
//! ledger (invoice, credit note or payment), or a customer of an aged
//! balance computed elsewhere.

use super::number::parse_amount;
use super::table::{asset_date, TableField, TableKind, TableRecord};
use crate::receivables::{AgedLine, LedgerEntry, BUCKETS};

/// The bucket fields of an aged balance, in order.
pub const BUCKET_FIELDS: [TableField; BUCKETS] = [
    TableField::NotDue,
    TableField::Days30,
    TableField::Days60,
    TableField::Days90,
    TableField::Days180,
    TableField::Days360,
    TableField::Over360,
];

/// A cell refused: its i18n key and column.
type Refusal = (&'static str, Option<u32>);

fn cents(text: &str) -> Result<i64, ()> {
    match parse_amount(text) {
        Ok(v) => Ok(v.unwrap_or(0)),
        Err(_) => Err(()),
    }
}

/// Reads one row of a customer import for `entity` (already checked).
/// Returns the key shown in the preview and the record.
pub(super) fn read<'g>(
    kind: TableKind,
    entity: &str,
    row: u32,
    get: &dyn Fn(TableField) -> &'g str,
    col: &dyn Fn(TableField) -> Option<u32>,
) -> Result<(String, TableRecord), Refusal> {
    use TableField as F;
    let customer = get(F::Customer).to_owned();
    if customer.is_empty() || customer.chars().count() > 40 {
        return Err(("receivables.errors.customer", col(F::Customer)));
    }
    let name = get(F::Name).chars().take(120).collect::<String>();
    match kind {
        TableKind::Receivables => {
            let piece = get(F::Piece).chars().take(60).collect::<String>();
            let date = asset_date(get(F::DocDate)).ok_or(("receivables.errors.date", col(F::DocDate)))?;
            let due = match get(F::Due) {
                "" => None,
                t => Some(asset_date(t).ok_or(("receivables.errors.due", col(F::Due)))?),
            };
            let amount = if col(F::Amount).is_some() {
                cents(get(F::Amount)).map_err(|()| ("receivables.errors.amount", col(F::Amount)))?
            } else {
                let debit =
                    cents(get(F::Debit)).map_err(|()| ("receivables.errors.amount", col(F::Debit)))?;
                let credit =
                    cents(get(F::Credit)).map_err(|()| ("receivables.errors.amount", col(F::Credit)))?;
                debit - credit
            };
            if amount == 0 {
                return Err(("receivables.errors.zero", col(F::Amount).or(col(F::Debit))));
            }
            let letter = Some(get(F::Letter).to_owned()).filter(|l| !l.is_empty());
            let key = format!("{entity} {customer} {piece}");
            Ok((
                key,
                TableRecord::LedgerEntry {
                    entity: entity.to_owned(),
                    name,
                    entry: LedgerEntry {
                        customer,
                        piece,
                        date,
                        due,
                        amount,
                        letter,
                        row,
                    },
                },
            ))
        }
        _ => {
            let date = asset_date(get(F::AsOf)).ok_or(("receivables.errors.asOf", col(F::AsOf)))?;
            let mut line = AgedLine {
                customer: customer.clone(),
                ..AgedLine::default()
            };
            for (i, f) in BUCKET_FIELDS.iter().enumerate() {
                line.buckets[i] = cents(get(*f)).map_err(|()| ("receivables.errors.amount", col(*f)))?;
            }
            if col(F::Total).is_some() && !get(F::Total).is_empty() {
                let total =
                    cents(get(F::Total)).map_err(|()| ("receivables.errors.amount", col(F::Total)))?;
                if total != line.total() {
                    return Err(("receivables.errors.total", col(F::Total)));
                }
            }
            Ok((
                format!("{entity} {date} {customer}"),
                TableRecord::AgedLine {
                    entity: entity.to_owned(),
                    date,
                    name,
                    line,
                },
            ))
        }
    }
}
