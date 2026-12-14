# Bibliothèque de KPI — fiches proposées pour validation (phase 7)

> **Statut : validé par le propriétaire le 05/12/2026** (questions du §4 tranchées selon les recommandations :
> 1a groupes de postes, 2a charges des BU support, 3a groupe des charges variables, 4 signes tels que proposés,
> 5 découpage en trois versions). Après validation, chaque fiche devient une entrée de la bibliothèque
> intégrée (EX-K01) ; ses libellés, sa lecture et sa référence passent dans les fichiers de traduction.

## 1. Le langage des formules (ARCHITECTURE §5.4)

Une formule combine des nombres, `+ - * /`, des parenthèses et les fonctions ci-dessous. Elle ne peut rien
faire d'autre que lire des chiffres déjà calculés par le moteur (aucun accès au disque ni au réseau).

| Fonction | Ce qu'elle lit | Exemple |
|---|---|---|
| `FAM("…")` | Une famille de gestion (`REVENUE`, `PURCHASES`, `EXTERNAL`, `PERSONNEL`…) | `FAM("REVENUE")` |
| `ACC("…")` | Un poste exact, ou tous les postes d'un préfixe (`"6136"`, `"61*"`) | `ACC("71*")` |
| `GRP("…")` | Un **groupe de postes** nommé, défini dans Paramètres › KPI (voir question 1) | `GRP("VACATIONS")` |
| `RUB("…")` | Un solde ou un total : `GROSS_MARGIN` (chiffre d'affaires − achats consommés, hors autres produits), `VALUE_ADDED`, `EBITDA`, `OPERATING_RESULT`, `CURRENT_RESULT`, `NET_RESULT`, `INCOME` (tous les produits), `CHARGES` (toutes les charges), `SUPPORT_CHARGES` (charges des BU support) | `RUB("EBITDA")` |
| `DRV("…")` | Un inducteur d'activité (étudiants, lits, journées…) | `DRV("STUDENTS")` |
| `REF(x)` | `x` dans la version de **référence** (le budget, en général) | `REF(FAM("REVENUE"))` |
| `PREV(x)` | `x` sur les mêmes mois de l'**année précédente** (N-1) | `PREV(FAM("REVENUE"))` |
| `YTD(x)` | `x` en cumul depuis le début de l'exercice | `YTD(RUB("EBITDA"))` |
| `AVG(x)` | Moyenne mensuelle de `x` sur la période | `AVG(DRV("FTE"))` |
| `ABS(x)` | Valeur absolue (ajout proposé, utile à la précision des prévisions) | `ABS(…)` |
| `DAYS()`, `MONTHS()` | Nombre de jours calendaires, de mois de la période | `DRV("BEDS") * DAYS()` |
| `SAFE_DIV(a, b)` | `a ÷ b` ; si `b` vaut zéro, le KPI affiche « n.d. » | `SAFE_DIV(…, …)` |

**Signes (voir question 4)** : `FAM`, `ACC` et `GRP` renvoient les montants **positifs pour leur nature**
(100 MAD de charges de personnel valent 100, pas −100) ; `RUB` renvoie les soldes **avec leur signe** (une
perte est négative). Les montants sont lus dans la version comparée (le réalisé ou l'atterrissage), sur le
périmètre et les mois choisis dans les filtres.

**Une formule invalide est refusée avec un message clair** (parenthèse manquante, fonction inconnue, code de
famille, de poste, de groupe ou d'inducteur inexistant). Si un inducteur nécessaire n'a pas été importé, le KPI
s'affiche « n.d. » avec la mention « Données manquantes : … ».

Unités : **%** (pourcentage à une décimale), **MAD** (montant), **MAD par unité** (par étudiant, par lit…),
**quantité** (jours, heures, ratio).

## 2. Inducteurs et groupes de postes nécessaires

Inducteurs **déjà prévus** : `STUDENTS`, `NEW_ENROLLED`, `GRADUATES`, `TEACHING_HOURS`, `BEDS`,
`PATIENT_DAYS`, `ADMISSIONS`, `CONSULTATIONS`, `PROCEDURES`, `ER_VISITS`, `FTE`, `AREA`.

Inducteurs **à ajouter au catalogue** (facultatifs : sans eux, le KPI concerné affiche « n.d. ») :

| Code | Libellé | Secteur |
|---|---|---|
| `RECEIVABLES` | Créances clients (MAD, dernière valeur) | Tous |
| `TEACHER_FTE` | ETP enseignants permanents | Enseignement supérieur |
| `PERMANENT_HOURS` | Heures assurées par des permanents | Enseignement supérieur |
| `CAPACITY` | Places ouvertes (capacité des promotions) | Enseignement supérieur |
| `RE_ENROLLED` / `RE_ENROLLABLE` | Réinscrits / étudiants pouvant se réinscrire | Enseignement supérieur |
| `EXAM_CANDIDATES` | Candidats aux examens de fin de cycle | Enseignement supérieur |
| `FEES_COLLECTED` | Frais de scolarité encaissés (MAD) | Enseignement supérieur |
| `THIRD_PARTY_REVENUE` | Chiffre d'affaires facturé aux tiers payants (MAD) | Santé |
| `BILLABLE_HOURS` / `AVAILABLE_HOURS` | Heures facturables / disponibles | Services |
| `BILLED_DAYS` | Jours facturés | Services |
| `BACKLOG` | Carnet de commandes (MAD) | Services, industrie |
| `INVENTORY` | Stock moyen (MAD) | Commerce, industrie |
| `TICKETS` | Nombre de tickets de caisse | Commerce |
| `STORES` | Points de vente | Commerce |
| `UNITS_PRODUCED` / `CAPACITY_UNITS` / `SCRAP_UNITS` | Unités produites / capacité / rebuts | Industrie |
| `POTENTIAL_RENT` | Loyers potentiels si tout était loué (MAD) | Immobilier |
| `LET_AREA` | Surface louée (m²) | Immobilier |

Groupes de postes **par défaut** (réglés pour les plans types fournis, modifiables) :

| Groupe | Contenu par défaut |
|---|---|
| `TUITION` | Frais de scolarité (`712411`) |
| `PEDAGOGICAL_COST` | Rémunérations des enseignants permanents (`61711`) + honoraires vacataires (`61311`) |
| `VACATIONS` | Honoraires vacataires (`61311`) |
| `MEDICAL_CONSUMABLES` | Médicaments et consommables médicaux (`61251`, `61252`) |
| `NURSING_PAYROLL` | Rémunérations des soignants (`61751`) |
| `CARE_REVENUE` | Consultations et actes (`712452`, `712453`) |
| `VARIABLE_COSTS` | Achats consommés (famille `PURCHASES`) |
| `SUBCONTRACTING`, `ENERGY`, `MAINTENANCE`, `NON_RECOVERABLE` | Vides au départ (secteurs services, industrie, immobilier) |

## 3. Fiches

Légende du sens : ↑ plus c'est haut, mieux c'est ; ↓ plus c'est bas, mieux c'est ; = proche d'une cible.

### 3.1 Transversaux (tous les secteurs) — 19 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `REVENUE_GROWTH` | Croissance du chiffre d'affaires | `SAFE_DIV(FAM("REVENUE") - PREV(FAM("REVENUE")), PREV(FAM("REVENUE")))` | % | ↑ | Évolution du CA par rapport aux mêmes mois de N-1 | CGNC, soldes de gestion ; pratique de reporting des cabinets |
| `GROSS_MARGIN_RATE` | Taux de marge brute | `SAFE_DIV(RUB("GROSS_MARGIN"), FAM("REVENUE"))` | % | ↑ | Part du CA qui reste après les achats consommés | CGNC / PCG, soldes intermédiaires de gestion |
| `VALUE_ADDED_RATE` | Taux de valeur ajoutée | `SAFE_DIV(RUB("VALUE_ADDED"), FAM("REVENUE"))` | % | ↑ | Richesse créée par l'activité, rapportée au CA | CGNC / PCG, SIG |
| `EBITDA` | EBITDA (EBE) | `RUB("EBITDA")` | MAD | ↑ | Résultat d'exploitation avant amortissements | CGNC (EBE) ; usage IFRS des indicateurs alternatifs (ESMA, orientations APM) |
| `EBITDA_MARGIN` | Marge d'EBITDA | `SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))` | % | ↑ | Rentabilité opérationnelle avant amortissements | ESMA, orientations sur les indicateurs alternatifs de performance |
| `OPERATING_RESULT` | Résultat d'exploitation | `RUB("OPERATING_RESULT")` | MAD | ↑ | Résultat de l'activité, après amortissements | CGNC / PCG, SIG |
| `OPERATING_MARGIN` | Marge d'exploitation | `SAFE_DIV(RUB("OPERATING_RESULT"), FAM("REVENUE"))` | % | ↑ | Rentabilité de l'activité, après amortissements | CGNC / PCG, SIG |
| `NET_MARGIN` | Marge nette | `SAFE_DIV(RUB("NET_RESULT"), FAM("REVENUE"))` | % | ↑ | Ce qui reste au groupe pour 100 MAD de CA | CGNC / PCG |
| `PAYROLL_RATIO` | Charges de personnel / CA | `SAFE_DIV(FAM("PERSONNEL"), FAM("REVENUE"))` | % | ↓ | Poids de la masse salariale | Pratique de contrôle de gestion |
| `EXTERNAL_RATIO` | Charges externes / CA | `SAFE_DIV(FAM("EXTERNAL"), FAM("REVENUE"))` | % | ↓ | Poids des achats de services et de la sous-traitance | Pratique de contrôle de gestion |
| `OVERHEAD_RATIO` | Frais de structure / CA | `SAFE_DIV(RUB("SUPPORT_CHARGES"), FAM("REVENUE"))` | % | ↓ | Poids des BU support (services centraux) — **question 2** | Pratique des cabinets (analyse des coûts de structure) |
| `COST_COVERAGE` | Taux de couverture des charges | `SAFE_DIV(RUB("INCOME"), RUB("CHARGES"))` | % | ↑ | Au-dessus de 100 %, les produits couvrent toutes les charges | Pratique de contrôle de gestion |
| `BREAK_EVEN` | Point mort (CA) | `SAFE_DIV(RUB("CHARGES") - GRP("VARIABLE_COSTS"), 1 - SAFE_DIV(GRP("VARIABLE_COSTS"), FAM("REVENUE")))` | MAD | ↓ | CA à atteindre pour couvrir toutes les charges — **question 3** | Analyse coût-volume-profit (manuels de contrôle de gestion) |
| `BUDGET_VARIANCE` | Écart budgétaire global | `RUB("NET_RESULT") - REF(RUB("NET_RESULT"))` | MAD | ↑ | Écart du résultat net avec la version de référence | Pratique budgétaire |
| `REVENUE_VARIANCE` | Écart de CA en % | `SAFE_DIV(FAM("REVENUE") - REF(FAM("REVENUE")), REF(FAM("REVENUE")))` | % | ↑ | Avance ou retard du CA sur le budget | Pratique budgétaire |
| `BUDGET_EXECUTION` | Taux d'exécution budgétaire (charges) | `SAFE_DIV(RUB("CHARGES"), REF(RUB("CHARGES")))` | % | = 100 % | Part du budget de charges consommée | Pratique budgétaire, secteur public et associatif |
| `FORECAST_ACCURACY` | Précision des prévisions | `1 - SAFE_DIV(ABS(RUB("NET_RESULT") - REF(RUB("NET_RESULT"))), ABS(REF(RUB("NET_RESULT"))))` | % | ↑ | À lire en comparant une version d'atterrissage (référence) au réalisé | Pratique de prévision (FP&A) |
| `DSO` | Délai de recouvrement clients | `SAFE_DIV(DRV("RECEIVABLES"), FAM("REVENUE")) * DAYS()` | jours | ↓ | Nombre de jours de CA en attente d'encaissement (si l'inducteur existe) | Analyse financière (BFR) |
| `REVENUE_PER_FTE` | Chiffre d'affaires par ETP | `SAFE_DIV(FAM("REVENUE"), DRV("FTE"))` | MAD par ETP | ↑ | Productivité apparente du personnel | Pratique de contrôle de gestion |

### 3.2 Enseignement supérieur — 14 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `REVENUE_PER_STUDENT` | Chiffre d'affaires par étudiant | `SAFE_DIV(FAM("REVENUE"), DRV("STUDENTS"))` | MAD par étudiant | ↑ | Recette moyenne par étudiant inscrit | OCDE, *Regards sur l'éducation* (dépense par étudiant) |
| `COST_PER_STUDENT` | Coût complet par étudiant | `SAFE_DIV(RUB("CHARGES"), DRV("STUDENTS"))` | MAD par étudiant | ↓ | Toutes les charges rapportées à l'effectif | OCDE, *Regards sur l'éducation* |
| `PEDAGOGICAL_COST_PER_STUDENT` | Coût pédagogique par étudiant | `SAFE_DIV(GRP("PEDAGOGICAL_COST"), DRV("STUDENTS"))` | MAD par étudiant | ↓ | Enseignants permanents et vacataires, par étudiant | Pratique des établissements (connaissance des coûts) |
| `COST_PER_TEACHING_HOUR` | Coût par heure dispensée | `SAFE_DIV(GRP("PEDAGOGICAL_COST"), DRV("TEACHING_HOURS"))` | MAD par heure | ↓ | Coût moyen d'une heure d'enseignement | Pratique des établissements |
| `HOURS_PER_STUDENT` | Heures par étudiant | `SAFE_DIV(DRV("TEACHING_HOURS"), DRV("STUDENTS"))` | heures | = | Volume d'enseignement reçu par étudiant | Descriptifs de formation |
| `STUDENTS_PER_TEACHER` | Étudiants par enseignant (ETP) | `SAFE_DIV(DRV("STUDENTS"), DRV("TEACHER_FTE"))` | ratio | = | Taux d'encadrement | OCDE, *Regards sur l'éducation* (ratio élèves/enseignant) |
| `PERMANENT_HOURS_SHARE` | Part des heures assurées par des permanents | `SAFE_DIV(DRV("PERMANENT_HOURS"), DRV("TEACHING_HOURS"))` | % | ↑ | Dépendance aux vacataires | Référentiels d'évaluation de l'enseignement supérieur (HCERES, ANEAQ) |
| `VACATION_COST_SHARE` | Part des vacations dans le coût pédagogique | `SAFE_DIV(GRP("VACATIONS"), GRP("PEDAGOGICAL_COST"))` | % | = | Poids des vacations dans le coût pédagogique | Pratique des établissements |
| `FILL_RATE` | Taux de remplissage des promotions | `SAFE_DIV(DRV("STUDENTS"), DRV("CAPACITY"))` | % | ↑ | Effectif rapporté aux places ouvertes | Pratique des établissements |
| `NEW_ENROLMENT_SHARE` | Part des nouveaux inscrits | `SAFE_DIV(DRV("NEW_ENROLLED"), DRV("STUDENTS"))` | % | = | Renouvellement de l'effectif | Pratique des établissements |
| `RETENTION_RATE` | Taux de rétention | `SAFE_DIV(DRV("RE_ENROLLED"), DRV("RE_ENROLLABLE"))` | % | ↑ | Étudiants qui poursuivent l'année suivante | OCDE ; référentiels HCERES, ANEAQ |
| `SUCCESS_RATE` | Taux de réussite | `SAFE_DIV(DRV("GRADUATES"), DRV("EXAM_CANDIDATES"))` | % | ↑ | Diplômés rapportés aux candidats | OCDE ; référentiels HCERES, ANEAQ |
| `PROGRAM_MARGIN` | Marge par filière | `SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))` | % | ↑ | Même formule que la marge d'EBITDA, lue **par BU (filière)** | Pratique des cabinets (rentabilité par programme) |
| `TUITION_COLLECTION_RATE` | Taux de recouvrement des frais de scolarité | `SAFE_DIV(DRV("FEES_COLLECTED"), GRP("TUITION"))` | % | ↑ | Part des frais facturés effectivement encaissée | Pratique des établissements |

### 3.3 Santé et cliniques — 12 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `BED_OCCUPANCY` | Taux d'occupation des lits | `SAFE_DIV(DRV("PATIENT_DAYS"), DRV("BEDS") * DAYS())` | % | ↑ | Journées réalisées rapportées aux journées possibles | OMS ; ANAP, Hospi Diag |
| `AVERAGE_LENGTH_OF_STAY` | Durée moyenne de séjour | `SAFE_DIV(DRV("PATIENT_DAYS"), DRV("ADMISSIONS"))` | jours | ↓ | Durée moyenne d'une hospitalisation | OMS ; OCDE, *Panorama de la santé* |
| `BED_TURNOVER` | Taux de rotation des lits | `SAFE_DIV(DRV("ADMISSIONS"), DRV("BEDS"))` | ratio | ↑ | Nombre de patients accueillis par lit sur la période | OMS |
| `REVENUE_PER_BED` | Chiffre d'affaires par lit | `SAFE_DIV(FAM("REVENUE"), DRV("BEDS"))` | MAD par lit | ↑ | Productivité de la capacité installée | ANAP, Hospi Diag |
| `REVENUE_PER_PATIENT_DAY` | Chiffre d'affaires par journée | `SAFE_DIV(FAM("REVENUE"), DRV("PATIENT_DAYS"))` | MAD par journée | ↑ | Recette moyenne d'une journée d'hospitalisation | Pratique des cliniques |
| `COST_PER_PATIENT_DAY` | Coût par journée d'hospitalisation | `SAFE_DIV(RUB("CHARGES"), DRV("PATIENT_DAYS"))` | MAD par journée | ↓ | Coût complet d'une journée | ATIH, études nationales de coûts (ENC) |
| `REVENUE_PER_CARE_ACT` | CA par consultation ou acte | `SAFE_DIV(GRP("CARE_REVENUE"), DRV("CONSULTATIONS") + DRV("PROCEDURES"))` | MAD par acte | ↑ | Recette moyenne des consultations et actes | Pratique des cliniques |
| `CONSUMABLES_RATIO` | Consommables médicaux / CA | `SAFE_DIV(GRP("MEDICAL_CONSUMABLES"), FAM("REVENUE"))` | % | ↓ | Poids des médicaments et consommables | ANAP, Hospi Diag |
| `NURSING_PAYROLL_RATIO` | Personnel soignant / CA | `SAFE_DIV(GRP("NURSING_PAYROLL"), FAM("REVENUE"))` | % | ↓ | Poids de la masse salariale soignante | ANAP, Hospi Diag |
| `FTE_PER_BED` | ETP par lit | `SAFE_DIV(DRV("FTE"), DRV("BEDS"))` | ratio | = | Intensité en personnel de la capacité installée | OMS ; ANAP |
| `ER_VISITS_PER_DAY` | Passages aux urgences par jour | `SAFE_DIV(DRV("ER_VISITS"), DAYS())` | quantité | = | Activité quotidienne des urgences | Pratique des cliniques |
| `THIRD_PARTY_SHARE` | Part des tiers payants | `SAFE_DIV(DRV("THIRD_PARTY_REVENUE"), FAM("REVENUE"))` | % | = | Dépendance aux organismes payeurs (AMO, mutuelles, assurances) | ANAM, rapports sur l'assurance maladie obligatoire |

### 3.4 Services — 6 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `UTILIZATION_RATE` | Taux d'activité facturable | `SAFE_DIV(DRV("BILLABLE_HOURS"), DRV("AVAILABLE_HOURS"))` | % | ↑ | Part du temps disponible facturée | Pratique des sociétés de conseil |
| `AVERAGE_DAILY_RATE` | Taux journalier moyen | `SAFE_DIV(FAM("REVENUE"), DRV("BILLED_DAYS"))` | MAD par jour | ↑ | Prix moyen d'une journée facturée | Pratique des sociétés de conseil |
| `PAYROLL_PER_BILLABLE_HOUR` | Coût salarial par heure facturable | `SAFE_DIV(FAM("PERSONNEL"), DRV("BILLABLE_HOURS"))` | MAD par heure | ↓ | Coût de production d'une heure vendue | Pratique des sociétés de services |
| `SUBCONTRACTING_RATIO` | Sous-traitance / CA | `SAFE_DIV(GRP("SUBCONTRACTING"), FAM("REVENUE"))` | % | = | Dépendance à la sous-traitance | Pratique de contrôle de gestion |
| `BACKLOG_COVER` | Couverture du carnet de commandes | `SAFE_DIV(DRV("BACKLOG"), SAFE_DIV(FAM("REVENUE"), MONTHS()))` | mois | ↑ | Mois d'activité déjà sécurisés | Pratique des cabinets |
| `VALUE_ADDED_PER_FTE` | Valeur ajoutée par ETP | `SAFE_DIV(RUB("VALUE_ADDED"), DRV("FTE"))` | MAD par ETP | ↑ | Richesse créée par salarié | CGNC / PCG, SIG |

### 3.5 Commerce — 6 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `COMMERCIAL_MARGIN_RATE` | Taux de marge commerciale | `SAFE_DIV(RUB("GROSS_MARGIN"), FAM("REVENUE"))` | % | ↑ | Marge sur les marchandises vendues | CGNC / PCG, SIG |
| `REVENUE_PER_SQM` | CA par m² | `SAFE_DIV(FAM("REVENUE"), DRV("AREA"))` | MAD par m² | ↑ | Productivité des surfaces de vente | Pratique de la distribution |
| `AVERAGE_BASKET` | Panier moyen | `SAFE_DIV(FAM("REVENUE"), DRV("TICKETS"))` | MAD par ticket | ↑ | Montant moyen d'un achat | Pratique de la distribution |
| `REVENUE_PER_STORE` | CA par point de vente | `SAFE_DIV(FAM("REVENUE"), DRV("STORES"))` | MAD par magasin | ↑ | Performance moyenne du réseau | Pratique de la distribution |
| `STOCK_TURNOVER` | Rotation des stocks | `SAFE_DIV(FAM("PURCHASES"), DRV("INVENTORY"))` | ratio | ↑ | Nombre de renouvellements du stock sur la période | Analyse financière (BFR) |
| `DAYS_OF_INVENTORY` | Stock en jours d'achats | `SAFE_DIV(DRV("INVENTORY"), FAM("PURCHASES")) * DAYS()` | jours | ↓ | Durée de couverture du stock | Analyse financière (BFR) |

### 3.6 Industrie — 6 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `MATERIAL_COST_RATIO` | Coût matière / CA | `SAFE_DIV(FAM("PURCHASES"), FAM("REVENUE"))` | % | ↓ | Poids des consommations de matières | Pratique industrielle |
| `UNIT_COST` | Coût de revient unitaire | `SAFE_DIV(RUB("CHARGES"), DRV("UNITS_PRODUCED"))` | MAD par unité | ↓ | Coût complet d'une unité produite | Comptabilité analytique (méthode des coûts complets) |
| `CAPACITY_UTILIZATION` | Taux d'utilisation des capacités | `SAFE_DIV(DRV("UNITS_PRODUCED"), DRV("CAPACITY_UNITS"))` | % | ↑ | Production rapportée à la capacité | Pratique industrielle (TRS) |
| `SCRAP_RATE` | Taux de rebut | `SAFE_DIV(DRV("SCRAP_UNITS"), DRV("UNITS_PRODUCED"))` | % | ↓ | Part de la production non conforme | Pratique qualité (Lean, Six Sigma) |
| `ENERGY_RATIO` | Énergie / CA | `SAFE_DIV(GRP("ENERGY"), FAM("REVENUE"))` | % | ↓ | Poids de la facture énergétique | Pratique industrielle |
| `VALUE_ADDED_PER_FTE_IND` | Valeur ajoutée par ETP (industrie) | `SAFE_DIV(RUB("VALUE_ADDED"), DRV("FTE"))` | MAD par ETP | ↑ | Productivité du travail | CGNC / PCG, SIG |

### 3.7 Immobilier — 6 fiches

| Code | Libellé | Formule | Unité | Sens | Lecture | Référence |
|---|---|---|---|---|---|---|
| `FINANCIAL_OCCUPANCY` | Taux d'occupation financier | `SAFE_DIV(FAM("REVENUE"), DRV("POTENTIAL_RENT"))` | % | ↑ | Loyers facturés rapportés aux loyers possibles | EPRA, *Best Practices Recommendations* |
| `PHYSICAL_OCCUPANCY` | Taux d'occupation physique | `SAFE_DIV(DRV("LET_AREA"), DRV("AREA"))` | % | ↑ | Surface louée rapportée à la surface totale | EPRA |
| `RENT_PER_SQM` | Loyer moyen au m² | `SAFE_DIV(FAM("REVENUE"), DRV("LET_AREA"))` | MAD par m² | ↑ | Niveau de loyer obtenu | EPRA |
| `NON_RECOVERABLE_RATIO` | Charges non récupérées / loyers | `SAFE_DIV(GRP("NON_RECOVERABLE"), FAM("REVENUE"))` | % | ↓ | Charges restant à la charge du bailleur | EPRA (ratio de coûts) |
| `MAINTENANCE_PER_SQM` | Maintenance au m² | `SAFE_DIV(GRP("MAINTENANCE"), DRV("AREA"))` | MAD par m² | = | Effort d'entretien du patrimoine | Pratique de la gestion immobilière |
| `NOI_MARGIN` | Marge d'exploitation immobilière | `SAFE_DIV(RUB("EBITDA"), FAM("REVENUE"))` | % | ↑ | Revenu net d'exploitation rapporté aux loyers | EPRA |

**Total : 69 fiches** (19 transversales, 14 enseignement supérieur, 12 santé, 6 par autre secteur) pour un
minimum demandé de 61. Sur les 15 indicateurs affichés dans la page KPI depuis la v0.5.2, 13 sont repris avec
la même valeur. Les 2 autres (masse salariale par étudiant, masse salariale par heure) sont remplacés par le
coût pédagogique par étudiant et par heure, plus justes car ils comptent les vacataires et excluent le
personnel administratif.

Les références citent des sources publiques **sans en recopier le texte** (PRD EX-K01). Les seuils
indicatifs sont laissés vides en version 1 : ils dépendent trop du contexte de chaque établissement ; ils pourront
être saisis comme cibles par entité (EX-K03).

## 4. Questions au propriétaire

1. **Postes propres à un plan comptable** (vacations, consommables médicaux, soignants…). Les codes diffèrent
   d'un holding à l'autre.
   - **(1a) Recommandé** : des **groupes de postes** nommés (`GRP`), préréglés pour les plans types et modifiables
     dans Paramètres › KPI ;
   - (1b) des codes de poste écrits directement dans les formules (à réécrire pour chaque holding).
2. **Frais de structure**.
   - **(2a) Recommandé** : charges des BU marquées « support » (services centraux) ;
   - (2b) charges externes + impôts et taxes + autres charges.
3. **Point mort** : il faut séparer charges variables et fixes, ce que les données ne disent pas.
   - **(3a) Recommandé** : charges variables = groupe `VARIABLE_COSTS` (achats consommés par défaut, modifiable) ;
   - (3b) retirer le point mort de la version 1.
4. **Signes** : montants de familles et de postes positifs pour leur nature, soldes signés (§1). **Recommandé** tel
   quel ; l'autre choix (tout en convention de résultat, charges négatives) oblige à écrire `-FAM("PERSONNEL")`.
5. **Découpage de la phase 7** (comme la phase 6) :
   - **v0.8.0** : langage de formules, bibliothèque validée, page KPI calculée à partir des fiches (fiche détaillée
     de chaque KPI) ;
   - **v0.8.1** : éditeur de KPI personnalisés, groupes de postes, cibles et références par entité ;
   - **v0.8.2** : recherche assistée par le navigateur, import et export de KPI en JSON (schéma et modèle vierge).
