# ARCHITECTURE — Consolida

Ce document décrit le **comment**. Le **quoi** est dans `PRD.md`. Les choix de ce document sont figés (CLAUDE.md, C4). Toute évolution passe par une PR qui le met à jour, avec l'accord du propriétaire.

---

## 1. Vue d'ensemble

```
┌─────────────────────────────── Application Tauri (bureau) ───────────────────────────────┐
│  WebView : interface React/TS (shadcn, ECharts, TanStack)                                 │
│        │  IPC typé (commandes en liste blanche, types générés depuis Rust)                │
│  ┌─────▼──────────────────────── src-tauri (Rust) ────────────────────────────────┐       │
│  │ app-shell : commandes, sessions, verrouillage, gestion des fichiers .cbh       │       │
│  │ storage   : SQLCipher, migrations, dépôts (repositories), sauvegardes          │       │
│  │ security  : Argon2id, enveloppes de clés, rôles et permissions, journal chaîné │       │
│  │ import    : lecture du fichier → structure normalisée (via l'interface)        │       │
│  │ share     : serveur axum en lecture seule, instantanés chiffrés, sidecar       │       │
│  │             cloudflared                                                        │       │
│  │ consolida-core (crate pure) : consolidation, écarts, KPI, pédagogie, scénarios │       │
│  └────────────────────────────────────────────────────────────────────────────────┘       │
└───────────────────────────────────────────────────────────────────────────────────────────┘
          consolida-core est aussi compilé en WASM → mode démonstration navigateur,
          tests Playwright, visualiseur de partage (mobile)
```

### Principe clé : un seul cœur, trois usages
`consolida-core` ne fait **aucune entrée-sortie** : il reçoit des structures, renvoie des structures. On l'utilise :
1. en natif dans Tauri (production) ;
2. en **WASM** dans le **mode démonstration navigateur** (`pnpm dev:web`), où un adaptateur `MockBackend` remplace l'IPC et charge les données de démonstration, ce qui permet de développer et de tester l'interface dans le cloud sans compiler Tauri ;
3. en WASM dans le **visualiseur de partage**, pour recalculer les filtres simples sur l'instantané.

## 2. Structure du dépôt

```
/
├─ CLAUDE.md                      règles permanentes
├─ CHANGELOG.md
├─ docs/                          PRD, ARCHITECTURE, DESIGN, PLAN, GUIDE_UTILISATEUR (phase 9)
├─ release-notes/vX.Y.Z.md        note de version, en français
├─ fixtures/
│  ├─ pedagogique/                fichiers Excel anonymisés + expected_results.json
│  └─ demo/                       générateur et jeux de démonstration (fictifs)
├─ crates/
│  └─ consolida-core/             cœur métier, pur Rust (+ cible wasm32)
│     ├─ src/model/               types du domaine
│     ├─ src/money.rs             Money (i64 centimes), arrondis, plus grand reste
│     ├─ src/consolidation/       périmètre, agrégation, éliminations, répartitions, couverture
│     ├─ src/variance/            écarts, volume/prix/mix, atterrissage
│     ├─ src/kpi/                 langage de formules (analyse lexicale et syntaxique, évaluation)
│     ├─ src/pedagogy/            moteurs statistique et nominatif, calendrier, scénarios
│     └─ tests/                   invariants (proptest), concordance avec les fixtures
├─ src-tauri/
│  ├─ src/commands/               commandes IPC (une par cas d'usage)
│  ├─ src/storage/                SQLCipher, migrations SQL, repositories
│  ├─ src/security/               crypto, authentification, permissions, audit
│  ├─ src/backup/                 planificateur de sauvegardes, rotation
│  ├─ src/share/                  serveur axum, instantanés, tunnel
│  ├─ binaries/                   sidecars cloudflared (par triple cible)
│  ├─ capabilities/               permissions Tauri minimales
│  └─ tauri.conf.json
├─ web/                           interface (React + Vite)
│  ├─ src/app/                    routes et mises en page
│  ├─ src/features/<module>/      setup, import, dashboard, pedagogy, kpi, share, admin
│  ├─ src/components/ui/          shadcn, personnalisé selon DESIGN.md
│  ├─ src/components/charts/      enveloppes ECharts (cascade, carte de chaleur, mini-courbe…)
│  ├─ src/backend/                interface Backend + TauriBackend + MockBackend (WASM)
│  ├─ src/i18n/                   fr.json, en.json
│  ├─ src/styles/                 jetons de design (variables CSS), thèmes
│  └─ e2e/                        tests Playwright + captures de référence
├─ viewer/                        visualiseur de partage (page unique, Vite avec vite-plugin-singlefile)
└─ .github/workflows/             ci.yml, release.yml, release-officielle.yml
```

## 3. Modèle de données (SQLCipher)

Conventions : clés primaires `INTEGER` ; `code TEXT UNIQUE` pour les objets métier ; dates ISO-8601 ; **montants en centimes `INTEGER`** ; heures en centièmes d'heure `INTEGER` ; `created_at`, `created_by`, `updated_at`, `updated_by` partout ; suppression logique (`deleted_at`) pour les objets métier.

