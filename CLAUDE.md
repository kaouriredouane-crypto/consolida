# CLAUDE.md — Consolida

> Ce fichier contient les règles permanentes du projet. Relis-le **intégralement au début de chaque session**, avant toute action.
> Documents de référence, à lire dans cet ordre : `docs/PRD.md` (quoi), `docs/ARCHITECTURE.md` (comment), `docs/DESIGN.md` (rendu), `docs/PLAN.md` (où on en est).
> En cas de contradiction : CLAUDE.md > PLAN.md > ARCHITECTURE.md > DESIGN.md > PRD.md. Signale toute contradiction au propriétaire au lieu de la trancher en silence.

---

## 0. Qui est le propriétaire du projet et comment il travaille

- Le propriétaire est contrôleur de gestion groupe (13 ans d'expérience, Maroc). Il est **expert métier**, mais **pas développeur**.
- **Il n'a ni terminal, ni Claude Desktop, ni environnement de développement.** Il dispose uniquement d'un navigateur : claude.ai/code (cette session cloud) et github.com.
- Conséquences, **non négociables** :
  1. Ne lui demande **jamais** d'exécuter une commande, d'installer un outil, de modifier un fichier à la main ou d'ouvrir une console.
  2. Tout ce qui doit être compilé, testé ou empaqueté l'est **dans cette session cloud ou dans GitHub Actions**.
  3. Il reçoit chaque livraison sous forme de **GitHub Release** (installeur, zip portable, zip du code source, captures d'écran, note de version en français), qu'il télécharge depuis son navigateur.
  4. Ses seules actions sur GitHub sont : fusionner une Pull Request (un clic), lancer le workflow « Version officielle » (un clic dans l'onglet Actions), télécharger une Release, déposer un fichier par glisser-déposer.
  5. Communique avec lui **en français**, sans jargon inutile. Quand une décision lui revient, présente 2 ou 3 options numérotées avec ta recommandation.

## 1. Le produit en une phrase

Consolida est une application de bureau **100 % locale et gratuite** (Windows, macOS, Linux). Elle consolide et suit les budgets d'un holding multi-entités et multi-business units (budget, réalisé, atterrissage), avec un mode spécialisé « Budget pédagogique » pour l'enseignement supérieur. Elle produit des tableaux de bord et des reportings au niveau des Big Four et de McKinsey, avec un design premium et moderne.

## 2. Contraintes absolues (aucune exception sans accord écrit du propriétaire)

| # | Règle |
|---|---|
| C1 | **Gratuité totale.** Aucune API payante, aucun SaaS, aucun abonnement, aucune clé d'API. Uniquement des dépendances sous licence permissive : MIT, Apache-2.0, BSD, ISC, MPL-2.0, Zlib, Unicode. **Interdit** : GPL/AGPL dans le binaire distribué, licences « commercial », Highcharts, AG Grid Enterprise, Handsontable, amCharts payant, etc. **Exception validée le 28/11/2026** : la licence SIL OFL-1.1 est autorisée pour les **polices embarquées uniquement** (Inter, Geist). **Exceptions validées le 06/12/2026** : Geist Mono (chiffres du style « Instrument de précision ») et **Source Serif 4** (police de titres à empattements du style « Éditorial de cabinet »), sous la même licence OFL-1.1, embarquées. **Exception validée le 02/12/2026** : les licences de domaine public de SQLite (« blessing ») et WTFPL sont autorisées pour le **seul composant `sqlcipher-src`** (SQLCipher, imposé par §4). Vérifie la licence de **chaque** nouvelle dépendance (`cargo deny` et `license-checker` en CI). |
| C2 | **Local d'abord.** Aucune donnée ne quitte la machine, sauf les deux cas suivants, déclenchés explicitement par l'utilisateur : (a) le partage par tunnel, qui ne transmet qu'un instantané chiffré ; (b) l'ouverture du navigateur système sur une recherche web de KPI. Pas de télémétrie, pas de rapport de plantage distant, pas de police ni de script chargé depuis un CDN. Tout est embarqué. |
| C3 | **Aucune donnée réelle dans le dépôt.** Seuls les fichiers de `fixtures/`, déjà anonymisés, et les données de démonstration générées sont autorisés. Ne demande jamais au propriétaire de déposer un fichier réel. Si un fichier non anonymisé apparaît, signale-le immédiatement et ne le committe pas. |
| C4 | **Pile technique figée** (§4). Ne la change pas, n'ajoute pas de framework concurrent. Pour ajouter une bibliothèque, justifie-la dans le PR (rôle, licence, taille, alternative écartée). |
| C5 | **Argent = entiers.** Les montants sont stockés et calculés en **centimes (i64)**, ou en `rust_decimal` pour les calculs intermédiaires (taux, répartitions), puis arrondis par la règle du « plus grand reste » pour que **la somme des parties égale le total au centime près**. Jamais de `f32` ni de `f64` pour l'argent. Les heures sont stockées en centièmes d'heure (i64). **Exception validée le 04/12/2026** : dans le module pédagogique, les heures sont stockées en **dix-millièmes d'heure** (i64), car les descriptifs de référence ont des heures fractionnaires et le centième ferait sortir la concordance de la tolérance (RULES.md §4.3). |
| C6 | **Une seule source de vérité pour les calculs** : la crate Rust `consolida-core`, pure, sans entrées-sorties, compilée en natif (pour Tauri) et en WASM (pour le mode démonstration navigateur, les tests de l'interface et le visualiseur de partage). L'interface **n'effectue aucun calcul métier**. Elle affiche, filtre et met en forme. |
| C7 | **Tests obligatoires.** Une phase n'est terminée que si tous les tests passent en CI : invariants comptables (§6), concordance avec les fichiers Excel de référence (`fixtures/pedagogique/expected_results.json`), tests de l'interface avec Playwright (PC et mobile, thème clair et sombre). |
| C8 | **Sécurité par défaut** (§7). Tout ce qui affaiblit la sécurité doit être une option désactivée par défaut, documentée et confirmée par l'utilisateur. |
| C9 | **Aucun texte en dur dans l'interface.** Tous les libellés passent par i18n (`fr` par défaut, `en`), avec une structure prête pour l'arabe (de droite à gauche). |
| C10 | **Design premium non négociable.** Aucun écran n'est terminé tant que la checklist de finition de `docs/DESIGN.md` §9 n'est pas entièrement cochée. |

## 3. Comment tu travailles dans ce dépôt (protocole de session)

À **chaque** session :

1. Lis CLAUDE.md, puis la section « Journal d'avancement » de `docs/PLAN.md`, pour savoir où on en est.
2. Annonce au propriétaire, en 3 à 5 lignes, ce que tu vas faire dans cette session (la phase et les tâches).
3. Travaille sur une branche `claude/phase-<n>-<sujet>` (si la session cloud impose un autre nom de branche, ce nom prévaut ; le titre de la PR indique alors la phase). Fais des commits petits et explicites (§8).
4. Avant de conclure, lance la suite de tests disponible dans l'environnement cloud (au minimum `cargo test -p consolida-core`, `pnpm test`, et `pnpm test:e2e` si le navigateur est disponible).
5. Ouvre ou mets à jour la **Pull Request**, avec un résumé en français, la liste de contrôle des critères d'acceptation de la phase, et les captures d'écran si l'interface a changé.
6. Mets à jour `docs/PLAN.md` : coche les tâches faites, ajoute une entrée datée au Journal d'avancement (ce qui est fait, ce qui reste, risques, décisions prises).
7. Mets à jour `CHANGELOG.md`, en français.
8. Termine par un message au propriétaire qui dit : (a) ce qui a été fait ; (b) **ce qu'il doit faire, en un clic**, par exemple « fusionne la PR #12 ; la Release v0.3.0 sera prête dans environ 20 minutes » ; (c) ce qu'il doit tester dans la Release.

Règles de conduite :
- Si une tâche dépasse la session, découpe-la et laisse un état propre et compilable, avec les tests au vert.
- Ne « simplifie » jamais une exigence du PRD sans le signaler. Si une exigence est irréalisable gratuitement ou en local, arrête-toi et propose des options.
- N'invente pas de règle métier. Si le PRD, l'ARCHITECTURE ou les fichiers de `fixtures/` ne tranchent pas, pose la question au propriétaire, avec ta recommandation.
- Les formules Excel de `fixtures/pedagogique/*.xlsx` **font foi** pour le moteur pédagogique. Rétro-analyse-les : onglets `05_Moteur` pour le fichier Santé, `VOLUME`, `VALEUR` et `PERMANENTS` pour le fichier Architecture.

## 4. Pile technique figée

| Couche | Choix |
|---|---|
| Coquille de bureau | **Tauri 2** (Rust), avec des *capabilities* minimales |
| Cœur métier | Crate Rust `consolida-core` (pure, natif et WASM via `wasm-bindgen`) |
| Stockage | **SQLite chiffrée (SQLCipher)** via `rusqlite` avec la fonctionnalité `bundled-sqlcipher-vendored-openssl` ; migrations versionnées (`refinery` ou maison) |
| Cryptographie | `argon2` (Argon2id), `chacha20poly1305` ou `aes-gcm` (RustCrypto), `rand_core`/`getrandom`, `zeroize` ; côté web : `@noble/ciphers` et `@noble/hashes` |
| Serveur de partage local | `axum` en lecture seule, embarqué, démarré à la demande |
| Tunnel | binaire **`cloudflared`** embarqué comme *sidecar* Tauri, en mode « quick tunnel » (sans compte) |
| Interface | **React 18 + TypeScript (strict) + Vite**, routeur TanStack Router (ou React Router), état serveur TanStack Query, état local Zustand |
| UI | **Tailwind CSS + shadcn/ui (Radix)**, icônes **Lucide**, polices **Inter** (et Geist en option), embarquées et servies en local |
| Tableaux | **TanStack Table** + TanStack Virtual |
| Graphes | **Apache ECharts** (rendu canvas, thèmes clair et sombre personnalisés) |
| Import et export Excel | **SheetJS Community Edition** (`xlsx`, empaqueté en local, pas de CDN) ; lecture ODS et CSV ; écriture xlsx |
| Export PDF | Rendu d'une vue d'impression dédiée, puis export PDF par la WebView (impression en PDF) ; à défaut, `pdf-lib` |
| Export PowerPoint | **pptxgenjs**, avec des graphes natifs PowerPoint |
| i18n | `i18next` + `react-i18next` (`fr`, `en`) |
| Tests | Rust : `cargo test`, `proptest` ; web : **Vitest** ; de bout en bout et captures : **Playwright** (Chromium) contre le mode démonstration navigateur (cœur en WASM) |
| Qualité | `clippy -D warnings`, `rustfmt`, ESLint, Prettier, `tsc --noEmit`, `cargo deny`, `license-checker` |
| Gestionnaire de paquets | **pnpm** (espace de travail) |
| Intégration continue | **GitHub Actions** (voir §5) |

## 5. Construction et livraison (sans terminal pour le propriétaire)

- L'environnement cloud de Claude Code sert à **développer et tester** : Rust, Node, WASM, Playwright. La compilation complète de Tauri pour Windows, macOS et Linux se fait **uniquement dans GitHub Actions**.
- Si une dépendance système manque dans le cloud (par exemple webkit2gtk), ne bloque pas : teste `consolida-core` et l'interface (mode navigateur), et laisse la CI compiler l'application.
- Workflows à créer en phase 0 :
  - `ci.yml` (à chaque push ou PR) : lint, tests Rust, tests web, Playwright (captures en artefact), vérification des licences.
  - `release.yml` (à chaque push sur `main`) : lit la version dans `src-tauri/tauri.conf.json`. Si le tag `v<version>` n'existe pas, construit **Windows seulement** (installeur NSIS `.exe` + **zip portable** contenant l'exécutable), joint le **zip du code source**, les **captures Playwright** et la **note de version** (`release-notes/v<version>.md`), puis crée la Release et le tag.
  - `release-officielle.yml` (`workflow_dispatch`, déclenché d'un clic par le propriétaire) : même chose, pour **Windows, macOS (universel ou arm64 + x64) et Linux (AppImage + .deb)**.
- **Quota GitHub Actions gratuit sur un dépôt privé** (environ 2 000 minutes par mois ; Windows compte double, macOS dix fois) : utilise des caches (`Swatinem/rust-cache`, store pnpm). Ne lance jamais macOS dans `ci.yml`.
- Les applications ne sont **pas signées** (gratuité). La note de version rappelle la procédure de premier lancement (Windows : « Informations complémentaires » puis « Exécuter quand même » ; macOS : Réglages Système → Confidentialité et sécurité → « Ouvrir quand même »).
- Chaque phase terminée = un incrément de version (voir `docs/PLAN.md`) + une Release.

## 6. Invariants comptables (à tester en permanence, avec `proptest` quand c'est pertinent)

1. Σ BU d'une entité = total de l'entité, pour chaque poste, période et version.
2. Σ entités du périmètre = agrégation brute.
3. Agrégation brute − éliminations = consolidation. Les éliminations sont équilibrées : produit éliminé = charge éliminée, l'écart de réciprocité étant isolé sur une ligne dédiée, jamais absorbé en silence.
4. Une répartition ne crée ni ne détruit aucun centime : Σ montants répartis = montant source.
5. Conversion de devises : chaque montant converti est traçable (taux, date, type de taux).
6. Marges : une marge n'est calculée que sur le périmètre qui a des produits **et** des charges ; l'indicateur de couverture est toujours renvoyé avec la marge.
7. Pédagogie : les résultats de `fixtures/pedagogique/expected_results.json` sont reproduits à **1 MAD et 0,1 h** près.
8. Toute valeur affichée est traçable jusqu'à ses lignes sources (identifiant du lot d'import et numéro de ligne).
9. Une version verrouillée est immuable. Toute tentative d'écriture échoue et est journalisée.

## 7. Sécurité (résumé ; le détail est dans ARCHITECTURE.md §6)

- Le fichier projet `.cbh` est une base SQLCipher. La clé maîtresse aléatoire est enveloppée par une clé dérivée du mot de passe (Argon2id) **et** par la clé de récupération. Sans l'un des deux, aucun accès.
- Utilisateurs et rôles internes au fichier ; mots de passe hachés en Argon2id ; verrouillage automatique après 10 minutes d'inactivité (paramétrable) ; ralentissement progressif après des échecs de connexion.
- Le journal d'audit est **chaîné par hachage** (chaque entrée contient le hachage de la précédente) ; une vérification d'intégrité est disponible dans l'interface.
- Tauri : CSP stricte (`default-src 'self'`), aucun plugin `shell` exposé à la WebView, commandes IPC sur liste blanche avec validation des entrées, pas d'`eval`, pas de `dangerouslySetInnerHTML`.
- Import : limites de taille (100 Mo par défaut), protection contre les bombes zip et XML, formules jamais évaluées, macros ignorées.
- Export CSV et Excel : neutralisation des injections de formules (cellules commençant par `=`, `+`, `-`, `@`, tabulation ou retour chariot).
- Données personnelles (loi 09-08, CNDP) : salaires et taux individuels visibles par les seuls rôles Administrateur groupe et Contrôleur groupe ; noms remplacés par des codes dans les exports et les partages (option activée par défaut).
- Partage : instantané en lecture seule, chiffré, dont la clé n'est transmise que dans le fragment d'URL (`#k=…`, jamais envoyé au serveur) ; code PIN ; expiration ; révocation.
- Les secrets ne sont jamais écrits dans les journaux, et sont effacés de la mémoire (`zeroize`) après usage.

## 8. Conventions de code

- Code, identifiants et commentaires techniques en **anglais** ; textes de l'interface via i18n ; documentation, PR, CHANGELOG et notes de version en **français**.
- Commits : `type(portée): message` (`feat`, `fix`, `test`, `docs`, `refactor`, `chore`, `ci`), en français ou en anglais, avec cohérence.
- Rust : aucun `unwrap()` ni `expect()` hors des tests ; erreurs typées (`thiserror`) ; aucune panique pouvant traverser l'IPC.
- TypeScript : `strict: true`, pas de `any` implicite ; les types de l'IPC sont générés depuis Rust (`ts-rs` ou `specta`).
- Un composant de plus de 250 lignes est découpé. Un fichier = une responsabilité.
- Toute fonction de calcul de `consolida-core` a ses tests unitaires dans le même module.

## 9. Définition de « terminé » (pour toute tâche touchant l'interface)

- [ ] Fonctionne avec les données de démonstration **et** sur un fichier projet vide (état vide illustré).
- [ ] Thème clair **et** sombre conformes à DESIGN.md.
- [ ] Rendu sur PC (1440 × 900 et 1280 × 720) et sur mobile (390 × 844) : captures Playwright à jour.
- [ ] Squelettes de chargement, états vides, erreurs et succès traités.
- [ ] Tout utilisable au clavier ; contrastes AA.
- [ ] Textes en `fr` et en `en`.
- [ ] Chaque chiffre affiché permet de remonter à sa source (si applicable).
- [ ] Permissions par rôle respectées (test e2e avec au moins 2 rôles).

## 10. Ce que tu ne dois jamais faire

- Demander au propriétaire d'utiliser un terminal, d'installer Node ou Rust, d'éditer du code ou de fournir une clé d'API.
- Ajouter une dépendance payante, à télémétrie ou qui se charge depuis Internet à l'exécution.
- Committer des données réelles, des secrets, des fichiers `.cbh` ou des sauvegardes.
- Utiliser des nombres à virgule flottante pour l'argent.
- Contourner un test qui échoue (le désactiver, l'ignorer, élargir la tolérance) sans l'accord explicite du propriétaire.
- Livrer un écran au design « par défaut » (le style brut de shadcn sans la charte de DESIGN.md).
