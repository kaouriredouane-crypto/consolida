# Audit de performance — v0.9.3 (06/12/2026), complété pour la v2.0.0 (10/12/2026)

> Phase 9 du PLAN. Objectif (PRD EX-NF02) : jusqu'à **1 million de faits** ; une page de tableau de bord en
> **moins de 2 secondes** ; import de 100 000 lignes en moins de 30 secondes ; démarrage en moins de 3 secondes.
> Mesures faites dans l'environnement de développement (4 cœurs), avec les réglages de compilation de
> l'application livrée (`--release`).

## 1. Résultats

| Mesure | Volume | Résultat | Objectif | Test |
|---|---|---|---|---|
| Ouverture d'un projet chiffré : déchiffrement, connexion **et lecture de tous les montants en mémoire** | 1 million de faits | **≈ 2,6 s** | < 3 s | `crates/consolida-store/tests/read_performance.rs` (nouveau) |
| Synthèse (D01) juste après l'ouverture | 1 million de faits | ≈ 0,25 s | < 2 s | idem |
| Compte de résultat (D02) | 1 million de faits | ≈ 0,25 s | < 2 s | idem |
| Requête « holding entier, 12 mois, 3 versions » | 1 million de faits | ≈ 0,6 s (mesure v0.4.0, mode debug) | < 1,5 s | `crates/consolida-core/tests/consolidation_performance.rs` |
| Pages D03 à D07, D09, D11, D12 | 1 million de faits | 0,01 à 0,23 s chacune | < 2 s | idem |
| Import (lecture, contrôles, écriture chiffrée) | 100 000 lignes | ≈ 6 s | < 30 s | `crates/consolida-store/tests/import_performance.rs` |

Tous ces tests tournent à chaque Pull Request (en mode debug, plus lent : les seuils y sont multipliés par 4
pour le nouveau test, comme indiqué dans le code).

## 2. Ce que l'audit a trouvé et corrigé

Le nouveau test « fichier réel de 1 million de faits » a révélé que **la première page après l'ouverture
prenait 2,4 s**, au-dessus de l'objectif de 2 s. Les pages suivantes étaient rapides (0,25 s) : tout le temps
partait dans la lecture des montants depuis le fichier chiffré, faite au premier affichage.

Trois corrections :

1. **Lecture des inducteurs** : quand aucun inducteur n'est importé, rien n'est plus lu. Avant, SQLite
   parcourait quand même tous les montants de chaque version pour n'en garder aucun (≈ 0,4 s perdues sur
   1 million de faits).
2. **Requête des montants** : SQLite part désormais des lots d'import actifs (index des lots), dans l'ordre de
   cet index, sans tri supplémentaire.
3. **Lecture à l'ouverture** : les montants sont chargés en mémoire au moment où le projet s'ouvre (comme
   Excel charge un classeur), et non plus par la première page. L'ouverture reste sous 3 s et **chaque page,
   y compris la première, s'affiche en environ 0,25 s**.

Piste écartée : lire les versions en parallèle. Mesuré, le gain est nul (les lectures simultanées se gênent
dans SQLite), pour un code plus complexe.

## 3. Limites et points de vigilance

- Au-delà de 1 million de faits (l'objectif du PRD), l'ouverture s'allonge à peu près proportionnellement
  (≈ 2 s par million de montants pour la lecture).
- Les mesures varient selon l'ordinateur ; un portable ancien peut être 1,5 à 2 fois plus lent. La marge reste
  large pour les pages (0,25 s pour 2 s), plus faible pour l'ouverture d'un très gros projet.
- Le mode démonstration du navigateur (WASM) n'est pas concerné : il ne lit pas de fichier chiffré.

## 4. Complément v2.0.0 : modules financiers (v1.5 à v1.9)

Les modules ajoutés depuis la v1.5 (balance consolidée, états CGNC, trésorerie, immobilisations, créances,
consolidation statutaire, IFRS) travaillent sur des soldes de comptes et des registres, et non sur les
millions de faits budgétaires. Le nouveau test `crates/consolida-core/tests/finance_modules_performance.rs`
les mesure sur des volumes **bien supérieurs** à ceux d'un holding réel.

| Mesure | Volume | Application livrée (`--release`) | Mode debug (CI) | Seuil du test |
|---|---|---|---|---|
| Balance consolidée avec éliminations réciproques | 20 entités × 2 500 comptes (50 000 soldes) | ≈ 0,01 s | ≈ 0,05 s | < 1 s |
| Plans d'amortissement et cumul à la clôture | 20 000 immobilisations | ≈ 0,23 s | < 2 s | < 2 s |
| Balance âgée et chiffre d'affaires par client | 200 000 écritures clients (5 000 clients) | ≈ 0,16 s | ≈ 0,67 s | < 2 s |

Aucune correction n'a été nécessaire. Les états CGNC, le tableau de bord consolidé, la trésorerie,
la consolidation statutaire et les états IFRS partent de la balance consolidée : leur temps s'ajoute à
celui de la première ligne, en restant de l'ordre du centième de seconde.
