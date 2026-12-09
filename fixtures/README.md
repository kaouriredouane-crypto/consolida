# fixtures/ — données de référence (anonymisées)

## pedagogique/
| Fichier | Rôle |
|---|---|
| `Budget_Pedagogique_PoleSante_ANONYMISE.xlsx` | Référence de la **méthode statistique** (Médecine, Dentaire, Pharmacie ; ancien et nouveau descriptif ; grille de taux par grade ; stages en séances ; retenue à la source par majoration). Onglets de saisie : `01_Paramètres`, `02_Hypothèses`, `03_Maquettes`, `04_Effectifs`. Onglets de calcul : `05_Moteur`, `06_Synthèse`, `07_Tableau_de_bord`, `08_Coût_pédagogique`. |
| `Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx` | Référence de la **méthode nominative** (une ligne par élément × intervenant × plage de groupes ; référentiel des enseignants ; service contractuel des permanents ; calendrier mensuel ; scénarios de statut). Onglets de saisie : `PARAMETRES`, `MAQUETTE`. Onglets de calcul : `GROUPES`, `VOLUME`, `VALEUR`, `PERMANENTS`, `VACATAIRES`, `DASHBOARD`, `COÛT PÉDAGOGIQUE`. |
| `expected_results.json` | Valeurs **calculées par Excel** (copiées des valeurs mises en cache dans les fichiers), à reproduire par `consolida-core` : Santé, scénario central, onglet `06_Synthèse` (4 tableaux : `indicateurs`, `par_nature`, `par_promotion`, `par_maquette` ; étiquettes corrigées le 04/12/2026, valeurs inchangées) ; Architecture, onglet `DASHBOARD`, filtres « Tous ». Tolérances : 1 MAD, 0,1 h, 1e-4 pour les ratios. |

### Anonymisation
- Les noms des intervenants ont été remplacés par des codes `ENS-001`… `ENS-023`, partout : cellules, valeurs en cache et textes des hypothèses. Le remplacement est **injectif**, donc toutes les recherches (INDEX, MATCH, SUMIFS) donnent exactement les mêmes résultats qu'avant.
- Les métadonnées d'auteur ont été effacées. Les formules, les mises en forme, les graphes et les valeurs en cache sont conservés.

### Points d'attention pour la rétro-analyse (phase 5)
- Dans le fichier Architecture, les intervenants de l'onglet `MAQUETTE` et ceux du référentiel de `PARAMETRES` (lignes 51 et suivantes) **ne portent pas les mêmes codes**, ce qui est hérité de l'exemple d'origine. C'est probablement pour cela que le « coût permanents valorisé » vaut 0 dans `DASHBOARD`. Pour la concordance, reproduis le comportement d'Excel. À l'import, l'application doit cependant **signaler en avertissement** chaque intervenant affecté qui est absent du référentiel, et proposer de le relier.
- Les hypothèses H1 à H12 (onglet `PARAMETRES`, section 6) documentent les conventions métier du fichier Architecture. Lis-les avant de coder.

## demo/
Le générateur déterministe du holding fictif « Groupe Atlas Éducation & Santé » (ARCHITECTURE §11) est écrit en Rust dans `crates/consolida-core/src/demo/` (phase 0 bis). Tous les noms sont inventés.

## import/
Fichiers d'import « difficiles », **entièrement fictifs**, générés par `node scripts/make-import-fixtures.mjs`
(phase 2). Ils sont importés par les tests Playwright (`web/e2e/import.spec.ts`) et relus par les tests Vitest.

| Fichier | Difficulté couverte |
|---|---|
| `budget_ua_med_mois_en_colonnes.xlsx` | Titre fusionné au-dessus de l'en-tête (ligne 4), mois sans année (« Sept »… « Août ») d'un exercice qui commence en septembre, montants saisis en texte (« 86 000,00 », « (142 000) », « -12 500 DH »), colonne « Total » à ignorer, ligne « Total général » à rapprocher, un poste sans correspondance (618500), deuxième onglet. |
| `realise_cc_colonne_periode_cp1252.csv` | CSV Windows-1252 (accents), séparateur « ; », colonnes entité / BU / période « 01/2027 », montants « 2 450 000,00 » et « (395 200,25) », tentative d'injection `=cmd\|…` et formule `=1+1` (stockées comme texte, jamais évaluées). |
| `atterrissage_ub_arc_mois_en_lignes.ods` | OpenDocument, mois en lignes (« sept-26 »), une colonne par poste (« 7111 Frais de scolarité »). |
| `budget_cc_hos_trimestres.xls` | Ancien format Excel 97-2003, trimestres T1 à T4 répartis sur leurs mois au centime près. |
| `inducteurs_ua_trimestres.xlsx` | Inducteurs d'activité (v0.3.1) : titre, trimestres T1 à T4, un inducteur de flux (heures, réparti sur les mois) et un inducteur de niveau (effectif, recopié sur chaque mois), un inducteur reconnu par son seul libellé. |
| `taux_de_change_2026_2027.csv` | Taux de change (v0.3.1) : CSV UTF-8 avec BOM, en-têtes en français, types de taux « Moyen », « Clôture », « Budget », périodes « 07/2026 » et « juil-26 », taux à virgule. |
| `registre_immobilisations.csv` | Registre des immobilisations (v1.7.0) : CSV UTF-8 avec BOM, en-têtes en français, dates « jj/mm/aaaa », durées en années et en mois, un bien linéaire, un dégressif et un bien cédé. Données fictives. |
| `structure_groupe.xlsx` | Structure (v0.3.1) : onglet « Entités » (une entité nouvelle, une mise à jour), onglet « BU » rattachant deux BU à la nouvelle entité. |
| `balance_ua_debit_credit.xlsx` | Balance comptable (v1.0.2) : exercice « 2026-2027 » au-dessus de l'en-tête, colonnes « DEBIT » et « CREDIT », comptes de bilan (classes 1 à 5) à écarter, un crédit sur un compte de charge, ligne « TOTAL » de débits et crédits. |

> ⚠️ Règle C3 de CLAUDE.md : aucune donnée réelle dans ce dossier, ni ailleurs dans le dépôt.
