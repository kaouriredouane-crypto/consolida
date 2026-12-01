# Journal des modifications

Toutes les évolutions notables de Consolida. Format inspiré de « Keep a Changelog » ; versions selon `docs/PLAN.md`.

## [0.1.0] — Phase 0 bis : charte et maquette cliquable

### Ajouté
- **Maquette cliquable** des 6 écrans de DESIGN §7, en thèmes clair et sombre, en français et en anglais : synthèse
  pour la direction, assistant d'import (étapes 3 à 6), compte de résultat consolidé avec remontée jusqu'à la
  source, budget pédagogique, paramétrage de la structure, version mobile. Livrée en **fichier unique**
  `prototype.html`, qui s'ouvre d'un double-clic, sans Internet.
- **Données de démonstration** du holding fictif « Groupe Atlas Éducation & Santé », générées et agrégées par le
  cœur Rust : éliminations des flux internes avec écart de réciprocité visible, couverture des BU incomplètes,
  graphe en cascade, top des écarts, lignes sources de chaque chiffre.
- **Charte complète** (page `/styleguide`) : jetons, densité confortable ou compacte, couleur du holding avec
  accent dérivé automatiquement (contraste AA garanti), composants et graphes ECharts.
- **Palette de commandes** (Ctrl+K) : navigation, entités, BU, postes, thème, langue, mode, densité.
- Vert « favorable » : `#0E8A5F` pour les graphes et `#0B7A54` pour le petit texte (décision du 30/11/2026).

### Modifié
- Menu latéral repliable, barre de filtres commune et onglets en bas d'écran sur mobile.

## [0.0.1] — Phase 0 : socle technique

### Ajouté
- Espace de travail : cœur Rust `consolida-core`, coquille de bureau Tauri 2, interface React + TypeScript + Vite +
  Tailwind, visualiseur de partage (squelette), espace de travail pnpm.
- `Money` : montants en centimes entiers avec opérations vérifiées (aucun débordement silencieux).
- Répartition au **plus grand reste** : la somme des parts est toujours égale au montant source, au centime près
  (testé sur des milliers de cas aléatoires avec proptest).
- Cœur compilé en **WebAssembly** pour le mode démonstration navigateur ; contrat `Backend` commun
  (`TauriBackend` et `MockBackend`), types TypeScript générés depuis Rust (`ts-rs`).
- Écran « Hello Consolida » conforme aux jetons de la charte : thèmes clair, sombre et système ; français et anglais.
- Intégration continue : formatage, clippy, tests Rust et web, Playwright (captures 1440×900, 1280×720 et 390×844,
  clair et sombre), licences (`cargo deny`, contrôle des dépendances JavaScript), intégrité de SheetJS.
- Release Windows automatique (installeur NSIS, zip portable, zip du code source, captures, note de version) et
  workflow « Version officielle » (Windows, macOS, Linux).
- Test de lecture des deux fichiers Excel de référence avec SheetJS.

### Modifié
- Le cahier des charges est déplacé à la racine du dépôt (`CLAUDE.md`, `docs/`, `fixtures/`) ; le guide de
  démarrage et le prompt initial sont rangés dans `docs/pack/`.
