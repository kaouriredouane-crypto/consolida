# Audit de la checklist de finition (DESIGN §9) — v2.0.2

Audit fait le 11/12/2026, écran par écran, sur les 45 écrans de l'application (liste `ALL_SCREENS` de `web/e2e/helpers.ts`), dans le style par défaut « Éditorial de cabinet ».
Chaque point de la checklist est tenu par un **test automatique** qui tourne en intégration continue, ou, à défaut, par une vérification du code décrite ici.
Une exception n'est admise que si elle est écrite ci-dessous.

## 1. Point par point

| # | Point de la checklist (DESIGN §9) | Comment il est vérifié | État |
|---|---|---|---|
| 1 | Jetons uniquement (aucune couleur ni espacement en dur) | Recherche dans le code : aucune couleur hexadécimale dans les écrans, hors les 4 exceptions du §3 ; les largeurs entre crochets (`max-w-[1280px]`, `min-w-[…]` des tableaux) sont des contraintes de mise en page, pas des espacements. `shadow-card` vaut `none` (jeton). Les contrastes de chaque style sont testés par `tokens.test.ts`. | ✅ |
| 2 | Thème clair **et** sombre vérifiés (captures) | `e2e/visual.spec.ts` : 45 écrans × clair et sombre (PC 1440), comparés aux références validées (seuil 1 % de pixels). | ✅ |
| 3 | Squelette de chargement qui reprend la mise en page finale | Chaque écran routé a un composant `Skeleton` à la forme de la page (filtres, bandeau, graphes). `e2e/empty-project.spec.ts` vérifie qu'aucun squelette ne reste affiché une fois les données chargées. | ✅ |
| 4 | État vide illustré, avec une action principale | `e2e/empty-project.spec.ts` : un projet vide, les 45 écrans ouverts l'un après l'autre ; chacun affiche son titre et aucune erreur. Les 15 écrans dont l'état vide n'avait pas de bouton en ont maintenant un (`EmptyAction` : « Créer une version », « Importer des données » ou « Ajouter une entité »), vérifié écran par écran par le même test. | ✅ (corrigé en v2.0.2) |
| 5 | État d'erreur lisible, avec une action de récupération | Composant unique `ErrorState` (`role="alert"`, message, bouton « Réessayer ») ; la propriété `onRetry` est **obligatoire** dans son type, donc aucun écran ne peut afficher une erreur sans action. Tous les écrans qui lisent des données l'utilisent. | ✅ |
| 6 | Montants formatés selon §4 | Mise en forme centralisée dans `lib/format.ts` (chiffres tabulaires, abréviations k / M, parenthèses, valeur exacte en infobulle), testée par `format.test.ts`. | ✅ |
| 7 | Titres-messages, numéros de figure et mentions de source sur chaque visuel de tableau de bord | Cadre commun `ChartFrame` : la source est obligatoire. Les numéros « Fig. n » manquaient sur Cascade, Tendances, Axes, Reporting par poste, Constructeur de vues et Budget pédagogique : ajoutés en v2.0.2 (`lib/figures.ts`, numérotation dans l'ordre de lecture). Titres-messages : `e2e/dashboards.spec.ts`. | ✅ (corrigé en v2.0.2) |
| 8 | Aucune carte ombrée ni bordée pour séparer du contenu | `Card` et `ChartFrame` sans boîte (filet d'encre) ; ombre de carte = `none`. | ✅ |
| 9 | Clavier complet, focus visible, ordre logique ; contrastes AA | `e2e/accessibility.spec.ts` (axe-core, 45 écrans, 3 styles, clair et sombre : aucune violation grave ou critique) ; `e2e/screens.spec.ts` (palette de commandes et sélecteur de thème au clavier) ; `tokens.test.ts` (contrastes). | ✅ |
| 10 | Animations de 200 ms au plus, `prefers-reduced-motion` respecté | Jetons `--duration-fast` (120 ms) et `--duration-base` (200 ms), remis à 0 ms en mouvement réduit (`tokens.css`, `index.css`) ; squelettes en `motion-reduce:animate-none` ; `e2e/figure-flight.spec.ts` teste le mouvement réduit. | ✅ |
| 11 | Rendu 1440 × 900, 1280 × 720 et 390 × 844 conforme à la maquette validée | `e2e/visual.spec.ts` : 45 écrans × 3 tailles, comparés aux **références v2.0 validées par le propriétaire le 11/12/2026**. Les références de la maquette v0.1.0 sont archivées. | ✅ |
| 12 | Textes fr et en ; aucun débordement en anglais | `e2e/languages.spec.ts` (45 écrans en anglais : ni défilement horizontal, ni libellé coupé ; miroir de droite à gauche) ; `i18n.test.ts` (mêmes clés en fr et en). | ✅ |
| 13 | Permissions : éléments interdits masqués | `e2e/security.spec.ts` et les tests de chaque module (au moins 2 rôles : administrateur, contrôleur d'entité, auditeur, direction). | ✅ |

## 2. Écran par écran

Légende : **V** = état vide avec action (test `empty-project`) ; **F** = « Fig. n » et source sur chaque visuel ; « — » = sans objet (pas de visuel de tableau de bord).
Les points 2, 9, 11 et 12 sont vérifiés sur les 45 écrans par les tests `visual`, `accessibility` et `languages`.

| Écran | Route | V | F | Remarque |
|---|---|---|---|---|
| Synthèse | `/` | ✅ Importer des montants | ✅ | |
| Compte de résultat | `/pnl` | ✅ | ✅ tableau | Titre-message et source ; pas de « Fig. n » (voir §3, point 5). |
| Cascade des écarts | `/bridge` | ✅ | ✅ v2.0.2 | |
| Carte de chaleur | `/heatmap` | ✅ | ✅ tableau | Titre-message et source ; pas de « Fig. n » (voir §3, point 5). |
| Tendances | `/trends` | ✅ | ✅ v2.0.2 | |
| Axes transverses | `/axes` | ✅ | ✅ v2.0.2 | |
| Contrôles et qualité | `/controls` | ✅ | ✅ tableau | Titre-message et source ; pas de « Fig. n » (voir §3, point 5). |
| Indicateurs (KPI) | `/kpi` | ✅ | ✅ tableau | Titre-message et source ; pas de « Fig. n » (voir §3, point 5). |
| Reporting par poste | `/lines` | ✅ | ✅ v2.0.2 | |
| Constructeur de vues | `/views` | ✅ | ✅ v2.0.2 | |
| Consolidation | `/consolidation` | ✅ v2.0.2 | — | |
| Balance consolidée | `/balance` | ✅ v2.0.2 | — | |
| États CGNC | `/statements` | ✅ v2.0.2 | — | |
| Consolidation statutaire | `/statutory` | ✅ v2.0.2 | — | |
| Retraitements IFRS | `/ifrs` | ✅ v2.0.2 | — | |
| États IFRS | `/ifrs-statements` | ✅ v2.0.2 | — | |
| Tableau de bord consolidé | `/cgnc-dashboard` | ✅ v2.0.2 | ✅ | |
| Trésorerie | `/treasury` | ✅ v2.0.2 | ✅ | |
| Plan de trésorerie | `/treasury-plan` | ✅ v2.0.2 | — | |
| Immobilisations | `/assets` | ✅ v2.0.2 | ✅ | |
| Comptes clients | `/receivables` | ✅ v2.0.2 | — | |
| Analyse des écarts | `/analysis` | ✅ | — | |
| Versions et validation | `/versions` | ✅ v2.0.2 | — | |
| Import des données | `/import` | ✅ (assistant) | — | L'écran vide est l'assistant d'import lui-même. |
| Budget pédagogique | `/pedagogy` | ✅ | ✅ v2.0.2 | |
| Budget global | `/global-budget` | ✅ v2.0.2 | — | |
| Budget d'investissements | `/investments` | ✅ v2.0.2 | — | |
| Répartition analytique | `/analytic` | ✅ v2.0.2 | — | |
| Structure du groupe | `/structure` | ✅ Ajouter une entité | — | |
| Partages actifs | `/shares` | ✅ Ouvrir la synthèse | — | |
| Référentiels (10 onglets) | `/settings…` | ✅ | — | Action principale en tête de section (« Ajouter… », « Importer… »). |
| Utilisateurs | `/admin/users` | ✅ | — | Jamais vide : l'administrateur existe toujours. |
| Journal d'audit | `/admin/audit` | ✅ | — | Jamais vide : la création du projet est journalisée. |
| Sauvegardes | `/admin/backups` | voir §3 | — | |

## 3. Exceptions documentées

1. **Couleurs en dur** (point 1), quatre cas où la couleur **est la donnée** :
   - les pastilles du sélecteur de style (`style-picker.tsx`) montrent les couleurs de chaque style avant de l'appliquer ;
   - le code QR du partage Wi-Fi (`share-qr.tsx`) reste noir sur blanc dans tous les thèmes, pour rester lisible par un téléphone ;
   - les teintes d'accent proposées (`accent-section.tsx` du guide de style, `holding-section.tsx` des paramètres) sont des valeurs que l'utilisateur choisit.
2. **Sauvegardes dans le navigateur** (point 4) : dans le mode démonstration navigateur, le projet est en mémoire et il n'y a rien à sauvegarder. L'écran le dit (« Disponible dans l'application de bureau ») sans proposer d'action. Dans l'application de bureau, l'écran a son action (« Sauvegarder maintenant »).
3. **Guide de style** (`/styleguide`, hors navigation) : page de démonstration statique des composants. Ses graphes d'exemple ne portent pas de numéro de figure et elle n'a pas d'état d'erreur, car elle ne lit aucune donnée.
4. **Panneau d'avertissements du budget pédagogique** : c'est une liste d'alertes, pas un visuel, donc il n'a pas de numéro de figure.
5. **Pages faites d'un seul tableau** (compte de résultat, carte de chaleur, indicateurs, contrôles) : elles portent le titre-message et la mention de source. Le surtitre « Fig. n » est réservé aux graphes (cadre `ChartFrame`), car un tableau seul n'a pas besoin d'être distingué d'une autre figure de la page. *Décision prise par Claude, à confirmer par le propriétaire.*

## 4. Mettre à jour les références visuelles

Une modification volontaire de l'apparence fait échouer `e2e/visual.spec.ts`. Les nouvelles captures sont alors présentées au propriétaire. Une fois qu'il les a acceptées, elles sont régénérées **sur la machine de la CI** : workflow CI lancé à la main, option « Régénérer les captures de référence » (voir `web/e2e/__screenshots__/reference/README.md`). On n'élargit jamais le seuil pour faire passer un écart.
