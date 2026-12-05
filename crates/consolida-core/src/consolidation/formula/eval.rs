use rust_decimal::Decimal;

use super::parser::{Expr, Func, Op, Selector};

/// Version a figure is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    Reference,
    Compare,
    /// Actual of the previous year (N-1).
    Prior,
}

/// Where a formula is evaluated: a version and months (`year * 12 + m - 1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub slot: Slot,
    pub from: i32,
    pub to: i32,
    /// First month of the fiscal year (`YTD`).
    pub fiscal_from: i32,
}

/// The figures a formula reads, in currency units and driver units.
pub trait Figures {
    /// Amount of a family, an account (or prefix), a group or a balance.
    /// `None`: the figure cannot be read (no such version…).
    fn amount(&self, sel: &Selector, frame: &Frame) -> Option<Decimal>;
    /// Quantity of a driver over the months of the frame; `None` when the
    /// driver was not imported for this perimeter and version.
    fn driver(&self, code: &str, frame: &Frame) -> Option<Decimal>;
}

pub fn days_in_month(n: i32) -> i64 {
    let (y, m) = (n.div_euclid(12), n.rem_euclid(12) + 1);
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn divide(a: Decimal, b: Decimal) -> Option<Decimal> {
    if b.is_zero() {
        None
    } else {
        a.checked_div(b)
    }
}

/// Value of the formula; `None` (« n.d. ») on a division by zero, a missing
/// figure or an overflow.
pub fn evaluate(expr: &Expr, figures: &dyn Figures, frame: &Frame) -> Option<Decimal> {
    match expr {
        Expr::Num(n) => Some(*n),
        Expr::Neg(e) => evaluate(e, figures, frame).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let (a, b) = (evaluate(a, figures, frame)?, evaluate(b, figures, frame)?);
            match op {
                Op::Add => a.checked_add(b),
                Op::Sub => a.checked_sub(b),
                Op::Mul => a.checked_mul(b),
                Op::Div => divide(a, b),
            }
        }
        Expr::Read(Selector::Driver(code), _) => figures.driver(code, frame),
        Expr::Read(sel, _) => figures.amount(sel, frame),
        Expr::Call(func, args) => {
            let arg = |i: usize, f: &Frame| args.get(i).and_then(|a| evaluate(a, figures, f));
            match func {
                Func::Ref => arg(
                    0,
                    &Frame {
                        slot: Slot::Reference,
                        ..*frame
                    },
                ),
                Func::Prev => arg(
                    0,
                    &Frame {
                        slot: Slot::Prior,
                        from: frame.from - 12,
                        to: frame.to - 12,
                        fiscal_from: frame.fiscal_from - 12,
                    },
                ),
                Func::Ytd => arg(
                    0,
                    &Frame {
                        from: frame.fiscal_from.min(frame.to),
                        ..*frame
                    },
                ),
                Func::Avg => {
                    let mut total = Decimal::ZERO;
                    let mut n = 0i64;
                    for m in frame.from..=frame.to {
                        if let Some(v) = arg(
                            0,
                            &Frame {
                                from: m,
                                to: m,
                                ..*frame
                            },
                        ) {
                            total = total.checked_add(v)?;
                            n += 1;
                        }
                    }
                    divide(total, Decimal::from(n))
                }
                Func::Abs => arg(0, frame).map(|v| v.abs()),
                Func::SafeDiv => divide(arg(0, frame)?, arg(1, frame)?),
                Func::Days => Some(Decimal::from(
                    (frame.from..=frame.to).map(days_in_month).sum::<i64>(),
                )),
                Func::Months => Some(Decimal::from((frame.to - frame.from + 1).max(0))),
            }
        }
    }
}
