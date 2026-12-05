use rust_decimal::Decimal;

use super::lexer::{lex, Tok};
use super::{FormulaError, MAX_DEPTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

/// A figure read by the formula.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Selector {
    /// `FAM("PERSONNEL")`: a management family.
    Family(String),
    /// `ACC("6136")` or `ACC("61*")`: an account or a prefix.
    Account(String),
    /// `GRP("VACATIONS")`: a named group of accounts.
    Group(String),
    /// `RUB("EBITDA")`: a balance or a total.
    Balance(String),
    /// `DRV("STUDENTS")`: an activity driver.
    Driver(String),
}

impl Selector {
    pub fn code(&self) -> &str {
        match self {
            Selector::Family(c)
            | Selector::Account(c)
            | Selector::Group(c)
            | Selector::Balance(c)
            | Selector::Driver(c) => c,
        }
    }

    pub(super) fn unknown_key(&self) -> &'static str {
        match self {
            Selector::Family(_) => "unknownFamily",
            Selector::Account(_) => "unknownAccount",
            Selector::Group(_) => "unknownGroup",
            Selector::Balance(_) => "unknownBalance",
            Selector::Driver(_) => "unknownDriver",
        }
    }

    /// Short form shown on a KPI card (`F:`, `A:`, `G:`, `S:`, `D:`).
    pub fn input(&self) -> String {
        let p = match self {
            Selector::Family(_) => "F",
            Selector::Account(_) => "A",
            Selector::Group(_) => "G",
            Selector::Balance(_) => "S",
            Selector::Driver(_) => "D",
        };
        format!("{p}:{}", self.code())
    }
}

/// Functions taking expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    /// The expression in the reference version (the budget, usually).
    Ref,
    /// The same months of the previous year, in the N-1 version.
    Prev,
    /// From the first month of the fiscal year.
    Ytd,
    /// Monthly average over the months analysed.
    Avg,
    Abs,
    /// `a / b`, « n.d. » when `b` is zero (as `/`, kept for readability).
    SafeDiv,
    /// Calendar days of the months analysed.
    Days,
    /// Number of months analysed.
    Months,
}

impl Func {
    fn from_name(name: &str) -> Option<(Func, usize)> {
        Some(match name {
            "REF" => (Func::Ref, 1),
            "PREV" => (Func::Prev, 1),
            "YTD" => (Func::Ytd, 1),
            "AVG" => (Func::Avg, 1),
            "ABS" => (Func::Abs, 1),
            "SAFE_DIV" => (Func::SafeDiv, 2),
            "DAYS" => (Func::Days, 0),
            "MONTHS" => (Func::Months, 0),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(Decimal),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    /// A figure, with the position of its function name.
    Read(Selector, usize),
    Call(Func, Vec<Expr>),
}

impl Expr {
    /// Calls `f` on this node and every node below it.
    pub fn visit(&self, f: &mut impl FnMut(&Expr)) {
        f(self);
        match self {
            Expr::Neg(e) => e.visit(f),
            Expr::Bin(_, a, b) => {
                a.visit(f);
                b.visit(f);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| a.visit(f)),
            Expr::Num(_) | Expr::Read(..) => {}
        }
    }

    /// Figures read, without duplicates, in order of first appearance.
    pub fn selectors(&self) -> Vec<Selector> {
        let mut out: Vec<Selector> = Vec::new();
        self.visit(&mut |e| {
            if let Expr::Read(s, _) = e {
                if !out.contains(s) {
                    out.push(s.clone());
                }
            }
        });
        out
    }

    /// Whether some part is read in the N-1 version.
    pub fn uses(&self, func: Func) -> bool {
        let mut found = false;
        self.visit(&mut |e| found |= matches!(e, Expr::Call(f, _) if *f == func));
        found
    }
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    i: usize,
    end: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i).map(|(t, _)| t)
    }

    fn pos(&self) -> usize {
        self.toks.get(self.i).map_or(self.end, |(_, p)| *p)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.i).map(|(t, _)| t.clone());
        self.i += 1;
        t
    }

    fn expect(&mut self, want: &Tok, key: &str) -> Result<(), FormulaError> {
        let at = self.pos();
        match self.next() {
            Some(t) if &t == want => Ok(()),
            Some(t) => Err(FormulaError::new(key, show(&t), at)),
            None => Err(FormulaError::new(key, "", at)),
        }
    }

