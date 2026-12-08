//! Lines of the CGNC statements (« modèle normal »): balance sheet (assets,
//! liabilities) and income statement (CPC), with the account prefixes that
//! feed each line. Keys are i18n keys under `statements.rows`.

/// Sense of a line: how a debit-positive balance is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense {
    /// Shown as is (assets, charges).
    Debit,
    /// Shown negated (liabilities, products).
    Credit,
}

/// One detail line: its key, its sense, the prefixes of its gross amount
/// and, for an asset, of its depreciation (accounts 28, 29, 39, 59).
pub struct Def {
    pub key: &'static str,
    pub sense: Sense,
    pub gross: &'static [&'static str],
    pub depreciation: &'static [&'static str],
}

const fn asset(
    key: &'static str,
    gross: &'static [&'static str],
    depreciation: &'static [&'static str],
) -> Def {
    Def {
        key,
        sense: Sense::Debit,
        gross,
        depreciation,
    }
}

const fn credit(key: &'static str, gross: &'static [&'static str]) -> Def {
    Def {
        key,
        sense: Sense::Credit,
        gross,
        depreciation: &[],
    }
}

const fn debit(key: &'static str, gross: &'static [&'static str]) -> Def {
    Def {
        key,
        sense: Sense::Debit,
        gross,
        depreciation: &[],
    }
}

pub const FIXED_ASSETS: &[Def] = &[
    asset("preliminary", &["21"], &["281"]),
    asset("intangible", &["22"], &["282", "292"]),
    asset("tangible", &["23"], &["283", "293"]),
    asset("financial", &["24", "25"], &["294", "295"]),
    asset("fxAssetsLong", &["27"], &[]),
];

pub const CURRENT_ASSETS: &[Def] = &[
    asset("stocks", &["31"], &["391"]),
    asset("receivables", &["34"], &["394"]),
    asset("securities", &["35"], &["395"]),
    asset("fxAssetsShort", &["37"], &[]),
];

pub const CASH_ASSETS: &[Def] = &[asset("cashAssets", &["51"], &["59"])];

/// Equity without the net income, which adds the result of the period.
pub const EQUITY: &[Def] = &[
    credit("capital", &["111"]),
    credit("premiums", &["112"]),
    credit("revaluation", &["113"]),
    credit("legalReserve", &["114"]),
    credit("otherReserves", &["115"]),
    credit("retained", &["116"]),
    credit("pending", &["118"]),
];

pub const NET_INCOME_PREFIX: &str = "119";

pub const PERMANENT: &[Def] = &[
    credit("quasiEquity", &["13"]),
    credit("financingDebts", &["14"]),
    credit("longProvisions", &["15"]),
    credit("fxLiabilitiesLong", &["17"]),
];

pub const CURRENT_LIABILITIES: &[Def] = &[
    credit("payables", &["44"]),
    credit("otherProvisions", &["45"]),
    credit("fxLiabilitiesShort", &["47"]),
];

pub const CASH_LIABILITIES: &[Def] = &[credit("cashLiabilities", &["55"])];

pub const OPERATING_PRODUCTS: &[Def] = &[
    credit("salesGoods", &["711"]),
    credit("salesServices", &["712"]),
    credit("stockChange", &["713"]),
    credit("ownWork", &["714"]),
    credit("operatingGrants", &["716"]),
    credit("otherOperatingProducts", &["718"]),
    credit("operatingReversals", &["719"]),
];

pub const OPERATING_CHARGES: &[Def] = &[
    debit("purchasesGoods", &["611"]),
    debit("purchasesMaterials", &["612"]),
    debit("externalCharges", &["613", "614"]),
    debit("taxes", &["616"]),
    debit("staff", &["617"]),
    debit("otherOperatingCharges", &["618"]),
    debit("operatingAllowances", &["619"]),
];

pub const FINANCIAL_PRODUCTS: &[Def] = &[
    credit("investmentIncome", &["732"]),
    credit("fxGains", &["733"]),
    credit("interestIncome", &["738"]),
    credit("financialReversals", &["739"]),
];

pub const FINANCIAL_CHARGES: &[Def] = &[
    debit("interestCharges", &["631"]),
    debit("fxLosses", &["633"]),
    debit("otherFinancialCharges", &["638"]),
    debit("financialAllowances", &["639"]),
];

pub const NON_CURRENT_PRODUCTS: &[Def] = &[
    credit("disposalProceeds", &["751"]),
    credit("balancingGrants", &["756"]),
    credit("grantReversals", &["757"]),
    credit("otherNonCurrentProducts", &["758"]),
    credit("nonCurrentReversals", &["759"]),
];

pub const NON_CURRENT_CHARGES: &[Def] = &[
    debit("disposedAssets", &["651"]),
    debit("grantsGiven", &["656"]),
    debit("otherNonCurrentCharges", &["658"]),
    debit("nonCurrentAllowances", &["659"]),
];

pub const TAXES: &[Def] = &[debit("incomeTax", &["67"])];

/// Every detail line, for the classification of an account.
pub const ALL: &[&[Def]] = &[
    FIXED_ASSETS,
    CURRENT_ASSETS,
    CASH_ASSETS,
    EQUITY,
    PERMANENT,
    CURRENT_LIABILITIES,
    CASH_LIABILITIES,
    OPERATING_PRODUCTS,
    OPERATING_CHARGES,
    FINANCIAL_PRODUCTS,
    FINANCIAL_CHARGES,
    NON_CURRENT_PRODUCTS,
    NON_CURRENT_CHARGES,
    TAXES,
];
