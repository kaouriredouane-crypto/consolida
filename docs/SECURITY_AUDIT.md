# Audit de sécurité — v0.9.3 (06/12/2026), complété pour la v2.0.0 (10/12/2026)

> Phase 9 du PLAN. Revue du code et des dépendances de Consolida avant la version 1.0.
> Référentiel : CLAUDE.md §7 et ARCHITECTURE.md §6. Chaque point dit ce qui a été vérifié, comment, et le résultat.

## 1. Synthèse

| Domaine | Résultat |
|---|---|
| Permissions de l'application de bureau (Tauri) | Conforme : aucune permission de plugin n'est donnée à l'interface |
| Politique de contenu (CSP) | Conforme : `default-src 'self'`, aucun script externe, `object-src 'none'` |
| Commandes de l'interface vers Rust (IPC) | Conforme : liste blanche de 19 commandes, entrées validées, erreurs typées |
| Code de l'interface | Conforme : ni `eval`, ni `new Function`, ni `dangerouslySetInnerHTML` |
| Code Rust | Conforme : aucun `unwrap()`/`expect()` hors des tests |
| Failles connues des crates Rust (`cargo deny check advisories`) | Aucune |
| Failles connues des paquets JavaScript (`pnpm audit`) | 6 alertes, **aucune dans l'application livrée** (détail au §4) |
| Partage (fichier, Wi-Fi, Internet) | Conforme : clé dans le fragment d'URL, code PIN, blocage, expiration, révocation |

Aucun correctif de sécurité bloquant n'a été nécessaire. Deux points de suivi sont notés au §5.

## 2. Application de bureau

- **Permissions (`src-tauri/capabilities/default.json`)** : la fenêtre principale n'a que `core:default`. Les modules « boîte de dialogue » et « ouverture d'un lien » ne sont utilisés que côté Rust, jamais depuis l'interface. Il n'y a pas de module `shell` : l'interface ne peut lancer aucun programme. `cloudflared` est lancé par Rust uniquement, avec des arguments fixes (`tunnel --no-autoupdate --url http://127.0.0.1:<port>`).
- **CSP** : `default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; font-src 'self' data:; script-src 'self' 'wasm-unsafe-eval'; connect-src ipc: http://ipc.localhost; object-src 'none'; frame-ancestors 'none'`. Le moteur de calcul est en WASM, d'où `'wasm-unsafe-eval'` ; il n'autorise pas `eval` en JavaScript. `freezePrototype` est activé.
- **Commandes IPC** : 19 commandes, déclarées une par une (`src-tauri/src/lib.rs`). La commande `rpc` passe par le cœur, qui contrôle la session, le rôle et le périmètre à chaque appel. L'enregistrement de fichier (`file_save`) n'accepte qu'un nom simple (sans `/`, `\` ni `:`, 120 caractères au plus), une extension de la liste autorisée, une taille plafonnée, et ouvre toujours la boîte de dialogue système : l'interface ne choisit jamais seule l'emplacement.
- **Fermeture** : à la fermeture, les tunnels sont arrêtés, une sauvegarde est faite, puis le projet est verrouillé (la clé est effacée de la mémoire).

## 3. Données et calculs

