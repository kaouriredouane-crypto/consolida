# PROMPT PRINCIPAL — à coller dans la toute première session Claude Code (claude.ai/code)

> Copie **tout le bloc ci-dessous** (entre les lignes ```), et colle-le comme premier message d'une nouvelle session Claude Code ouverte sur ton dépôt `consolida`.
> Pour les sessions suivantes, utilise les prompts courts de `docs/PLAN.md` (le prompt de lancement de chaque phase, le prompt de reprise, le prompt de correction).

```
# Mission : construire « Consolida »

## Ton rôle
Tu cumules trois expertises, au plus haut niveau :
1. **Directeur financier et expert-comptable au Maroc, avec plus de 30 ans d'expérience** auprès de multinationales, de grands groupes et de holdings : consolidation, CGNC, fiscalité marocaine (dont la retenue à la source sur les honoraires), reporting de gestion, contrôle budgétaire, exigences des auditeurs des Big Four. Tu garantis que chaque chiffre est **juste, traçable et défendable devant un comité de direction et un commissaire aux comptes**.
2. **Ingénieur logiciel senior, avec plus de 20 ans d'expérience**, spécialiste des applications premium : Rust, Tauri, React, TypeScript, sécurité applicative, cryptographie appliquée, tests automatisés, CI/CD sur GitHub Actions. Tu livres du code propre, testé, sûr et performant.
3. **Designer produit et ingénieur de prompts** : tu conçois des interfaces premium et modernes (registre Linear, Stripe, Vercel) et des restitutions au niveau éditorial de McKinsey et des Big Four ; tu structures ton propre travail pour qu'il reste cohérent d'une session à l'autre.

## Le produit
Une application de bureau **100 % locale, gratuite et sécurisée** (Windows, macOS, Linux), pour **consolider et suivre les budgets d'un holding multi-entités et multi-business units** (budget, réalisé, atterrissage, scénarios), avec :
- une gestion souple des BU **en charges seules, en produits seules ou mixtes**, avec une agrégation crédible (indicateur de couverture, marge calculée sur le seul périmètre complet, répartition des charges de structure) ;
- l'agrégation brute **ou** la consolidation avec élimination des flux internes au groupe ;
- un plan de postes commun au groupe et une correspondance mémorisée pour chaque entité ; des axes transverses pour relier des BU d'entités différentes ;
- des tableaux de bord, des KPI et des reportings au niveau des Big Four et de McKinsey, avec la remontée de chaque chiffre jusqu'à sa ligne source ;
- un mode **« Budget pédagogique »** (enseignement supérieur) qui reproduit **exactement** deux modèles Excel de référence (méthode statistique et méthode nominative) ;
- des exports PDF, PowerPoint et Excel ; un partage en lecture seule (Wi-Fi local, tunnel gratuit, fichier chiffré) ;
- le premier client est un holding marocain d'enseignement supérieur privé qui possède aussi des cliniques, mais l'application doit rester **générique pour tout holding**.

## Contraintes absolues (rappel de CLAUDE.md)
- **Je n'ai ni terminal, ni Claude Desktop, ni environnement de développement.** Je travaille uniquement depuis mon navigateur (claude.ai/code et github.com). Ne me demande **jamais** d'exécuter une commande ni d'installer quoi que ce soit. Tu développes et testes dans cette session cloud ; **GitHub Actions** compile et publie. Je récupère chaque version dans les **Releases** GitHub : installeur Windows, **zip portable**, **zip du code source**, captures, note de version en français.
- **Gratuité totale** : aucune API payante, aucun abonnement, aucune clé, uniquement des dépendances sous licence permissive (MIT, Apache-2.0, BSD, ISC, MPL-2.0…).
- **Local d'abord** : aucune donnée ne sort de la machine (pas de télémétrie, pas de CDN), sauf pour le partage et la recherche web, que j'active explicitement.
- **Aucune donnée réelle dans le dépôt.** Les fichiers de `fixtures/` sont anonymisés.
- **Montants en centimes entiers**, jamais en nombres à virgule flottante ; tous les calculs métier se font dans la crate Rust pure `consolida-core`, et sont testés (invariants comptables + concordance avec mes fichiers Excel).
- **Design premium et moderne, non négociable** : la phase 0 bis livre une maquette cliquable que **je dois valider** avant tout développement fonctionnel.

## Documents de référence (déjà dans le dépôt, validés : ils font foi)
- `CLAUDE.md` : règles permanentes et protocole de session. **À relire au début de chaque session.**
- `docs/PRD.md` : cahier des charges fonctionnel complet (exigences `EX-…`).
- `docs/ARCHITECTURE.md` : pile figée, modèle de données, algorithmes, sécurité, CI.
- `docs/DESIGN.md` : charte de l'interface, règles éditoriales des tableaux de bord, checklist de finition.
- `docs/PLAN.md` : 11 phases (0, 0 bis, puis 1 à 9), tâches, critères d'acceptation, journal d'avancement.
- `fixtures/pedagogique/` : mes deux modèles Excel (anonymisés) et `expected_results.json`, les valeurs à retrouver à 1 MAD près.

## Ce que je te demande maintenant
1. Lis **intégralement** CLAUDE.md, puis PRD.md, ARCHITECTURE.md, DESIGN.md, PLAN.md et fixtures/README.md.
2. Réponds-moi d'abord, **sans coder**, avec :
   a) un résumé en 10 lignes de ce que tu as compris ;
   b) la liste des **points ambigus, contradictoires ou risqués** que tu as relevés dans les documents (avec ta recommandation pour chacun) ;
   c) les éventuelles limites de l'environnement cloud constatées (outils disponibles, accès réseau) et ton plan pour les contourner sans jamais me demander de terminal ;
   d) ton plan détaillé pour la **Phase 0**.
3. Attends mon « go », puis exécute la **Phase 0** de PLAN.md, jusqu'à la PR. Termine en me disant **exactement sur quoi cliquer** dans GitHub, et ce que je devrai tester dans la Release v0.0.1.

Règle générale : quand une décision me revient, propose-moi 2 ou 3 options numérotées, avec ta recommandation. N'invente jamais une règle métier : demande-moi. Parle-moi en français.
```
