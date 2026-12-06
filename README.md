# Consolida

Application de bureau **100 % locale, gratuite et sécurisée** (Windows, macOS, Linux) pour consolider et suivre
les budgets d'un holding multi-entités et multi-BU : budget, réalisé, atterrissage et scénarios, avec un mode
« Budget pédagogique » pour l'enseignement supérieur.

> Dépôt privé. Aucune donnée réelle ne doit y être déposée (CLAUDE.md, règle C3).

## Télécharger l'application
Onglet **Releases** (à droite sur la page d'accueil du dépôt) → dernière version :
- `Consolida_x.y.z_x64-setup.exe` : installeur Windows ;
- `Consolida_x.y.z_portable_win64.zip` : version portable, sans installation ;
- `Consolida_x.y.z_source.zip` : code source de la version ;
- `Guide_utilisateur_Consolida.pdf` : guide utilisateur illustré, en français ;
- captures d'écran et note de version.

## Documentation
| Document | Contenu |
|---|---|
| [`docs/GUIDE_UTILISATEUR.md`](docs/GUIDE_UTILISATEUR.md) | **Guide utilisateur illustré** (aussi en PDF dans chaque Release) |
| [`CLAUDE.md`](CLAUDE.md) | Règles permanentes du projet |
| [`docs/PRD.md`](docs/PRD.md) | Cahier des charges fonctionnel |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Architecture technique |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Charte de l'interface |
| [`docs/PLAN.md`](docs/PLAN.md) | Phases, critères d'acceptation et journal d'avancement |
| [`CHANGELOG.md`](CHANGELOG.md) | Historique des versions |
| [`docs/pack/`](docs/pack/) | Guide de démarrage et prompt initial |

## Organisation du code
| Dossier | Rôle |
|---|---|
| `crates/consolida-core` | Cœur métier en Rust pur (calculs en centimes entiers), compilé en natif et en WebAssembly |
| `src-tauri` | Coquille de bureau Tauri 2 (commandes IPC sur liste blanche) |
| `web` | Interface React + TypeScript + Tailwind |
| `viewer` | Visualiseur de partage en lecture seule (page unique) |
| `fixtures` | Données de référence anonymisées |
| `.github/workflows` | CI, Release Windows automatique, Version officielle (Windows, macOS, Linux) |

## Pour les développeurs (environnement cloud ou CI)
```bash
pnpm install
pnpm build:wasm      # cœur Rust → WebAssembly (mode démonstration navigateur)
pnpm dev:web         # interface dans le navigateur, sans Tauri
cargo test --workspace
pnpm test && pnpm test:e2e
```