    fn nest(&mut self) -> Result<(), FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(FormulaError::new("tooDeep", MAX_DEPTH.to_string(), self.pos()));
        }
        Ok(())
    }

    fn expr(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.term()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => Op::Add,
                Some(Tok::Minus) => Op::Sub,
                _ => return Ok(left),
            };
            self.i += 1;
            left = Expr::Bin(op, Box::new(left), Box::new(self.term()?));
        }
    }

    fn term(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.factor()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Star) => Op::Mul,
                Some(Tok::Slash) => Op::Div,
                _ => return Ok(left),
            };
            self.i += 1;
            left = Expr::Bin(op, Box::new(left), Box::new(self.factor()?));
        }
    }

    fn factor(&mut self) -> Result<Expr, FormulaError> {
        let at = self.pos();
        match self.next() {
            Some(Tok::Num(n)) => Ok(Expr::Num(n)),
            Some(Tok::Minus) => {
                self.nest()?;
                let e = self.factor()?;
                self.depth -= 1;
                Ok(Expr::Neg(Box::new(e)))
            }
            Some(Tok::LParen) => {
                self.nest()?;
                let e = self.expr()?;
                self.expect(&Tok::RParen, "missingParen")?;
                self.depth -= 1;
                Ok(e)
            }
            Some(Tok::Ident(name)) => self.call(&name, at),
            Some(t) => Err(FormulaError::new("unexpected", show(&t), at)),
            None => Err(FormulaError::new("unexpectedEnd", "", at)),
        }
    }

    fn call(&mut self, name: &str, at: usize) -> Result<Expr, FormulaError> {
        let reader: Option<fn(String) -> Selector> = match name {
            "FAM" => Some(Selector::Family),
            "ACC" => Some(Selector::Account),
            "GRP" => Some(Selector::Group),
            "RUB" => Some(Selector::Balance),
            "DRV" => Some(Selector::Driver),
            _ => None,
        };
        if let Some(make) = reader {
            self.expect(&Tok::LParen, "missingOpenParen")?;
            let arg_at = self.pos();
            let code = match self.next() {
                Some(Tok::Str(s)) if !s.is_empty() => s.to_ascii_uppercase(),
                Some(t) => return Err(FormulaError::new("expectedCode", show(&t), arg_at)),
                None => return Err(FormulaError::new("expectedCode", "", arg_at)),
            };
            self.expect(&Tok::RParen, "missingParen")?;
            return Ok(Expr::Read(make(code), at));
        }
        let (func, arity) =
            Func::from_name(name).ok_or_else(|| FormulaError::new("unknownFunction", name, at))?;
        self.expect(&Tok::LParen, "missingOpenParen")?;
        self.nest()?;
        let mut args = Vec::new();
        if self.peek() != Some(&Tok::RParen) {
            loop {
                args.push(self.expr()?);
                if self.peek() == Some(&Tok::Comma) {
                    self.i += 1;
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RParen, "missingParen")?;
        self.depth -= 1;
        if args.len() != arity {
            return Err(FormulaError::new("arity", format!("{name}:{arity}"), at));
        }
        Ok(Expr::Call(func, args))
    }
}

fn show(t: &Tok) -> String {
    match t {
        Tok::Num(n) => n.to_string(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::Ident(s) => s.clone(),
        Tok::Plus => "+".into(),
        Tok::Minus => "-".into(),
        Tok::Star => "*".into(),
        Tok::Slash => "/".into(),
        Tok::LParen => "(".into(),
        Tok::RParen => ")".into(),
        Tok::Comma => ",".into(),
    }
}

/// Reads a formula; the error says what is wrong and where.
pub fn parse(src: &str) -> Result<Expr, FormulaError> {
    let toks = lex(src)?;
    if toks.is_empty() {
        return Err(FormulaError::new("empty", "", 0));
    }
    let mut p = Parser {
        toks,
        i: 0,
        end: src.chars().count(),
        depth: 0,
    };
    let e = p.expr()?;
    if let Some(t) = p.peek().cloned() {
        return Err(FormulaError::new("unexpected", show(&t), p.pos()));
    }
    Ok(e)
}