### 3.1 Méta et sécurité
| Table | Colonnes clés |
|---|---|
| `meta` | schema_version, app_version, project_mode (`FULL`\|`PEDAGOGY`), holding_name, consolidation_currency, created_at |
| `key_envelope` | kind (`PASSWORD`\|`RECOVERY`), kdf_params (JSON Argon2id), salt, nonce, wrapped_key *(cette table vit dans l'en-tête du fichier, voir §6.1)* |
| `app_user` | login, display_name, password_hash (Argon2id), role, is_active, failed_attempts, locked_until, must_change_password |
| `user_scope` | user_id, entity_id NULL, bu_id NULL (portée) |
| `audit_log` | seq, ts, user_id, action, object_type, object_id, before_json, after_json, prev_hash, hash |
| `setting` | key, value_json |

### 3.2 Structure
| Table | Colonnes clés |
|---|---|
| `entity` | code, name, sector, currency, fy_start_month, ownership_pct (bps), in_scope_from, in_scope_to, active |
| `business_unit` | code, name, entity_id, budget_type (`CHARGES`\|`PRODUITS`\|`MIXTE`), role (`PRODUCTIVE`\|`SUPPORT`), owner, active |
| `axis` / `axis_value` / `bu_axis` | jusqu'à 3 axes ; rattachement BU → valeur |
| `entity_group` / `entity_group_member` | regroupements enregistrés |
| `account` | code, parent_id, level (1..3), label_fr, label_en, nature (`PRODUIT`\|`CHARGE`), mgmt_family, cgnc_ref, sort |
| `mapping_rule` | entity_id, priority, match_type (`EXACT`\|`PREFIX`\|`REGEX`\|`RANGE`), match_on (`CODE`\|`LABEL`), pattern, account_id |
| `currency_rate` | from, to, period (AAAA-MM), rate_type (`AVG`\|`CLOSE`\|`BUDGET`), rate (décimal stocké en texte) |
| `driver_unit` | code, label, unit, agg_mode (`SUM`\|`AVG`\|`LAST`), sector |
| `threshold` | scope (défaut, poste, entité), pct_bps, abs_cents, logic (`AND`\|`OR`) |
| `allocation_key` / `allocation_rule` / `allocation_target` | clé (inducteur, chiffre d'affaires ou pourcentages fixes), BU source, cibles, ordre de cascade |
| `ic_rule` | entity_id, account_id, partner_entity_id NULL, partner_from_column |

> **Stockage retenu en v0.2.2 (migration 2)** : les référentiels de paramétrage ci-dessus, à l'exception de `entity` et `business_unit`, sont conservés dans une table unique `catalog(kind, key, sort, data)` où `data` est l'enregistrement sérialisé en JSON (mêmes champs que les colonnes listées). Ces référentiels sont petits (quelques centaines de lignes) et toujours lus en entier par `consolida-core`, qui en assure seul la validation et l'intégrité référentielle (un poste utilisé par une règle, un flux ou un seuil ne peut pas être supprimé ; cascade de répartition sans boucle). Les montants restent des entiers (centimes, points de base) et les taux du texte décimal. Les données (§3.3) gardent des tables à colonnes typées. Avant toute conversion de format, une copie « Avant conversion du format » est faite dans les sauvegardes manuelles (EX-F07).

### 3.3 Données
| Table | Colonnes clés |
|---|---|
| `version` | code, kind, label, fiscal_year, base_version_id, fx_rate_type, status, locked_at, locked_by |
| `version_entity_status` | version_id, entity_id, status, submitted_by, validated_by |
| `import_batch` | kind, file_name, file_sha256, sheet, profile_id, mode (`ADD`\|`REPLACE`), rows_read, rows_imported, totals_json, status, cancelled_at |
| `import_profile` | name, signature (en-têtes hachés), config_json |
| `fact_amount` | version_id, entity_id, bu_id, account_id, period (AAAA-MM), amount_cents, currency, partner_entity_id NULL, batch_id, source_ref (onglet!ligne) |
| `fact_driver` | version_id, entity_id, bu_id NULL, driver_unit_id, period, value_milli, batch_id, source_ref |
| `comment` | version_id, entity_id, bu_id, account_id, period, parent_id, author_id, body, is_key_message, status |
| `saved_view` | name, owner_id, config_json, shared |
| `kpi_definition` | code, sector, label_fr, label_en, formula, unit, direction, interpretation_fr, interpretation_en, reference, is_builtin |
| `kpi_target` | kpi_id, entity_id, period, target, benchmark |
| `share_link` | token_hash, scope_json, channel (`LAN`\|`TUNNEL`\|`FILE`), pin_hash, expires_at, revoked_at |
| `share_access_log` | share_id, ts, ip, success |

> **Note (v0.3.0, phase 2)** : comme la structure et les référentiels, les faits stockent les **codes** (version, entité, BU, poste) et non des identifiants ; les versions sont, pour l'instant, des enregistrements du `catalog` (`kind = version`), avec un indicateur `locked` (le workflow de soumission et de verrouillage arrive en phase 3). `import_batch` porte un résumé (`summary_json`) et `fact_amount` le numéro de ligne source (`source_row`), le code et le libellé d'origine, et `superseded_by` : un import en mode `REPLACE` ne supprime rien, il marque les faits remplacés, ce qui rend l'annulation exacte. Le classeur est lu par l'interface (SheetJS, dans un Web Worker) et envoyé au cœur sous forme de grille de textes ; toute la détection, la lecture des montants et les contrôles sont faits par `consolida-core::import`.

> **Note (v0.3.1)** : les inducteurs importés sont des faits de `fact_amount` (valeur en centièmes dans `cents`, code de l'inducteur dans `account`) portés par un lot `kind = DRIVERS` ; `Repository::active_facts(kind, version)` sépare montants et inducteurs. Les profils d'import sont des enregistrements du `catalog` (`kind = IMPORT_PROFILE`, clé = nom en minuscules) qui gardent les en-têtes du fichier et la configuration des étapes 2 à 5 ; la table `import_profile` prévue plus haut n'est pas utilisée. Les imports de taux, d'entités et de BU (`import::table`) écrivent directement dans les référentiels et la structure, avec un lot sans faits (`kind = RATES | ENTITIES | BUS`) pour l'historique et l'audit ; ils ne sont pas annulables. Les modèles Excel sont construits par l'interface (SheetJS) et enregistrés par la commande Tauri `file_save` (boîte de dialogue ouverte côté Rust, `.xlsx` seulement, 50 Mo au plus).

Index obligatoires : `fact_amount(version_id, period, entity_id, bu_id, account_id)`, `fact_amount(batch_id)`, `fact_driver(version_id, period, driver_unit_id)`.

### 3.4 Pédagogie (mode `PEDAGOGY`, également disponible pour la passerelle)
| Table | Colonnes clés |
|---|---|
| `ped_program` | code (filière), entity_id, label, detail_level (`STATISTICAL`\|`NOMINATIVE`), rate_mode, tuition_fee_cents |
| `ped_session_type` | code (CM, APP, TD, TP, ATELIER, STAGE, EVAL…), label, group_mode (`WHOLE`\|`BY_SIZE`), max_group_size, opening_threshold, amphi_capacity |
| `ped_session_type_program` | surcharge par filière (enseignants par groupe, taille…) |
| `ped_curriculum` | code, program_id, label (« Nouveau 2026 »), version_tag, imported_batch_id |
| `ped_curriculum_line` | curriculum_id, year, semester_cursus, semester_budget, code, module, element, is_internship, credits, hours_by_type_json (centièmes d'heure) |
| `ped_cohort` | program_id, level, label, active, headcount, curriculum_id |
| `ped_teacher` | code, display_name (chiffré au niveau de la ligne, masquable), status, pay_mode, monthly_net_cents, hourly_net_cents, days_per_week, grade, start_date |
| `ped_rate_grid` | grade, attachment (filière ou « Toutes »), session_type, rate_cents NULL (= non autorisé), weight_by_program_json |
| `ped_assignment` | curriculum_line_id, cohort_id, teacher_id, group_from, group_to, hours_override |
| `ped_calendar` | entity_id, program_id NULL, month_index (1..12), month (AAAA-MM), effective_weeks, semester_parity (`ODD`\|`EVEN`\|`NONE`), internship_weight |
| `ped_params` | scope (entité ou filière), key, value (taux de retenue, méthode, stages, surveillance, mois de salaire, taux de charges, seuils de service, cibles…) |
| `ped_scenario` | code, label, base, overrides_json |
| `ped_bridge_mapping` | ped_category, account_id |

## 4. Interface ↔ Rust (IPC)

- Une commande par cas d'usage, regroupées derrière **une seule commande Tauri `rpc`** (choix de la phase 1) : la requête est l'énumération Rust `Request` (`#[serde(tag = "cmd")]`), qui est la **liste blanche** ; toute autre commande est refusée à la désérialisation. Le même `Workspace` sert le bureau (fichier SQLCipher) et le mode navigateur (WASM, mémoire). Les opérations sur fichiers (`project_choose_new`, `project_choose_open`, `backup_*`) sont des commandes Tauri à part : les **dialogues sont ouverts côté Rust**, la WebView ne transmet jamais de chemin.
- Types générés vers TypeScript avec **`ts-rs`** (choix de la phase 0 ; `cargo test -p consolida-core --features ts` écrit `web/src/backend/generated/`, vérifié en CI) ; erreurs typées `AppError { code, message_key, details }`, avec un `message_key` traduit par l'interface.
- **Chaque commande vérifie la session et la permission** avant d'agir (fonction `require(perm, scope)`), puis journalise si elle écrit.
- **Import** : la lecture du fichier (SheetJS) se fait **dans l'interface**, dans un Web Worker, pour bénéficier de la richesse de SheetJS. L'interface envoie au Rust une structure normalisée `ImportPayload { rows: Vec<RawRow>, context, mapping }`, que Rust **revalide entièrement** (types, bornes, droits) avant d'écrire. Limites : taille du fichier ≤ 100 Mo, lignes ≤ 2 millions, cellule ≤ 32 Ko.
- Requêtes de consolidation : `consolidate_query(ConsolidationRequest)` renvoie un `ResultCube` (lignes, colonnes, valeurs, métadonnées de couverture, références de remontée). Un cache mémoire est indexé par le hachage de la requête et invalidé à chaque écriture.

## 5. Cœur métier (`consolida-core`)

### 5.1 Argent et arrondis
- `Money(i64)` en centimes ; opérations sans débordement (`checked_*`) ; `Rate` = `rust_decimal::Decimal`.
- Répartition proportionnelle → méthode du **plus grand reste** (Hamilton) : on calcule les parts exactes en Decimal, on prend la partie entière en centimes, puis on distribue les centimes restants aux plus grands restes. La somme des parts est exactement égale au total.
- Les pourcentages et ratios se calculent en Decimal, puis sont arrondis uniquement à l'affichage.

> **Note (v0.4.1)** : le circuit des versions ne crée pas de table. Les statuts par entité (`BROUILLON`, `SOUMIS`, `VALIDE`) sont dans l'enregistrement `version` du `catalog` (champ `statuses`), avec `locked` et la version de référence (`reference`) ; ils ne changent que par les commandes du circuit (`setEntityStatus`, `lockVersion`, `unlockVersion`), jamais par une sauvegarde de référentiel. Les commentaires sont des enregistrements du `catalog` (`kind = COMMENT`, clé = identifiant sur 10 chiffres) ; la table `comment` prévue plus haut n'est pas utilisée. La duplication copie chaque lot actif de la version source dans un nouveau lot (mode `ADD`) en gardant numéros de ligne et codes source. Les écarts, l'atterrissage et le volume / mix / prix sont calculés par `consolidation::analysis` et `consolidation::vpm` à partir des requêtes de consolidation.

### 5.2 Consolidation (algorithme)
Entrée : `ConsolidationRequest { perimeter, period_range, versions[], mode, allocation: bool, display_currency, dims }`.
1. **Sélection des faits** du périmètre et des périodes (mois civils), pour chaque version.
2. **Conversion** dans la devise d'affichage (type de taux de la version) ; on conserve la référence du taux utilisé.
3. **Agrégation** selon les dimensions demandées (poste, rubrique, famille, entité, BU, axe, mois…).
4. Si `mode = CONSOLIDATED` : **éliminations**.
   - Construire les paires (A→B, B→A) sur `partner_entity_id` (ou les règles `ic_rule`), par période et par version, **les deux entités étant dans le périmètre**. Un flux vers une entité hors périmètre n'est pas éliminé.
   - Montant éliminé = min(|produit déclaré par A envers B|, |charge déclarée par B envers A|), selon la convention de signe ; l'écart va sur la ligne système `IC_DIFF`.
   - Produire le **tableau de réciprocité**.
5. Si `allocation = true` : **répartitions** en cascade, dans l'ordre (`allocation_rule.order`) : le montant des BU support est réparti entre les cibles au prorata de la clé, avec le plus grand reste. Les lignes réparties sont marquées `ALLOCATED_IN` et `ALLOCATED_OUT`.
6. **Couverture** : pour chaque nœud agrégé, compter les BU par type budgétaire effectif (présence de produits, de charges, ou des deux, dans la version) ; calculer `margin_complete_scope` sur les seules BU complètes ; isoler `unallocated_costs` et `unmatched_revenue`.
7. **Références de remontée** : chaque cellule du cube porte un `DrillKey` qui permet de retrouver les faits sources.

**Mise en œuvre (v0.4.0, module `consolidation::`)** :
- Convention de signe du moteur : chaque montant est signé selon son effet sur le résultat (produit +, charge −) ; les faits restent stockés tels qu'importés (charges positives).
- Pas de devise d'affichage distincte : tout est converti dans la devise du holding. Type de taux : celui de la version (`fx_rate_type`), sinon budget pour les budgets et scénarios, moyen pour le réalisé et l'atterrissage ; un taux absent pour le mois est remplacé par le dernier taux connu du même type et signalé (`RATE_FALLBACK`), un taux introuvable exclut les montants et est signalé (`RATE_MISSING`).
- Éliminations : pour chaque (version, mois, vendeur, acheteur) dont les deux entités sont dans le périmètre, m = min(|produit|, |charge|) est éliminé des deux côtés (réparti sur les lignes au plus grand reste) ; les restes sont reclassés sur `IC_DIFF` (le résultat ne change pas). Statut de réciprocité : rapproché, sous le seuil (seuil de l'entité vendeuse, sinon défaut), au-dessus du seuil.
- Répartitions : on répartit le **résultat net** de la BU support, sur la ligne dédiée `ALLOCATED` (« Charges de structure réparties »), calculé sur tout le holding puis filtré au périmètre ; bases calculées sur la même période et la même version que l'affichage (mois par mois quand le mois est une dimension). Une clé sans base laisse le montant à la source (`EMPTY_KEY`).
- Remontée : `drill(query, version, key)` rend les lignes (fait importé avec lot, ligne et taux ; élimination ; reclassement ; répartition reçue ou donnée), 500 au plus, les plus fortes d'abord, avec le total exact.
- Cache : le jeu de faits préparé (codes internés, faits triés par version et mois) et les 64 derniers cubes sont gardés en mémoire par le service ; ils sont vidés par toute écriture journalisée et au verrouillage du fichier.

### 5.3 Écarts et atterrissage
- Sens favorable ou défavorable : `PRODUIT` (réalisé > budget est favorable) ; `CHARGE` (réalisé > budget est défavorable).
- **Volume, prix et mix** (avec un inducteur rattaché au poste via la définition d'un KPI « prix unitaire ») : effet volume = (V_réel − V_budget) × P_budget ; effet prix = (P_réel − P_budget) × V_réel ; effet mix calculé au niveau du détail, quand il y a plusieurs sous-segments. La somme des effets est égale à l'écart total (testé).
- Atterrissage : les méthodes A, B et C (PRD EX-V04) sont implémentées comme des fonctions pures sur les séries mensuelles.

### 5.4 Langage de formules des KPI (sûr, sans `eval`)
Grammaire (analyse descendante récursive) :
```
expr    := term (('+'|'-') term)*
term    := factor (('*'|'/') factor)*
factor  := NUMBER | '(' expr ')' | func | '-' factor
func    := ACC '(' sel ')' | FAM '(' ident ')' | DRV '(' ident ')' | RUB '(' ident ')'
         | PREV '(' expr ')' | YTD '(' expr ')' | AVG '(' expr ')' | SAFE_DIV '(' expr ',' expr ')'
sel     := code | code '*'            -- poste exact ou préfixe
```
Exemples : `SAFE_DIV(FAM("CA"), DRV("EFF_ETU"))` (chiffre d'affaires par étudiant) ; `SAFE_DIV(DRV("JOURNEES"), DRV("LITS") * DAYS())` (taux d'occupation).
Validation à la saisie (codes existants, types), division par zéro → `None` (affiché « n.d. »).

### 5.5 Moteur pédagogique
> **Les formules des fichiers `fixtures/pedagogique/*.xlsx` font foi.** Avant de coder, rétro-analyse les onglets moteur : `05_Moteur` (blocs A et suivants) et `06_Synthèse` pour le fichier Santé ; `GROUPES`, `VOLUME`, `VALEUR`, `PERMANENTS`, `VACATAIRES`, `DASHBOARD` et `COÛT PÉDAGOGIQUE` pour le fichier Architecture. Documente chaque règle retrouvée dans `crates/consolida-core/src/pedagogy/RULES.md`, avec la cellule Excel d'origine, avant de l'implémenter.

Pipeline commun :
1. **Effectifs** des promotions (ajustés par le scénario).
2. **Groupes par nature** : `WHOLE` → 1 groupe (ou ⌈effectif ÷ capacité d'amphi⌉ si la capacité est > 0) ; `BY_SIZE` → ⌈effectif ÷ taille maximale⌉, avec le seuil d'ouverture ; × nombre d'enseignants par groupe si la nature l'exige (APP).
3. **Heures à dispenser** = heures du descriptif × groupes (× enseignants).
4. **Ventilation** permanents/vacataires :
   - Statistique : part de vacataires (plafonnée) appliquée aux heures d'enseignement ;
   - Nominatif : selon le statut de l'intervenant affecté à chaque plage de groupes (groupe de fin = 99 → jusqu'au dernier groupe ; heures assurées = heures × nombre de groupes de la plage, bornées aux groupes existants).
5. **Valorisation** :
   - Vacations : heures × taux (taux retenu par filière et par nature en statistique ; taux propre à l'intervenant, ou taux par défaut pour « À pourvoir », en nominatif) ;
   - Stages : séances × taux par séance et par groupe (ou heures × taux) ; conversion heures ↔ séances (heures par semaine, séances par semaine) ;
   - Surveillance : heures d'évaluation × ⌈effectif ÷ étudiants par surveillant⌉ × taux ;
   - Retenue à la source (décision du 04/12/2026, conforme aux fichiers de référence) : `MAJORATION` → retenue = net × taux ; `BRUT` → retenue = net × taux ÷ (1 − taux), soit coût = net ÷ (1 − taux) ; application aux stages selon le paramètre ;
   - Permanents (nominatif) : coût annuel = salaire × nombre de mois × (1 + charges) ; heures contractuelles = jours × heures par jour × semaines × mois de service, au prorata de la date d'entrée ; coût horaire = coût annuel ÷ heures contractuelles ; valorisation pédagogique = heures × coût horaire ; coût décaissé = quote-part du salaire ; heures complémentaires au-delà du seuil.
6. **Mensualisation** par le calendrier (semaines effectives ÷ semaines du semestre ; stages selon les poids des mois).
7. **Synthèses** : tous les indicateurs de `06_Synthèse` et de `DASHBOARD`.
8. **Scénarios** : surcharges appliquées en amont ; résultats comparés à la base.

Test obligatoire `pedagogy_matches_excel_fixtures` : on importe les onglets de saisie des deux fichiers, on calcule, et on compare à `expected_results.json` (tolérance 1 MAD, 0,1 h, ratios à 1e-4).

## 6. Sécurité

### 6.1 Format du fichier `.cbh`
- Il s'agit d'une base **SQLCipher** (AES-256, avec les paramètres par défaut de SQLCipher 4).
- Une **clé de données** aléatoire de 256 bits ouvre la base. Elle est stockée **enveloppée** dans un en-tête placé à côté. **Choix de la phase 1** : `.cbh` = conteneur zip non compressé contenant `header.json` (format, version, enveloppes) et `db.sqlcipher`. À l'ouverture, la base est extraite dans une **copie de travail chiffrée** (dossier local de l'application, purgé au démarrage) ; après chaque modification, le conteneur est réécrit de façon atomique (fichier temporaire puis renommage). Limites anti-bombe zip à la lecture.
  - enveloppe MOT DE PASSE : clé dérivée par Argon2id (m = 64 Mio, t = 3, p = 1, paramètres stockés), puis XChaCha20-Poly1305 ;
  - enveloppe RÉCUPÉRATION : même principe, à partir de la clé de récupération (256 bits d'entropie, encodée en base32 : 52 caractères en 13 groupes de 4).
  - Les données additionnelles authentifiées (AAD) de chaque enveloppe lient son type et son propriétaire : une enveloppe ne peut pas être déplacée vers un autre compte.
  - Le mode démonstration du navigateur utilise des paramètres Argon2id allégés (aucune donnée réelle).
- Les comptes des utilisateurs secondaires : chaque utilisateur a sa propre enveloppe (dérivée de son mot de passe). La création ou la suppression d'un utilisateur ajoute ou supprime son enveloppe. Une réinitialisation par l'administrateur crée une nouvelle enveloppe, avec un mot de passe temporaire à changer.
- La clé reste en mémoire dans un `Zeroizing<[u8;32]>`, et est effacée au verrouillage.

### 6.2 Authentification et session
- Connexion = déverrouillage de l'enveloppe de l'utilisateur ; échecs → délai exponentiel (1 s, 2 s, 4 s… plafonné à 5 minutes), tenu en mémoire par identifiant (la copie du fichier n'est freinée que par Argon2id).
- Verrouillage après inactivité : la clé est effacée, l'écran de verrouillage s'affiche, et le mot de passe est redemandé.

### 6.3 Permissions
- `Permission` (énumération) × portée (`Scope::{All, Entities(..), Bus(..)}`) ; matrice du PRD §13.1 codée **en un seul endroit** (`consolida-core/src/security/permissions.rs`) et testée table par table. L'interface reçoit la liste des droits de la session pour **masquer** ce qui est interdit ; le cœur refuse et journalise toute tentative.
- Les données sensibles (salaires et taux individuels, noms) sont filtrées **dans Rust** avant l'envoi à l'interface.

### 6.4 Journal d'audit chaîné
`hash = SHA-256(prev_hash || seq || ts || user || action || object || before || after)`. La commande `audit_verify` recalcule la chaîne et signale la première rupture.

### 6.5 Durcissement de Tauri
- CSP : `default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost; object-src 'none'; frame-ancestors 'none'`.
- Les capacités se limitent à : dialogue d'ouverture et d'enregistrement de fichier, système de fichiers **limité aux chemins choisis par l'utilisateur**, ouverture d'une URL dans le navigateur système (liste blanche : uniquement les recherches préparées de la bibliothèque de KPI), sidecar `cloudflared` (arguments figés).
- Aucune exécution de commande arbitraire ; aucun chargement distant.

## 7. Sauvegardes
- Une tâche Rust vérifie toutes les 3 minutes un compteur de modifications (`dirty`) ; si des modifications existent, elle fait une copie cohérente (API `sqlite3_backup` sur la base chiffrée, c'est-à-dire une copie chiffrée) vers `dossier_sauvegarde/<projet>/auto/AAAAMMJJ-HHMMSS.cbh.bak`, accompagnée de l'en-tête.
- Rotation (PRD EX-B02) appliquée après chaque sauvegarde. Les sauvegardes manuelles vont dans `manuel/` et ne sont jamais supprimées.
- Restauration : ouverture de la sauvegarde avec le mot de passe en vigueur à la date de la sauvegarde. Une sauvegarde de l'état courant est faite avant de restaurer.

## 8. Partage
- **Instantané** : l'interface demande à Rust `share_snapshot(scope)` ; Rust produit un `Snapshot` (cubes précalculés pour les pages et vues choisies, métadonnées, charte, avec les noms masqués) en JSON, le compresse, puis le **chiffre** en XChaCha20-Poly1305 avec une clé aléatoire `K`.
- **Serveur LAN** : `axum` écoute sur l'adresse IP locale, sur un port aléatoire. Il sert le visualiseur (`viewer/` en fichier unique) et l'instantané chiffré à `/s/<token>`. L'URL partagée a la forme `http://<ip>:<port>/s/<token>#k=<K en base64url>`. Le fragment n'est **jamais envoyé** au serveur. Le visualiseur déchiffre avec `@noble/ciphers` (pur JS, compatible avec un contexte HTTP non sécurisé), après la saisie du PIN : le PIN est vérifié côté serveur (haché avec Argon2id, 5 essais maximum, puis blocage), et le serveur ne délivre le bloc chiffré qu'après un PIN valide.
- **Tunnel** : `cloudflared tunnel --url http://127.0.0.1:<port>` (quick tunnel, sans compte), lancé comme sidecar. L'URL `https://*.trycloudflare.com` est extraite de la sortie du processus. Le tunnel s'arrête à l'expiration, à la révocation ou à la fermeture de l'application.
- **Fichier figé** : `viewer` + instantané chiffré, intégrés dans un seul `.html`. Le déchiffrement utilise une clé dérivée du code (Argon2id en WASM, ou PBKDF2 avec 600 000 itérations via `@noble/hashes`).
- **Réalisé en v0.9.0 (fichier figé)** : l'instantané (`ShareSnapshot`, `web/src/features/share/snapshot-types.ts`) est assemblé par l'interface à partir des documents d'export (`XPage`) déjà calculés par le cœur, avec les montants mis en forme comme à l'écran (aucun calcul, C6) ; le cœur le **scelle** (`consolida-core::share`) : enveloppe texte `CSHARE1.<en-tête>.<chiffré>` (base64url), en-tête JSON `{v, kdf, iter, salt, nonce, created, expires}` authentifié comme données associées, contenu compressé zlib puis chiffré en XChaCha20-Poly1305, clé = PBKDF2-HMAC-SHA256 (600 000 itérations, sel aléatoire de 16 octets) du code normalisé. Le code (12 caractères parmi 31, environ 59 bits) est généré par le cœur, montré une fois, jamais enregistré. Le registre des partages (`ShareRecord`) est stocké dans le fichier projet. Le visualiseur est construit par `vite-plugin-singlefile` et intégré à l'application par le module virtuel `virtual:share-viewer` ; l'enveloppe est placée dans `<script id="consolida-share" type="application/x-consolida-share">`. L'expiration est vérifiée par le visualiseur avec l'horloge du lecteur (indicative).
- **Réalisé en v0.9.1 (Wi-Fi local)** : le cœur (`consolida-core::share::lan`) génère la clé aléatoire de 32 octets, le jeton d'URL (16 octets, 22 caractères base64url), le PIN de 6 chiffres (tirage sans biais, PIN triviaux refusés) et son hachage Argon2id (m = 19 Mio, t = 2, p = 1), ainsi que la matrice du QR code (`qrcodegen`, correction M), dessinée en SVG par l'interface. L'enveloppe est la même, avec `kdf: "KEY"` (`iter` 0, sel vide). `ShareService::share_lan_create` enregistre le partage (sans clé, jeton ni PIN) et rend ces secrets à la coquille seulement. La crate **`consolida-share-server`** (axum 0.8, tokio) porte un `Hub` en mémoire (partages servis, compteurs d'échecs, accès en attente) et le routeur : `GET /s/{jeton}` (visualiseur ou 410 « Lien expiré »), `GET /s/{jeton}/info` (`ACTIVE`, `BLOCKED` ou 410 `EXPIRED`), `POST /s/{jeton}/open {"pin"}` (200 enveloppe, 401 avec essais restants, 423 bloqué, 400 corps invalide, 410) ; corps limité à 256 octets, vérification du PIN dans `spawn_blocking` avec un compteur des vérifications en cours (impossible de dépasser 5 essais en parallèle), CSP `default-src 'none'` + `connect-src 'self'`. La coquille Tauri (`src-tauri/src/commands/share.rs`) démarre un serveur par adresse choisie (port 0), l'arrête quand plus rien n'est servi ou que le projet change, et enregistre les accès dans le projet toutes les 5 s (`share_record_accesses`, qui exige une session ouverte sans compter comme activité ; en cas d'échec les accès sont remis dans le `Hub`). Commandes : `share_network`, `share_lan_create`, `share_list` (statut `STOPPED` pour un partage Wi-Fi qui n'est plus servi, par exemple après un redémarrage) ; la révocation et le déblocage passent par `rpc` (`shareRevoke`, `shareUnblock`) et sont répercutés sur le `Hub`. Le visualiseur est livré par la construction `tauri` de l'interface sous le nom `share-viewer.txt`, lu par `asset_resolver` (le suffixe `.txt` évite le traitement des pages HTML et de leur CSP par Tauri). Tests de bout en bout contre le vrai serveur via l'exemple `lan_fixture`.
- **Réalisé en v0.9.2 (tunnel)** : réglage `SHARE_TUNNEL/settings` dans le catalogue du projet (`share_settings`, `share_set_tunnel`, réservé à `ManageUsers` = Administrateur groupe, avertissement obligatoire pour activer, journalisé). `share_tunnel_create` refuse si le réglage est éteint ou si l'expiration dépasse 24 h, puis réutilise le scellement Wi-Fi (canal `TUNNEL`). `ServedShare.tunnel` cloisonne les canaux : `start` (adresse Wi-Fi) ne sert que les partages Wi-Fi, `start_tunnel` (127.0.0.1) que les partages Internet et lit l'adresse du lecteur dans `Cf-Connecting-Ip`. Module `consolida-share-server::tunnel` : lancement de `cloudflared tunnel --no-autoupdate --url http://127.0.0.1:<port>` (arguments fixes, `CREATE_NO_WINDOW` sous Windows), lecture de l'URL `https://<nom>.trycloudflare.com` dans stdout/stderr, arrêt par `Drop`. La coquille (`src-tauri/src/commands/share_tunnel.rs`) cherche `cloudflared(.exe)` à côté de l'exécutable (`externalBin`), garde un processus par partage et les ferme à l'expiration (tâche des accès, toutes les 5 s), à la révocation, à la désactivation du réglage et à la fermeture. Commandes : `share_tunnel_available`, `share_tunnel_create`. Binaire : `scripts/fetch-cloudflared.sh <cible>` (version 2026.11.1, SHA-256 épinglés ; universel macOS par `lipo`), ajouté au paquet par `--config src-tauri/tauri.tunnel.conf.json` dans les seuls workflows de Release (la CI ordinaire n'en a pas besoin).

## 9. Interface
- Couche `Backend` (interface TypeScript), avec deux implémentations : `TauriBackend` (production) et `MockBackend` (démonstration et tests, avec le cœur en WASM et les données de démonstration en mémoire). Le choix se fait au démarrage via `import.meta.env.VITE_BACKEND`.
- Requêtes via TanStack Query (clés = requêtes de consolidation sérialisées).
- Tableaux : TanStack Table + Virtual (100 000 lignes et plus), colonnes figées, regroupement, et totaux calculés **par le cœur**, jamais par l'interface.
- Graphes : composants maison au-dessus d'ECharts (`WaterfallChart`, `Heatmap`, `TrendChart`, `KpiCard`, `Sparkline`, `BarRanked`, `ScatterBubble`, `ScenarioCompare`), avec les thèmes de DESIGN.md.
- Exports : `features/export` (PDF via une route d'impression dédiée `/print/...` + `window.print`/`print_to_pdf` de la WebView quand c'est disponible, `pdf-lib` sinon ; PPTX via pptxgenjs ; XLSX via SheetJS).

## 10. Intégration continue et livraison
- `ci.yml` : `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, `cargo deny check`, construction WASM de `consolida-core` (`scripts/build-wasm.sh` : `cargo build --target wasm32-unknown-unknown` + `wasm-bindgen`, choix de la phase 0 à la place de `wasm-pack`), `pnpm lint`, `pnpm typecheck`, `pnpm test`, `pnpm test:e2e` (Playwright, captures à 1440 × 900 et 390 × 844, en thème clair et sombre, publiées en artefact), contrôle des licences des dépendances JavaScript livrées (`scripts/check-licenses.mjs`, basé sur `pnpm licenses` : MIT, Apache-2.0, BSD-2/3-Clause, ISC, MPL-2.0, 0BSD, Zlib, Unicode, CC0-1.0, Unlicense ; OFL-1.1 pour les polices uniquement) ; intégrité de SheetJS embarqué (`vendor/sheetjs/`) comparé à l'archive officielle.
- `release.yml` (sur `main`) : `tauri-apps/tauri-action` pour `windows-latest` → installeur NSIS + zip portable (l'exécutable autonome, la WebView2 étant présente sur Windows 10 et 11) ; zip du code source (`git archive`) ; captures ; note de version → `softprops/action-gh-release`, ou création de la Release par la tauri-action.
- `release-officielle.yml` (`workflow_dispatch`) : matrice `windows-latest`, `macos-latest` (cibles `aarch64` et `x86_64`, ou universelle), `ubuntu-22.04` (AppImage, .deb).
- Sidecar `cloudflared` : téléchargé **pendant la CI** depuis les Releases officielles de Cloudflare, à une version figée, avec une **vérification SHA-256** figée dans le workflow, puis placé dans `src-tauri/binaries/cloudflared-<triple>`. Il n'est jamais téléchargé à l'exécution.

## 11. Données de démonstration
Générateur déterministe (graine fixe), écrit en Rust dans `crates/consolida-core/src/demo/` (choix de la phase 0 bis : les chiffres affichés par la maquette sont ainsi calculés par le cœur, règle C6) et exposé par `demo_snapshot` (commande Tauri et WASM) : le holding « Groupe Atlas Éducation & Santé » (fictif). Entités : Université A (exercice de septembre à août ; BU Médecine, Pharmacie, Ingénierie, Services centraux en SUPPORT), Université B (BU Architecture, Commerce), Clinique C (exercice civil ; BU Hospitalisation, Consultations), et Holding (BU Siège en SUPPORT, frais de gestion refacturés). Les flux internes comportent 1 écart de réciprocité volontaire. On y trouve une BU qui n'a que des charges, une BU qui n'a que des produits, des inducteurs (effectifs, lits, journées, ETP, m²), 24 mois de budget, de réalisé et de N-1, ainsi qu'un atterrissage. Tous les noms sont inventés.
