//! Labels of the Moroccan general chart of accounts (CGNC): classes,
//! headings (2 digits) and items (3 digits) used by the consolidated
//! balance. Deeper accounts take the label of the imported line, or of
//! their closest parent here.

/// (code, label fr, label en).
const CHART: &[(&str, &str, &str)] = &[
    (
        "1",
        "Comptes de financement permanent",
        "Permanent financing accounts",
    ),
    ("11", "Capitaux propres", "Equity"),
    ("111", "Capital social ou personnel", "Share capital"),
    (
        "112",
        "Primes d'émission, de fusion et d'apport",
        "Share premiums",
    ),
    ("113", "Écarts de réévaluation", "Revaluation surplus"),
    ("114", "Réserve légale", "Legal reserve"),
    ("115", "Autres réserves", "Other reserves"),
    ("116", "Report à nouveau", "Retained earnings"),
    (
        "118",
        "Résultats nets en instance d'affectation",
        "Net income awaiting appropriation",
    ),
    ("119", "Résultat net de l'exercice", "Net income for the year"),
    ("13", "Capitaux propres assimilés", "Quasi-equity"),
    ("131", "Subventions d'investissement", "Investment grants"),
    ("135", "Provisions réglementées", "Regulated provisions"),
    ("14", "Dettes de financement", "Financing debts"),
    ("141", "Emprunts obligataires", "Bond loans"),
    ("148", "Autres dettes de financement", "Other financing debts"),
    (
        "15",
        "Provisions durables pour risques et charges",
        "Long-term provisions for risks and charges",
    ),
    ("151", "Provisions pour risques", "Provisions for risks"),
    ("155", "Provisions pour charges", "Provisions for charges"),
    (
        "16",
        "Comptes de liaison des établissements et succursales",
        "Branch liaison accounts",
    ),
    (
        "17",
        "Écarts de conversion – passif",
        "Translation differences – liabilities",
    ),
    ("2", "Comptes d'actif immobilisé", "Fixed asset accounts"),
    ("21", "Immobilisations en non-valeurs", "Deferred charges"),
    ("211", "Frais préliminaires", "Preliminary expenses"),
    (
        "212",
        "Charges à répartir sur plusieurs exercices",
        "Charges spread over several years",
    ),
    ("22", "Immobilisations incorporelles", "Intangible assets"),
    (
        "221",
        "Immobilisations en recherche et développement",
        "Research and development",
    ),
    (
        "222",
        "Brevets, marques, droits et valeurs similaires",
        "Patents, trademarks and similar rights",
    ),
    ("223", "Fonds commercial", "Goodwill"),
    (
        "228",
        "Autres immobilisations incorporelles",
        "Other intangible assets",
    ),
    (
        "23",
        "Immobilisations corporelles",
        "Property, plant and equipment",
    ),
    ("231", "Terrains", "Land"),
    ("232", "Constructions", "Buildings"),
    (
        "233",
        "Installations techniques, matériel et outillage",
        "Technical installations, equipment and tools",
    ),
    ("234", "Matériel de transport", "Vehicles"),
    (
        "235",
        "Mobilier, matériel de bureau et aménagements divers",
        "Furniture, office equipment and fittings",
    ),
    (
        "238",
        "Autres immobilisations corporelles",
        "Other tangible assets",
    ),
    (
        "239",
        "Immobilisations corporelles en cours",
        "Assets under construction",
    ),
    ("24", "Immobilisations financières", "Financial assets"),
    ("241", "Prêts immobilisés", "Long-term loans"),
    (
        "248",
        "Autres créances financières",
        "Other financial receivables",
    ),
    ("25", "Titres de participation", "Equity investments"),
    ("251", "Titres de participation", "Equity investments"),
    ("258", "Autres titres immobilisés", "Other long-term securities"),
    (
        "27",
        "Écarts de conversion – actif",
        "Translation differences – assets",
    ),
    (
        "28",
        "Amortissements des immobilisations",
        "Accumulated depreciation",
    ),
    (
        "281",
        "Amortissements des immobilisations en non-valeurs",
        "Amortisation of deferred charges",
    ),
    (
        "282",
        "Amortissements des immobilisations incorporelles",
        "Amortisation of intangible assets",
    ),
    (
        "283",
        "Amortissements des immobilisations corporelles",
        "Depreciation of tangible assets",
    ),
    (
        "29",
        "Provisions pour dépréciation des immobilisations",
        "Impairment of fixed assets",
    ),
    (
        "3",
        "Comptes d'actif circulant (hors trésorerie)",
        "Current asset accounts (excluding cash)",
    ),
    ("31", "Stocks", "Inventories"),
    ("311", "Marchandises", "Goods for resale"),
    (
        "312",
        "Matières et fournitures consommables",
        "Materials and supplies",
    ),
    ("313", "Produits en cours", "Work in progress"),
    ("315", "Produits finis", "Finished goods"),
    ("34", "Créances de l'actif circulant", "Current receivables"),
    (
        "341",
        "Fournisseurs débiteurs, avances et acomptes",
        "Supplier advances",
    ),
    ("342", "Clients et comptes rattachés", "Trade receivables"),
    ("343", "Personnel – débiteur", "Staff receivables"),
    ("345", "État – débiteur", "State receivables"),
    ("346", "Comptes d'associés – débiteurs", "Partner receivables"),
    ("348", "Autres débiteurs", "Other receivables"),
    ("349", "Comptes de régularisation – actif", "Prepayments"),
    ("35", "Titres et valeurs de placement", "Marketable securities"),
    (
        "37",
        "Écarts de conversion – actif (éléments circulants)",
        "Translation differences – current assets",
    ),
    (
        "39",
        "Provisions pour dépréciation des comptes de l'actif circulant",
        "Impairment of current assets",
    ),
    (
        "4",
        "Comptes de passif circulant (hors trésorerie)",
        "Current liability accounts (excluding cash)",
    ),
    ("44", "Dettes du passif circulant", "Current liabilities"),
    ("441", "Fournisseurs et comptes rattachés", "Trade payables"),
    (
        "442",
        "Clients créditeurs, avances et acomptes",
        "Customer advances",
    ),
    ("443", "Personnel – créditeur", "Staff payables"),
    ("444", "Organismes sociaux", "Social security bodies"),
    ("445", "État – créditeur", "State payables"),
    ("446", "Comptes d'associés – créditeurs", "Partner payables"),
    ("448", "Autres créanciers", "Other payables"),
    ("449", "Comptes de régularisation – passif", "Accruals"),
    (
        "45",
        "Autres provisions pour risques et charges",
        "Other provisions for risks and charges",
    ),
    (
        "47",
        "Écarts de conversion – passif (éléments circulants)",
        "Translation differences – current liabilities",
    ),
    ("5", "Comptes de trésorerie", "Cash accounts"),
    ("51", "Trésorerie – actif", "Cash – assets"),
    (
        "511",
        "Chèques et valeurs à encaisser",
        "Cheques and items to collect",
    ),
    (
        "514",
        "Banques, Trésorerie Générale et chèques postaux",
        "Banks and postal accounts",
    ),
    (
        "516",
        "Caisses, régies d'avances et accréditifs",
        "Cash on hand and imprest",
    ),
    ("55", "Trésorerie – passif", "Cash – liabilities"),
    ("552", "Crédits d'escompte", "Discount credits"),
    ("553", "Crédits de trésorerie", "Short-term credit"),
    ("554", "Banques (soldes créditeurs)", "Bank overdrafts"),
    (
        "59",
        "Provisions pour dépréciation des comptes de trésorerie",
        "Impairment of cash accounts",
    ),
    ("6", "Comptes de charges", "Expense accounts"),
    ("61", "Charges d'exploitation", "Operating expenses"),
    ("611", "Achats revendus de marchandises", "Cost of goods sold"),
    (
        "612",
        "Achats consommés de matières et fournitures",
        "Materials and supplies consumed",
    ),
    ("613", "Autres charges externes", "Other external charges"),
    ("614", "Autres charges externes", "Other external charges"),
    ("616", "Impôts et taxes", "Taxes and duties"),
    ("617", "Charges de personnel", "Staff costs"),
    ("618", "Autres charges d'exploitation", "Other operating expenses"),
    (
        "619",
        "Dotations d'exploitation",
        "Operating depreciation and provisions",
    ),
    ("63", "Charges financières", "Financial expenses"),
    ("631", "Charges d'intérêts", "Interest expenses"),
    ("65", "Charges non courantes", "Non-recurring expenses"),
    ("67", "Impôts sur les résultats", "Income taxes"),
    ("7", "Comptes de produits", "Revenue accounts"),
    ("71", "Produits d'exploitation", "Operating revenue"),
    ("711", "Ventes de marchandises", "Sales of goods"),
    (
        "712",
        "Ventes de biens et services produits",
        "Sales of goods and services produced",
    ),
    ("718", "Autres produits d'exploitation", "Other operating revenue"),
    (
        "719",
        "Reprises d'exploitation, transferts de charges",
        "Operating write-backs",
    ),
    ("73", "Produits financiers", "Financial income"),
    ("75", "Produits non courants", "Non-recurring income"),
];

/// Label of a CGNC code from the table, by exact code.
pub fn label(code: &str) -> Option<(&'static str, &'static str)> {
    CHART
        .iter()
        .find(|(c, _, _)| *c == code)
        .map(|(_, fr, en)| (*fr, *en))
}

/// Label of the code or of its closest parent in the table.
pub fn closest(code: &str) -> Option<(&'static str, &'static str)> {
    (1..=code.len()).rev().find_map(|n| code.get(..n).and_then(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_digits_with_a_parent() {
        let mut seen = std::collections::HashSet::new();
        for (code, fr, en) in CHART {
            assert!(code.chars().all(|c| c.is_ascii_digit()), "{code}");
            assert!(seen.insert(*code), "{code}");
            assert!(!fr.is_empty() && !en.is_empty());
            if code.len() > 1 {
                assert!(label(&code[..code.len() - 1]).is_some(), "{code}");
            }
        }
    }

    #[test]
    fn a_deep_account_takes_its_closest_parent() {
        assert_eq!(
            closest("34210000").map(|l| l.0),
            Some("Clients et comptes rattachés")
        );
        assert_eq!(
            closest("1").map(|l| l.0),
            Some("Comptes de financement permanent")
        );
        assert_eq!(closest("9"), None);
    }
}