- Fichier projet SQLCipher, clé maîtresse enveloppée par Argon2id (mot de passe) et par la clé de récupération ; verrouillage automatique ; journal d'audit chaîné par hachage avec vérification dans l'interface (inchangé depuis la v0.1, couvert par les tests du cœur).
- *Ajout v1.0.1* : la clé de récupération peut afficher la liste des administrateurs actifs (identifiant oublié). Aucun affaiblissement : la clé ouvre déjà tout le projet. La lecture se fait projet verrouillé, sans session, est journalisée (`RECOVERY_ADMINS_LISTED`), puis le projet est reverrouillé ; une clé erronée suit le même ralentissement progressif que les mots de passe. Correction au passage : `recover` reverrouille le projet si l'identifiant saisi est inconnu.
- Import : limites de taille, formules jamais évaluées, macros ignorées ; export CSV/Excel : neutralisation des cellules commençant par `=`, `+`, `-`, `@`, tabulation ou retour chariot (tests du cœur et de l'interface).
- Aucun texte de l'interface n'est inséré comme HTML : React échappe tout ; aucune occurrence de `dangerouslySetInnerHTML`.

## 4. Dépendances

**Rust** : `cargo deny check advisories` ne signale aucune faille. Les crates non maintenues apportées par Tauri sous Linux (liaisons GTK 3) restent des avertissements, sans faille connue ; elles disparaîtront avec la migration de Tauri vers GTK 4.

**JavaScript** (`pnpm audit`, 06/12/2026) :

| Paquet | Gravité | Chemin | Présent dans l'application livrée ? | Décision |
|---|---|---|---|---|
| `image-size` 1.x (2 alertes : déni de service sur des images ICNS, JXL, HEIF) | élevée | `pptxgenjs` → `image-size` | **Non** : `pptxgenjs` l'exclut de sa version navigateur (`"browser": {"image-size": false}`), et Consolida ne lui donne que des images qu'il a lui-même produites | Risque nul pour l'utilisateur ; suivi au §5 |
| `cross-spawn` 7.0.x (3 alertes, Windows) | critique / élevée | `eslint` → `cross-spawn` | **Non** : outil de contrôle du code, utilisé seulement pendant le développement | Mise à jour dès que la version corrigée a 2 semaines (§5) |
| `minimatch` 11.0.9 | faible | `eslint` → `minimatch` | **Non** : idem | Idem |

Les versions corrigées de `cross-spawn` (7.1.x, publiée le 29/11/2026) et de `minimatch` (11.0.10, publiée le 30/11/2026) ont moins de deux semaines : la règle du projet impose d'attendre ce délai avant d'adopter une nouvelle version.

## 5. Points de suivi

1. **Après le 14/12/2026** : passer `cross-spawn` à 7.1.2 et `minimatch` à 11.0.10 (outils de développement seulement).
2. **À la prochaine version de `pptxgenjs`** : vérifier qu'elle passe à `image-size` 2.x (aucun impact sur l'application livrée en attendant).

## 6. Complément v2.0.0 : modules v1.1 à v1.9

Revue des modules ajoutés depuis la v1.0 (budget global, répartition analytique, balance consolidée,
états CGNC, tableau de bord consolidé, trésorerie et plan de trésorerie, immobilisations et
investissements, créances, consolidation statutaire, retraitements et états IFRS).

| Point vérifié | Résultat |
|---|---|
| Permissions Tauri, CSP, liste des commandes IPC | **Inchangées depuis la v0.9.3** : tous les nouveaux modules passent par la commande `rpc` existante, qui contrôle la session, le rôle et le périmètre |
| Projet verrouillé (à la main ou après inactivité) | Les 10 écrans financiers refusent toute lecture (nouveau test `project/access_tests.rs`) |
| Écritures (saisies, imports, décisions IFRS, participations, TVA, délais, flux) | Chaque fonction vérifie le droit « modifier les données » et le périmètre de l'entité |
| Salaires individuels (loi 09-08) | Registre du personnel IAS 19 et classeurs pédagogiques visibles des seuls rôles Administrateur et Contrôleur groupe ; le journal ne garde ni date de naissance ni salaire. **Nouveau test e2e** : un contrôleur d'entité exporte chacun de ses écrans en Excel sans qu'aucun code de salarié ni aucun salaire n'y figure, et ne voit pas le bouton d'export du budget pédagogique |
| Noms des clients (créances) | Remplacés par des codes dans les exports et les partages tant que l'option de masquage est cochée |
| Code Rust et interface | Toujours ni `unwrap()`/`expect()` hors des tests, ni `eval`, ni `dangerouslySetInnerHTML` |
| `cargo deny check advisories` (10/12/2026) | Aucune faille |
| `pnpm audit` (10/12/2026) | Les mêmes 6 alertes qu'au §4, toutes dans des outils de développement ; les versions corrigées n'ont pas encore deux semaines (point de suivi n° 1 maintenu) |

Aucun correctif de sécurité n'a été nécessaire.

## 7. Comment ce rapport a été produit

- `cargo deny check advisories`, `pnpm audit` et `pnpm audit --json` ;
- recherche dans le code (`eval`, `new Function`, `dangerouslySetInnerHTML`, `unwrap()`, `expect()`) ;
- relecture de `src-tauri/capabilities/default.json`, `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`, des commandes de `src-tauri/src/commands/` et du serveur de partage (`crates/consolida-share-server`).
