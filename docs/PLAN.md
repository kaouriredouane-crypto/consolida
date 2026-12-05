# PLAN — Consolida : phases, critères d'acceptation et journal d'avancement

## Mode d'emploi
- Une phase se termine par une **Pull Request** vers `main`. Quand le propriétaire la fusionne, une **Release** est publiée automatiquement (CLAUDE.md §5). Elle contient l'installeur Windows, un zip portable, le zip du code source, les captures et la note de version en français.
- Une phase n'est **terminée** que lorsque **tous** ses critères d'acceptation sont cochés et que la CI est au vert.
- Une phase trop longue pour une session se découpe en sous-PR (`v0.X.1`, `v0.X.2`…). Chaque sous-PR laisse l'application compilable et testée.
- Pour démarrer une phase, le propriétaire colle dans Claude Code le **prompt de lancement** de la phase. Pour reprendre une phase interrompue, il colle le **prompt de reprise** (en bas de ce fichier).
- Claude Code met à jour la section **Journal d'avancement** à chaque session.

## Budget GitHub Actions (dépôt privé : 2 000 minutes gratuites par mois)
Demande du propriétaire (03/12/2026) : finir le projet **sans dépasser le quota gratuit**. Constat : 285 minutes
facturées du 1er au 3 décembre (Windows compte double), soit environ 2 800 minutes par mois à ce rythme. Règles :
- **CI seulement sur les Pull Requests** (plus au push sur `main`, qui retestait le même code), et rien pour une PR qui
  ne touche que la documentation. Durée maximale sur chaque tâche (une tâche bloquée ne consomme pas 6 heures).
- **Release** : ne relance que les captures d'écran (la suite complète a déjà passé dans la PR).
- **Version officielle** : une seule application macOS « universelle » (Apple Silicon et Intel) au lieu de deux runners
  macOS (comptés 10 fois). À lancer **au plus 2 fois d'ici la v1.0.0** (par exemple v0.5.0 et v1.0.0), environ
  200 à 250 minutes à chaque fois.
- **Méthode de travail de Claude** : tous les tests tournent d'abord dans la session cloud ; on ne pousse sur une PR ouverte
  qu'une fois les tests verts (idéalement 1 ou 2 fois par PR) ; une seule PR par version ; les corrections mineures
  s'accumulent sur la branche jusqu'à la version suivante.
- Coût estimé après ces mesures : environ 40 minutes par version (PR + Release Windows). Les 8 versions restantes et
  quelques correctifs tiennent largement dans le quota mensuel.
- Option laissée au propriétaire : un dépôt **public** a des minutes illimitées et gratuites, mais rend le code visible.

| Phase | Version | Contenu | Livrable pour le propriétaire |
|---|---|---|---|
| 0 | v0.0.1 | Socle, CI, Release Windows | Une application vide qui s'installe et s'ouvre |
| 0 bis | v0.1.0 | Charte et maquette cliquable | Une maquette HTML à ouvrir en double-cliquant, et des captures **à valider** |
| 1 | v0.2.0 | Paramétrage et sécurité | Créer un projet chiffré, des utilisateurs, la structure, et les sauvegardes |
| 2 | v0.3.0 | Import et correspondance | Importer budget, réalisé et inducteurs depuis Excel, CSV ou ODS |
| 3 | v0.4.0 | Moteur de consolidation | Agrégation, éliminations, répartitions, versions et validation |
| 4 | v0.5.0 | Tableaux de bord — **version minimale utilisable** | Les 9 pages, la remontée vers la source, le constructeur de vues |
| 5 | v0.6.0 | Mode Budget pédagogique | Concordance avec les 2 fichiers Excel, scénarios, passerelle |
| 6 | v0.7.0 | Exports | PDF, PowerPoint et Excel au style cabinet |
| 7 | v0.8.0 | Bibliothèque de KPI | KPI sectoriels, éditeur de formules, recherche assistée |
| 8 | v0.9.0 | Partage | Wi-Fi local, tunnel, fichier figé |
| 9 | v1.0.0 | Finition et version officielle | Anglais, Windows, Mac et Linux, guide utilisateur |

---

## Phase 0 — Socle technique (v0.0.1)
**Objectif** : un dépôt structuré (ARCHITECTURE §2), une CI qui fonctionne, et une première Release Windows qui s'installe.

Tâches
- [x] Espace de travail : `crates/consolida-core` (bibliothèque + cible wasm32), `src-tauri` (Tauri 2), `web` (React, TypeScript, Vite, Tailwind, shadcn), `viewer`, et l'espace de travail pnpm.
- [x] `Money`, arrondi par le plus grand reste, avec tests et proptest (premier invariant).
- [x] `Backend` (interface TypeScript) + `MockBackend` (WASM) + `TauriBackend` (une commande `app_info`).
- [x] Écran « Hello Consolida » qui respecte déjà les jetons de DESIGN.md (thème clair et sombre).
- [x] i18n `fr` et `en` en place, sans aucun texte en dur.
- [x] `ci.yml`, `release.yml`, `release-officielle.yml` (ARCHITECTURE §10), avec les caches.
- [x] Étape CI de vérification des licences ; `cargo deny`.
- [x] Premier test Playwright (mode navigateur) et captures en artefact.
- [x] `CHANGELOG.md`, `release-notes/v0.0.1.md` (comprenant la procédure de premier lancement Windows et Mac).
- [x] Vérification que les fichiers de `fixtures/pedagogique/` s'ouvrent (test de lecture avec SheetJS).

Critères d'acceptation
- [x] La CI est au vert sur la PR.
- [x] Après la fusion, une Release v0.0.1 contient : un `.exe` (NSIS), `Consolida_0.0.1_portable_win64.zip`, `Consolida_0.0.1_source.zip`, des captures PNG et la note de version.
- [x] L'application s'installe et s'ouvre sur Windows (test manuel du propriétaire) ; la bascule clair / sombre fonctionne.

**Prompt de lancement**
```
Phase 0. Lis CLAUDE.md, puis docs/ARCHITECTURE.md et docs/PLAN.md (Phase 0). Mets en place le socle technique complet décrit dans la Phase 0 : espace de travail, cœur Rust avec Money et ses tests, interface minimale conforme aux jetons de DESIGN.md, i18n, les trois workflows GitHub Actions et la vérification des licences. Je n'ai pas de terminal : tout doit se compiler dans le cloud ou dans GitHub Actions. Termine par une PR, et dis-moi exactement sur quoi cliquer.
```

---

## Phase 0 bis — Charte et maquette cliquable (v0.1.0) ⛔ point de validation
**Objectif** : obtenir **l'accord du propriétaire sur le rendu** avant tout développement fonctionnel.

Tâches
- [x] Jetons complets (DESIGN §2) dans `web/src/styles`, configuration Tailwind, thèmes clair et sombre, police Inter embarquée.
- [x] Composants personnalisés : boutons, champs, carte de KPI, tableau financier, puces de statut, état vide, squelette, notification, panneau latéral, assistant, palette de commandes.
- [x] Enveloppes ECharts : cascade, carte de chaleur, tendance, mini-courbe, barres triées, avec les thèmes.
- [x] Générateur des **données de démonstration** (ARCHITECTURE §11), même si les calculs sont encore partiellement simulés.
- [x] Les **6 écrans** de DESIGN §7, en clair et en sombre, navigables.
- [x] Construction de la maquette en **fichier HTML unique** (`prototype.html`) jointe à la Release, avec les captures PNG (6 écrans × 2 thèmes, plus le mobile).
- [x] Page « Charte » interne (`/styleguide`) qui présente tous les jetons et composants.

Critères d'acceptation
- [x] `prototype.html` s'ouvre par un double-clic sous Windows, sans Internet. *(vérifié en local : ouverture `file://`, aucune requête réseau ; à confirmer par le propriétaire sous Windows)*
- [x] La checklist de DESIGN §9 est cochée pour les 6 écrans (voir la PR ; permissions par rôle : sans objet avant la phase 1).
- [x] **Le propriétaire écrit « Maquette validée »** (ou demande des ajustements, à intégrer dans des versions v0.1.x). **Ne pas démarrer la phase 1 sans cette validation.** *(validée le 30/11/2026)*
- [x] Les captures validées sont enregistrées comme **références** Playwright (`web/e2e/__screenshots__/reference/`).

**Prompt de lancement**
```
Phase 0 bis. Lis CLAUDE.md et docs/DESIGN.md en entier. Construis la charte (jetons, composants, thèmes clair et sombre) et la maquette cliquable des 6 écrans de DESIGN §7, avec les données de démonstration. Le rendu doit être premium et moderne : registre « logiciel épuré » pour l'application, registre « cabinet » pour les tableaux de bord. Livre prototype.html (fichier unique) et les captures dans la Release, puis attends ma validation avant toute autre phase.
```

---

## Phase 1 — Paramétrage et sécurité (v0.2.0)
Tâches
- [x] Format `.cbh`, SQLCipher, enveloppes de clés (mot de passe et récupération), migrations (ARCHITECTURE §3.1 à §3.2, §6).
- [x] Création et ouverture d'un projet, écran de connexion, clé de récupération (affichage unique, impression, confirmation), verrouillage après inactivité, délai exponentiel après des échecs.
- [x] Utilisateurs, rôles et périmètres ; la matrice du PRD §13.1 dans `permissions.rs`, avec des tests table par table.
- [x] Journal d'audit chaîné et `audit_verify`.
- [x] Sauvegardes toutes les 3 minutes (si modification), rotation, sauvegardes manuelles nommées, restauration (PRD §13.2).
- [x] *(entités et BU en v0.2.0 ; le reste en v0.2.2)* Paramétrage : holding (logo, couleur d'accent → thème dérivé), entités, BU (type budgétaire, rôle), axes (matrice), regroupements, plan de postes (modèles + éditeur en arbre), règles de correspondance, devises et taux, unités d'inducteurs, seuils, clés de répartition, règles de flux internes.
- [x] Assistant de premier paramétrage (EX-F04, v0.2.2) ; ouverture des données de démonstration (EX-F05, ✅ v0.2.0).

Critères d'acceptation
- [x] Un fichier `.cbh` est illisible sans le mot de passe (test : ouverture par SQLite sans clé → échec).
- [x] La récupération par la clé fonctionne ; un mauvais mot de passe 5 fois de suite provoque un délai croissant.
- [x] Test e2e : un contrôleur d'entité ne voit que son périmètre ; la direction ne peut rien modifier.
- [x] Une altération manuelle du journal est détectée par `audit_verify`.
- [x] La rotation des sauvegardes est testée avec une horloge simulée (1 heure, 24 heures, 30 jours, 12 mois).
- [ ] Captures conformes aux références de la maquette.

**Prompt de lancement**
```
Phase 1. Relis CLAUDE.md (§7 Sécurité), puis ARCHITECTURE §3 et §6, et PRD §2, §3 et §13. Implémente le fichier projet chiffré, l'authentification, les rôles et les périmètres, le journal chaîné, les sauvegardes avec rotation, et tout le paramétrage, en respectant la maquette validée. Écris les tests de sécurité et de permissions. PR + Release v0.2.0.
```

---

## Phase 2 — Import et correspondance (v0.3.0)
Tâches
- [x] Lecture xlsx, xls, xlsm, csv et ods (SheetJS dans un Web Worker), avec les limites de sécurité (ARCHITECTURE §4). *(v0.3.0)*
- [x] Assistant en 9 étapes (PRD §4.3) : détection de l'en-tête, de l'orientation et des intitulés de mois fr et en, correspondance des colonnes, contexte, correspondance des postes avec suggestions, contrôles, aperçu, validation Ajouter ou Remplacer.
- [x] Formats de nombre marocains (EX-I10) ; annulation d'un lot (EX-I12) ; traçabilité de chaque ligne (EX-I14). *(v0.3.0)*
- [x] Profils d'import mémorisés (EX-I11) ; modèles Excel standard téléchargeables (EX-I13). *(v0.3.1)*
- [x] Import des inducteurs, des taux de change et de la structure. *(v0.3.1)*
- [x] Revalidation complète côté Rust ; journalisation. *(v0.3.0)*

Critères d'acceptation
- [x] Jeu de tests de fichiers « difficiles » (en-têtes décalés, cellules fusionnées, mois en lignes, nombres « 1 234,50 », « (12 000) », « 5 000 DH », CSV Windows-1252) importés sans erreur.
- [x] 100 000 lignes importées en moins de 30 secondes (test de performance en CI, mode natif). *(v0.3.1 : environ 6 s, même en mode debug)*
- [x] Le réimport d'un fichier identique est signalé ; une ligne non reliée bloque la validation ou va dans « À classer », selon le paramétrage.
- [x] Test d'injection : un CSV contenant `=cmd|…` est stocké comme texte et jamais évalué.

**Prompt de lancement**
```
Phase 2. Relis PRD §4 et ARCHITECTURE §4. Implémente l'import complet avec l'assistant en 9 étapes, la correspondance mémorisée, les profils, l'annulation de lot et la traçabilité ligne à ligne. Crée un jeu de fichiers de test difficiles, fictifs, dans fixtures/import/. PR + Release v0.3.0.
```

---

## Phase 3 — Moteur de consolidation, versions et validation (v0.4.0)
Tâches
- [x] `consolidate_query` (ARCHITECTURE §5.2) : périmètres, conversion, agrégation, éliminations et tableau de réciprocité, répartitions en cascade, couverture, références de remontée.
- [x] Écarts (sens favorable), volume, prix et mix, atterrissage (3 méthodes).
- [x] Versions, statuts par entité, verrouillage et duplication ; commentaires et messages clés ; seuils qui imposent un commentaire.
- [x] Cache des requêtes et invalidation.

Critères d'acceptation
- [x] Tous les invariants de CLAUDE.md §6 sont testés (proptest sur des structures aléatoires).
- [x] Sur les données de démonstration : l'écart de réciprocité volontaire apparaît sur la ligne dédiée ; la BU qui n'a que des charges est exclue de la marge et signalée par la couverture.
- [x] Une requête « holding entier, 12 mois, 3 versions » sur 1 million de faits répond en moins de 1,5 seconde (test de performance).
- [x] Une écriture sur une version verrouillée échoue et est journalisée (`DENIED_LOCKED` : modification, suppression, import, annulation de lot, changement de statut).

**Prompt de lancement**
```
Phase 3. Relis ARCHITECTURE §5 et PRD §5 à §7. Implémente le moteur de consolidation dans consolida-core, avec les éliminations, les répartitions, la couverture, les écarts, le volume, le prix et le mix, et l'atterrissage, ainsi que les versions et le circuit de validation. Teste tous les invariants avec proptest. PR + Release v0.4.0.
```

---

## Phase 4 — Tableaux de bord (v0.5.0 → v0.5.2) ★ version minimale utilisable
Découpage annoncé au propriétaire (03/12/2026) : v0.5.0 = filtres, D01, D02, remontée ; v0.5.1 = D03, D04,
D05, D06, D09 (et l'Analyse des écarts sur les filtres communs) ; v0.5.2 = D07, D08, D11, D12, D13, palette.

Tâches
- [x] Barre de filtres commune (EX-D00), synchronisée avec l'URL. *(v0.5.0)*
- [x] Pages D01 à D09 (PRD §8), avec les règles éditoriales de DESIGN §6 (titres-messages générés automatiquement et modifiables, sous-titres, sources). *D01 et D02 en v0.5.0 ; D03 à D06 et D09 en v0.5.1 ; D07 en v0.5.2. D08 (pédagogie) reste sur les données de démonstration jusqu'à la phase 5 (v0.6.0), décision du propriétaire du 04/12/2026.*
- [x] Remontée vers la source (EX-D10) dans un panneau latéral, jusqu'à la ligne importée ; fil d'Ariane. *(v0.5.0)*
- [x] Constructeur de vues (EX-D11) et vues enregistrées ; reporting par poste (EX-D12). *(v0.5.2)*
- [x] Version mobile (EX-D13), testée à 390 × 844. *D01 en v0.5.0 ; D03 à D06 et D09 en v0.5.1 ; D07, D11, D12, onglet KPI et test « aucun défilement horizontal » en v0.5.2.*
- [x] Palette de commandes complète. *(v0.5.2 : pages, entités et BU, postes, version comparée, vues enregistrées, thème, langue, import)*

Critères d'acceptation
- [x] Chaque page s'affiche en moins de 2 secondes sur le jeu de performance. *(D01 à D07, D09, D11, D12 : test sur 1 million de montants)*
- [x] Le total de chaque tableau est égal au total renvoyé par le cœur (test e2e). *(D01 à D07, D09, D11, D12)*
- [x] La remontée depuis une carte de KPI mène à la ligne importée (test e2e).
- [ ] Captures conformes aux références (écart visuel inférieur au seuil Playwright).
- [ ] La checklist de DESIGN §9 est cochée pour chaque page.

**Prompt de lancement**
```
Phase 4. Relis PRD §8 et DESIGN.md en entier (surtout §6). Construis les 9 pages de tableau de bord, la barre de filtres commune, la remontée vers la source, le constructeur de vues et la version mobile, fidèles à la maquette validée et au registre « cabinet ». C'est la version minimale utilisable : la qualité visuelle est prioritaire. PR + Release v0.5.0.
```

---

## Phase 5 — Mode Budget pédagogique (v0.6.0 → v0.6.2)
Tâches
- [x] **Rétro-analyse** des formules des 2 fichiers de `fixtures/pedagogique/`, documentée dans `crates/consolida-core/src/pedagogy/RULES.md` (règle, onglet!cellule d'origine, exemple chiffré). **À présenter au propriétaire avant de coder le moteur.** *Faite le 04/12/2026 ; 4 points soumis au propriétaire (RULES.md §4).*
- [x] Tables `ped_*` (ARCHITECTURE §3.4) ; moteurs statistique et nominatif (ARCHITECTURE §5.5) ; calendrier mensuel ; scénarios. *v0.6.0 : modèle conservé dans le fichier projet (catalogue `PEDAGOGY`, un enregistrement par méthode), recalculé à chaque lecture ; calendrier par semestre et promotion ; scénarios de `COÛT PÉDAGOGIQUE`.*
- [x] Import des onglets de saisie et **contrôle de concordance** avec les valeurs calculées par Excel (EX-PE70). *v0.6.0 : import des onglets de saisie ; v0.6.1 : à l'import, comparaison avec les totaux mis en cache par Excel (`06_Synthèse` : 92 totaux ; `DASHBOARD` : 39 totaux), écarts affichés ligne à ligne (0 écart sur les deux classeurs de référence).*
- [x] Écrans : *v0.6.0 : page D08. v0.6.1 : vue « Hypothèses » (paramètres, scénario statistique, effectifs, affectations nominatives en grille avec recherche et lignes sans enseignant, enseignants par code), journalisée ; bascule d'une filière au nominatif. v0.6.2 : descriptifs versionnés (copie, renommage, lignes) et rattachement des promotions, comparateur de descriptifs, grille des taux, scénarios (variantes) éditables et comparés côte à côte, natures de séance et calendrier nominatif.* filières et promotions, descriptifs (versionnés, affectation, comparateur), natures de séance, grille des taux, référentiel des enseignants (noms masquables), affectations nominatives (éditeur en grille), calendrier, paramètres (retenue à la source, stages, surveillance, chiffre d'affaires), scénarios côte à côte, page D08.
- [x] Synthèses par enseignant (permanents et vacataires), avec les droits sur les salaires. *v0.6.0 : visibles des seuls rôles autorisés (loi 09-08) ; les autres voient les agrégats.*
- [x] Export Excel du budget pédagogique (EX-PE72). *v0.6.1 : valeurs seules, feuilles proches des classeurs de référence, textes neutralisés, enseignants par code, réservé aux rôles qui voient les salaires et journalisé.*
- [x] Passerelle vers le budget complet (EX-PE80 et EX-PE81). *v0.6.1 : comptes, calendrier et frais de scolarité paramétrables ; base des permanents choisie à la publication ; publication en lot d'import qui remplace la précédente de la même cible ; annulation qui la retire.*

Critères d'acceptation
- [x] **Test `pedagogy_matches_excel_fixtures` au vert** : toutes les valeurs de `expected_results.json` sont retrouvées à 1 MAD, 0,1 h et 1e-4 près.
- [x] *(v0.6.1)* Bascule d'une filière du statistique au nominatif, avec génération des lignes d'affectation.
- [x] Un scénario « semi-permanents passés vacataires à 300 MAD de l'heure » (libellé corrigé le 04/12/2026, conforme au fichier) reproduit le résultat de l'onglet `COÛT PÉDAGOGIQUE` du fichier Architecture.
- [x] *(v0.6.1)* Une publication par la passerelle crée un lot traçable dans le budget complet, et son annulation le retire.
- [x] *(v0.6.2)* Deux descriptifs d'une filière se comparent à effectifs identiques (EX-PE12) ; les scénarios se comparent côte à côte (EX-D08).

**Prompt de lancement**
```
Phase 5. Relis PRD §10 et ARCHITECTURE §3.4 et §5.5. Commence par rétro-analyser les formules des deux fichiers de fixtures/pedagogique/ et rédige RULES.md ; présente-le-moi avant de coder le moteur. Ensuite, implémente les moteurs statistique et nominatif, le calendrier, les scénarios, l'import avec le contrôle de concordance, les écrans et la passerelle. Le test de concordance avec expected_results.json doit être au vert. PR + Release v0.6.0.
```

---

## Phase 6 — Exports (v0.7.0 → v0.7.2)
Découpage (04/12/2026) : **v0.7.0** export Excel et droits ; **v0.7.1** PowerPoint ; **v0.7.2** PDF.

Tâches
- [ ] PDF (EX-E01) : route d'impression, page de garde, sommaire, pagination, notes et sources. *(v0.7.2)*
- [x] PowerPoint (EX-E02) : pptxgenjs, graphes natifs (barres, courbes, cascade simulée par des barres empilées), titres-messages, gabarit aux couleurs du holding. *(v0.7.1)*
- [x] Excel (EX-E03) : un onglet par vue, formats, volets figés, neutralisation des injections. *(v0.7.0)*
- [x] Respect des droits et du masquage des noms (EX-E04). *(v0.7.0)*

Critères d'acceptation
- [ ] Les exports des 9 pages sont produits, et des captures des PDF et des diapositives sont jointes à la Release.
- [ ] Le fichier PowerPoint s'ouvre et se modifie dans PowerPoint, LibreOffice et Google Slides (graphes modifiables).
- [ ] Le test des droits passe : un export par un contrôleur d'entité ne contient aucun salaire.

**Prompt de lancement**
```
Phase 6. Relis PRD §14 et DESIGN §6. Implémente les exports PDF, PowerPoint (graphes natifs modifiables) et Excel, au style rapport de cabinet, en respectant les droits et le masquage des noms. PR + Release v0.7.0.
```

---

## Phase 7 — Bibliothèque de KPI (v0.8.0)
Tâches
- [ ] Langage de formules (ARCHITECTURE §5.4) : analyse lexicale et syntaxique, validation, évaluation, tests.
- [ ] Bibliothèque intégrée (EX-K02) : fiches complètes (formule, interprétation, sens, référence). **Liste des fiches à soumettre au propriétaire pour validation.**
- [ ] Éditeur de KPI personnalisés, cibles et références par entité, page D07 enrichie.
- [ ] Recherche assistée (EX-K04) : consentement, ouverture du navigateur système (liste blanche d'URL), import et export d'un fichier de KPI au format JSON (schéma documenté + modèle vierge).

Critères d'acceptation
- [ ] Au moins 15 KPI transversaux, 12 pour l'enseignement supérieur, 10 pour la santé, et 6 pour chacun des autres secteurs.
- [ ] Une formule invalide est refusée avec un message clair ; une division par zéro affiche « n.d. ».
- [ ] Aucun appel réseau émis par l'application elle-même pendant la recherche assistée (test).

**Prompt de lancement**
```
Phase 7. Relis PRD §11 et ARCHITECTURE §5.4. Implémente le langage de formules, la bibliothèque de KPI par secteur (soumets-moi la liste des fiches pour validation), l'éditeur et la recherche assistée par le navigateur système avec import JSON. PR + Release v0.8.0.
```

---

## Phase 8 — Partage (v0.9.0)
Tâches
- [ ] Instantanés chiffrés (ARCHITECTURE §8) ; visualiseur `viewer/` en fichier unique, adapté au mobile, conforme à DESIGN §8.
- [ ] Canal Wi-Fi : serveur axum, QR code, PIN, expiration, révocation, journal des accès.
- [ ] Canal tunnel : sidecar `cloudflared` (empreinte vérifiée en CI), activation explicite avec un avertissement, extraction de l'URL, arrêt automatique.
- [ ] Canal fichier : HTML autonome chiffré par un code.
- [ ] Écran « Partages actifs ».

Critères d'acceptation
- [ ] Test : la clé n'apparaît jamais dans les requêtes reçues par le serveur ; sans PIN, aucun contenu n'est servi ; après 5 PIN faux, l'accès est bloqué ; un lien expiré ou révoqué renvoie une page « Lien expiré ».
- [ ] Le visualiseur s'affiche correctement à 390 × 844 (captures).
- [ ] Le fichier HTML figé s'ouvre hors ligne, et seulement avec le bon code.

**Prompt de lancement**
```
Phase 8. Relis PRD §12 et ARCHITECTURE §8. Implémente le partage en lecture seule par Wi-Fi local, par tunnel Cloudflare rapide et par fichier HTML chiffré, avec les instantanés chiffrés, le PIN, l'expiration, la révocation et le journal des accès. PR + Release v0.9.0.
```

---

## Phase 9 — Finition et version officielle (v1.0.0)
Tâches
- [ ] Traduction anglaise complète, revue des débordements de texte ; préparation de l'arabe (propriétés CSS logiques vérifiées, tests de mise en page de droite à gauche sur 2 écrans).
- [ ] Audit d'accessibilité (axe-core dans Playwright) et de performance (le jeu de 1 million de faits).
- [ ] Audit de sécurité : relecture des capacités Tauri, de la CSP, des commandes IPC, des dépendances (`cargo audit`, `pnpm audit`).
- [ ] `docs/GUIDE_UTILISATEUR.md`, en français, avec captures : installation (premier lancement Windows et Mac), création d'un projet, import, consolidation, tableaux de bord, pédagogie, exports, partage, sauvegardes et restauration, clé de récupération.
- [ ] Version officielle : `release-officielle.yml` → Windows, macOS et Linux.

Critères d'acceptation
- [ ] Aucune violation axe-core de niveau « serious » ou « critical ».
- [ ] Aucune vulnérabilité « high » non traitée.
- [ ] La Release v1.0.0 contient les installeurs des 3 systèmes, le zip portable Windows, le zip du code source, le guide et la note de version.

**Prompt de lancement**
```
Phase 9. Finalise : traduction anglaise, préparation de l'arabe, audits d'accessibilité, de performance et de sécurité, guide utilisateur illustré en français. Ensuite, dis-moi de lancer le workflow « Version officielle » pour produire la v1.0.0 pour Windows, macOS et Linux.
```

---

## Prompt de reprise (à coller au début de toute nouvelle session)
```
Reprise du projet Consolida. Lis CLAUDE.md, puis le Journal d'avancement de docs/PLAN.md. Dis-moi en 5 lignes où nous en sommes et ce que tu vas faire dans cette session, puis continue la phase en cours en respectant les critères d'acceptation. Rappel : je n'ai pas de terminal.
```

## Prompt de correction (après un test de la Release)
```
J'ai testé la Release vX.Y.Z. Voici mes retours : [décrire, avec des captures si possible]. Corrige-les dans une version vX.Y.(Z+1), en respectant CLAUDE.md, et ajoute un test qui empêche chaque problème de revenir.
```

---

## Journal d'avancement
> Claude Code ajoute une entrée datée **à chaque session**. Format : date · phase · fait · reste à faire · décisions et questions pour le propriétaire · risques.

- 27/11/2026 · Préparation · Cahier des charges validé par le propriétaire (PRD, ARCHITECTURE, DESIGN, PLAN). Fichiers de référence pédagogiques anonymisés déposés dans `fixtures/pedagogique/`. · Prochaine étape : Phase 0.
- 28/11/2026 · Phase 0 (v0.0.1) · **Fait** : dépôt remis en ordre (cahier des charges à la racine, guides dans `docs/pack/`) ; espace de travail Rust + pnpm ; `consolida-core` (`Money` en centimes vérifiés, répartition au plus grand reste exacte en `i128`, 21 tests dont 5 proptest) ; cœur compilé en WASM ; Tauri 2 (commandes `app_info` et `money_allocate`, CSP stricte, capacités minimales) ; interface React avec jetons DESIGN §2, thèmes clair/sombre/système, i18n fr/en ; `Backend` (`TauriBackend`, `MockBackend`) avec types générés par `ts-rs` ; 20 tests Vitest (dont lecture des 2 fixtures avec SheetJS, contrastes, parité i18n) ; 21 tests Playwright (3 tailles × 2 thèmes, aucune requête externe, clavier) ; `ci.yml`, `release.yml`, `release-officielle.yml` ; `cargo deny` et contrôle des licences JavaScript ; compilation Tauri Linux validée dans le cloud. · **Reste** : CI verte sur la PR, Release v0.0.1 après fusion, test manuel sous Windows par le propriétaire. · **Décisions du propriétaire (28/11)** : (1) licence OFL-1.1 autorisée pour les polices embarquées uniquement ; (2) les salaires et taux du fichier Architecture seront remplacés par des **chiffres fictifs** en phase 5 (valeurs attendues recalculées) ; (3) recommandations appliquées : branche imposée par la session cloud, régénération des valeurs mal extraites de `expected_results.json` (Santé, ~20 indicateurs décalés) en phase 5 avec validation, calcul pédagogique en `Decimal` arrondi une seule fois, SheetJS 0.20.3 embarqué dans `vendor/` avec contrôle d'intégrité en CI, `ts-rs` plutôt que `specta`, CI limitée aux PR et à `main`. · **Question ouverte** : le vert « favorable » validé `#0E8A5F` n'atteint que 4,36:1 sur fond blanc (AA petit texte = 4,5:1) ; en attendant la décision, il n'est utilisé que pour les icônes et graphiques (seuil 3:1). · **Risques** : première compilation Windows uniquement en CI ; quota GitHub Actions (≈ 30 à 50 min par Release Windows).
- 30/11/2026 · Phase 0 · **Validée par le propriétaire** : Release v0.0.1 installée et testée sous Windows (thèmes, langue, répartition). Décision sur le vert « favorable » : `#0E8A5F` pour les graphes, `#0B7A54` (`--positive-text`) pour le petit texte.
- 30/11/2026 · Phase 0 bis (v0.1.0) · **Fait** : générateur déterministe du Groupe Atlas en Rust (`consolida-core::demo` : faits mensuels sur 2 exercices, éliminations intragroupe avec écart de réciprocité isolé, couverture, cascades, top écarts, carte de chaleur, remontée vers les lignes sources, budget pédagogique simulé, session d'import d'exemple) avec 20 nouveaux tests (dont les invariants 1, 3, 4, 6 et 8) ; jetons complets (densité, palette des graphes, `--positive-text`, accent dérivé de la couleur du holding en OKLCH avec contraste AA garanti) ; composants (boutons, champs, carte de KPI, tableau financier dépliable, puces, état vide, erreur, squelettes, notifications, panneau latéral, assistant, palette de commandes Ctrl+K, infobulles de valeur exacte) ; enveloppes ECharts (cascade, carte de chaleur, tendance, mini-courbe, barres) ; les 6 écrans de DESIGN §7 + `/styleguide`, en clair et en sombre, fr et en ; `prototype.html` autonome (2,4 Mo) ; 15 tests Playwright × 3 tailles + 32 captures. · **Reste** : validation de la maquette par le propriétaire (« Maquette validée »), puis enregistrement des captures comme références Playwright. **Ne pas démarrer la phase 1 avant.** · **Décisions** : générateur de démonstration en Rust plutôt que dans `fixtures/demo/` (ARCHITECTURE §11 mis à jour) ; budget pédagogique de la maquette **simulé** (bandeau visible), le moteur conforme aux fichiers Excel restant en phase 5 ; nouvelles dépendances `echarts`, `@radix-ui/react-dialog`, `@radix-ui/react-tooltip`, `cmdk` (licences Apache-2.0 / MIT). · **Risques** : aucun bloquant ; la barre de filtres est encore décorative (période, versions, périmètre) jusqu'à la phase 4.
- 30/11/2026 · Phase 0 bis (v0.1.0) · **Maquette validée par le propriétaire** (testée avec `prototype.html` envoyé directement, la CI GitHub étant bloquée). Les 32 captures sont enregistrées comme références Playwright dans `web/e2e/__screenshots__/reference/`. · **Reste** : la CI de la PR n° 2 n'a pas pu s'exécuter (limite de facturation GitHub Actions : « recent account payments have failed or your spending limit needs to be increased ») ; relance prévue après le renouvellement du quota le 01/12/2026, puis fusion et Release v0.1.0. · **Prochaine étape** : phase 1 (paramétrage et sécurité), à lancer par le propriétaire avec le prompt de lancement.
- 02/12/2026 · Phase 1, partie 1/2 (v0.2.0) · **Fait** : fichier projet `.cbh` chiffré (SQLCipher, clé de données aléatoire de 256 bits enveloppée par le mot de passe de chaque utilisateur, Argon2id 64 Mo, et par la clé de récupération ; XChaCha20-Poly1305) ; migrations versionnées ; création de projet avec clé de récupération affichée une seule fois, impression et case obligatoire ; connexion, délai croissant après des échecs (1 s, 2 s, 4 s… jusqu'à 5 min), verrouillage après 10 minutes d'inactivité, récupération par la clé ; utilisateurs, 6 rôles et périmètres (matrice du PRD §13.1 codée et testée ligne par ligne dans `consolida-core`) ; journal d'audit chaîné SHA-256 et vérification d'intégrité dans l'interface (refus d'accès journalisés) ; sauvegardes toutes les 3 minutes si modification, rotation (1 h / 24 h / 30 j / 12 mois, testée avec une horloge simulée), sauvegardes nommées, restauration ; structure entités/BU modifiable ; démonstration avec 5 comptes (un par rôle). Tests : 75 tests du cœur, 7 tests du stockage chiffré, 35 tests Vitest, 83 tests Playwright dont 7 de sécurité et de permissions. · **Reste (v0.2.1)** : plan de postes (modèles + éditeur en arbre), correspondance, devises et taux, inducteurs, seuils, clés de répartition, flux internes, axes et regroupements, logo et couleur, assistant de premier paramétrage (EX-F04). · **Décisions** : (1) le `.cbh` est une archive contenant un en-tête (enveloppes) et la base SQLCipher ; on travaille sur une copie chiffrée et le fichier est réécrit de façon atomique après chaque modification ; (2) une seule commande IPC `rpc` dont la liste blanche est l'énumération Rust `Request` ; les chemins de fichiers ne viennent jamais de l'interface (dialogues ouverts côté Rust) ; (3) le délai après échecs est tenu en mémoire (un pirate qui copie le fichier n'est de toute façon freiné que par Argon2id) ; (4) la démonstration dans le navigateur utilise une dérivation de clé allégée (aucune donnée réelle) ; (5) la clé de récupération fait 52 caractères (256 bits, ARCHITECTURE §6) et non « 32 caractères » (PRD) : le PRD est aligné ; (6) `zip` passé en version 9 (6 failles corrigées dans les versions antérieures). (7) **validé par le propriétaire le 02/12/2026** : exception à C1 pour le seul composant `sqlcipher-src` (licences de domaine public de SQLite « blessing » et WTFPL de libtomcrypt). · **Risques** : la compilation de SQLCipher allonge la CI de quelques minutes.
- 02/12/2026 · Correctif v0.2.1 · **Signalé par le propriétaire** : l'application Windows v0.2.0 reste sur une page blanche. **Cause** : `freezePrototype` (tauri.conf.json) gèle `Object.prototype` ; ECharts 6.1 affecte `constructor` sur un objet ordinaire au chargement (`Scheduler.js`, `mockMethods`), ce qui lève une exception et empêche React de démarrer. Le défaut existait déjà dans l'exécutable v0.1.0 (la maquette avait été validée avec `prototype.html`, sans cette protection). **Correctif** : correctif local d'ECharts (`patches/echarts@6.1.0.patch`, `Object.defineProperty`) ; `web/src/harden.ts` gèle `Object.prototype` aussi dans le navigateur, pour que les 83 tests Playwright reproduisent l'environnement de bureau ; commandes Tauri de projet passées en asynchrone (Argon2id ne fige plus la fenêtre). · **Conséquence sur la numérotation** : la seconde moitié de la phase 1 (paramétrage) devient **v0.2.2**.
- 03/12/2026 · Phase 1, partie 2/2 (v0.2.2) · **Fait** : tout le paramétrage. Holding (nom, devise, logo PNG/SVG conservé dans le fichier chiffré, couleur appliquée à toute l'interface, délai de verrouillage, traitement des lignes sans correspondance) ; plan de postes en arbre (3 niveaux, nature et famille contrôlées) avec 4 modèles (CGNC simplifié, enseignement supérieur, clinique, générique international) qui n'écrasent jamais l'existant ; règles de correspondance par entité (exact, préfixe, plage, expression régulière) avec aperçu sur des lignes collées ; taux de change (texte décimal exact, jamais de nombre à virgule flottante) avec import collé contrôlé ligne par ligne ; unités d'inducteurs et modèles par secteur ; seuils de significativité ; clés de répartition (inducteur, prorata du CA, parts fixes totalisant 100 %) avec cascade sans boucle ; flux intragroupe ; jusqu'à 3 axes transverses, matrice BU × axes avec modification en masse ; regroupements d'entités ; assistant de premier paramétrage en 5 étapes ignorables (EX-F04) ; conversion de format avec sauvegarde préalable (EX-F07). Chaque écriture est réservée aux rôles Administrateur et Contrôleur groupe, validée par le cœur et journalisée ; les refus sont journalisés. Tests : 107 tests du cœur, 8 du stockage chiffré, 39 Vitest, 130 tests Playwright (nouveaux : référentiels, assistant, permissions avec 2 rôles, absence de débordement sur mobile). · **Reste** : phase 2 (import). Critère « captures conformes aux références » : à valider par le propriétaire sur les captures de la Release. · **Décisions** : (1) référentiels stockés dans une table `catalog` en JSON validé par le cœur (ARCHITECTURE §3.2, note) ; (2) **à confirmer par le propriétaire** : en cas de seuils multiples, le plus précis s'applique — poste, sinon entité, sinon défaut ; (3) répartition en cascade « step-down » : une BU déjà répartie ne reçoit plus de coûts ; (4) expressions régulières par la bibliothèque `regex-lite` (MIT/Apache-2.0, temps d'exécution linéaire, motif limité en taille : une règle ne peut pas figer l'application ; `regex` complet écarté car il doublait la taille du cœur WASM) ; (5) l'insensibilité à la casse des expressions régulières porte sur les lettres sans accent. · **Risques** : aucun nouveau.
- 03/12/2026 · Correctif v0.2.3 · **Demandé par le propriétaire** (test de l'assistant v0.2.2) : choisir un modèle de plan de postes par entité. Option retenue parmi 3 proposées : le plan de postes reste unique pour le groupe (les spécificités d'entité passent par les correspondances), mais plusieurs modèles peuvent être cochés et fusionnés ; l'assistant pré-coche un modèle par secteur présent ; même fonction dans Référentiels › Plan de postes (« Importer des modèles »). **Défaut corrigé** au passage : les modèles Enseignement supérieur et Clinique (et, pour 61/63/65/71, le CGNC) réutilisaient les mêmes codes pour des postes différents ; la fusion aurait perdu des postes (vérifié par un test e2e). Les modèles sectoriels reposent désormais sur le squelette du CGNC (3 niveaux ; codes sectoriels : suffixes 10–49 enseignement, 50–89 santé, 90–99 communs). Nouveaux tests : cohérence des codes partagés entre modèles, fusion de chaque paire de modèles, scénario e2e d'un groupe mixte. · **Reste** : phase 2 (import) ; règle des seuils toujours à confirmer. · **Risques** : aucun ; les projets existants ne sont pas modifiés.
- 03/12/2026 · Phase 2, partie 1/2 (v0.3.0) · **Fait** : moteur d'import dans `consolida-core` (`import::`) : détection de la ligne d'en-tête (titre fusionné écarté), de l'orientation (mois en colonnes, en lignes, colonne de période) et du rôle des colonnes ; lecture des montants marocains (« 1 234,50 », « (12 000) », « 5 000 DH », espaces insécables, signe en fin) relue à l'identique par un test proptest ; périodes fr/en (« Sept », « janv-27 », « 01/2027 », T1, S2, Année) ; correspondance par les règles de l'entité, sinon par le code identique du plan groupe, avec suggestions (libellé et préfixe de code, postes feuilles uniquement) ; contrôles (24 constats localisés ligne et colonne, dont doublons, BU d'un autre type, mois hors exercice, version verrouillée, hors périmètre, écart avec la ligne de total) ; aperçu poste × mois. Versions de données (onglet Référentiels › Versions). Lots et faits stockés (migration 3) : Ajouter ou Remplacer, annulation qui rétablit les montants remplacés, trace de chaque montant jusqu'à sa ligne source, journal d'audit. Interface : assistant en 9 étapes sur un vrai fichier (lu dans un Web Worker, empreinte SHA-256, alerte de réimport), « Relier » crée une règle mémorisée, historique des lots avec détail et annulation. Champs « Valeurs » des axes : titres « Code » / « Libellé » et exemples (validé par le propriétaire). 4 fichiers de test fictifs dans `fixtures/import/` (générés par `scripts/make-import-fixtures.mjs`). Tests : 132 tests du cœur, 15 du stockage, 44 Vitest, Playwright (4 scénarios d'import réel × 3 tailles, dont un rôle en lecture seule). · **Reste (v0.3.1)** : profils d'import (EX-I11), modèles Excel téléchargeables (EX-I13), import des inducteurs, des taux et de la structure, test de performance sur 100 000 lignes. · **Décisions** (validées par le propriétaire le 03/12/2026 pour (1) et les seuils ; (4) précisé) : (1) un trimestre, un semestre ou une année est réparti à parts égales sur ses mois, au centime près (méthode du plus grand reste) ; (2) un code du fichier identique à un code du plan groupe est relié automatiquement ; (3) les lignes de total sont écartées et comparées au total importé (avertissement en cas d'écart) ; (4) **l'exercice du groupe commence en juillet** (réponse du propriétaire) : une nouvelle entité démarre en juillet par défaut (assistant et Structure, modifiable) ; l'exercice « 2027 » court de juillet 2026 à juin 2027, et l'import propose ce début (modifiable à l'étape 5) ; (5) un lot remplacé ensuite ne peut être annulé qu'après l'annulation du lot qui le remplace ; (6) les montants ne sont imputés qu'à des postes « feuilles » (jamais à un sous-total). Le verrouillage des versions arrive en phase 3. **Règle des seuils confirmée** : poste, sinon entité, sinon défaut. Le projet de démonstration (fictif) garde ses exercices de septembre et de janvier. · **Risques** : aucun bloquant ; la lecture d'un très gros classeur reste limitée par la mémoire du navigateur intégré (100 Mo par fichier).
- 03/12/2026 · Économie du quota GitHub Actions (demande du propriétaire) · **Fait** : voir la section « Budget GitHub Actions » en tête de ce fichier (CI limitée aux PR, captures seules à la Release, macOS universel, durées maximales). Exercice commençant en juillet par défaut pour les nouvelles entités. Ces changements partiront avec la v0.3.1 (pas de PR séparée, pour ne pas consommer de minutes). · **Risques** : la construction macOS universelle n'a pas encore tourné ; elle sera vérifiée au premier lancement de « Version officielle ».
- 03/12/2026 · Phase 2, partie 2/2 (v0.3.1) — **phase 2 terminée** · **Fait** : (1) **type d'import** à choisir en tête de l'assistant : montants, inducteurs, taux de change, entités, business units ; (2) **inducteurs** : même assistant en 9 étapes, inducteur reconnu par son code ou son libellé (fr/en), sans contrôle de total ; (3) **profils d'import** (EX-I11) : à l'étape 9, « Enregistrer ces réglages comme profil » ; un fichier qui a le même en-tête est reconnu et les étapes 2 à 5 sont pré-remplies (bandeau, avec « Ne pas utiliser ») ; onglet « Profils » pour les consulter et les supprimer ; (4) **taux, entités, BU** : import en 2 étapes (fichier, puis colonnes et contrôles ligne à ligne : création ou mise à jour), tout ou rien ; (5) **modèles Excel** (EX-I13) : un bouton télécharge le modèle vierge de chaque type, avec un onglet d'aide et les codes du projet ; enregistrement par la boîte de dialogue du système dans l'application ; (6) test de performance : 100 000 lignes analysées, contrôlées et écrites dans la base chiffrée en environ 6 s (seuil : 30 s), exécuté à chaque PR ; (7) 3 fichiers de test fictifs de plus dans `fixtures/import/`. Tests : 145 tests du cœur, stockage et performance, 44 Vitest, Playwright (5 scénarios nouveaux × 3 tailles, dont un rôle en lecture seule), capture « 2-import-taux ». · **Reste** : rien pour la phase 2 ; prochaine étape : phase 3 (v0.4.0). · **Décisions** ((a) et (c) validées par le propriétaire le 03/12/2026, option 1 dans les deux cas) : (a) un inducteur de **flux** (heures, inscrits) donné par trimestre est réparti sur ses mois ; un inducteur de **niveau** (effectif, lits : agrégation moyenne ou dernière valeur) est recopié sur chaque mois ; (b) les inducteurs sont stockés comme les montants (même table, lot de type `DRIVERS`), donc annulables et traçables ligne à ligne ; (c) un import de taux, d'entités ou de BU met à jour les référentiels : il est journalisé mais **ne s'annule pas** (on corrige dans Référentiels ou Structure) ; une seule ligne refusée bloque tout le fichier ; (d) une entité créée par import démarre en juillet, secteur « Autre », devise du holding, détention 100 % (modifiable) ; (e) un taux exige une période avec l'année (« 07/2026 ») ; la devise cible est par défaut celle du holding. · **Risques** : aucun bloquant.
- 03/12/2026 · Phase 3, partie 1/2 (v0.4.0) · **Fait** : moteur de consolidation dans `consolida-core` (module `consolidation`) : périmètres (holding, entités, BU, regroupement, valeur d'axe), conversion tracée (taux, mois, type), modes agrégation et consolidation, éliminations intragroupe avec tableau de réciprocité et ligne `IC_DIFF`, répartitions en cascade (parts fixes, prorata du CA, inducteur), couverture des marges (BU complètes, charges seules, produits seuls), lignes « à classer » comptées, remontée de chaque cellule jusqu'aux lignes sources ; type de taux par version (Référentiels › Versions) ; service avec cache invalidé par toute écriture ; périmètre de données de l'utilisateur appliqué par le cœur ; la démonstration contient maintenant de vrais faits (B2027, R2027, R2026) et des inducteurs. Nouvel écran **Pilotage › Consolidation** (compte de résultat par famille et poste × versions, réciprocité, répartitions, couverture, points d'attention, remontée en panneau latéral). Tests : invariants §6.1 à §6.4, §6.6 et §6.8 en proptest (96 cas chacun), 8 exemples chiffrés, 5 tests sur la démonstration (le moteur reproduit le cube de démonstration au centime), performance 1 million de faits en ≈ 0,6 s en mode debug (seuil 1,5 s), 5 scénarios Playwright (écart remonté à la facture du siège, couverture, bascule de répartition sans création de centime, rôle limité à son entité, mobile). · **Reste (v0.4.1)** : écarts (sens favorable), volume/prix/mix, atterrissage (3 méthodes), statuts BROUILLON → SOUMIS → VALIDÉ → VERROUILLÉ, verrouillage et duplication des versions, commentaires et messages clés. · **Décisions du propriétaire (03/12/2026)** : (1) on répartit le coût **net** de la BU support, sur une ligne dédiée « Charges de structure réparties » ; (2) taux budget pour les budgets et scénarios, taux moyen pour le réalisé et l'atterrissage, modifiable par version ; un taux manquant prend le dernier taux connu du même type et est **signalé** ; (3) les bases de répartition (CA, inducteur) sont prises sur la **même période et la même version** que l'affichage. **Décisions techniques** : convention de signe « effet sur le résultat » dans le moteur ; une élimination ne change jamais le résultat (l'écart est reclassé, jamais absorbé) ; par défaut l'écran compare le réalisé au budget initial de l'exercice le plus récent, du début d'exercice au dernier mois réalisé. · **Risques** : la page Compte de résultat et la Synthèse restent alimentées par le générateur de démonstration jusqu'à la phase 4 (tableaux de bord branchés sur le moteur).
- 03/12/2026 · Phase 3, partie 2/2 (v0.4.1) · **Fait** : dans `consolida-core`, rapport d'écarts (sens favorable selon l'effet sur le résultat, écart en points de base, seuil poste › entité › défaut), décomposition **volume / mix / prix** des postes liés à un inducteur (nouveau champ « Inducteur d'activité » du plan de postes ; somme des trois effets = écart au centime par la règle du plus grand reste, testée en proptest), **atterrissage** par 3 méthodes avec choix poste par poste ; circuit des versions **BROUILLON → SOUMIS → VALIDÉ → VERROUILLÉ** par entité, commentaires obligatoires avant validation, verrouillage, déverrouillage motivé, duplication avec les données (lots copiés, traçables) ; commentaires en fil, réponses de la direction, messages clés ; toute écriture sur une version verrouillée refusée et journalisée. Nouveaux écrans **Pilotage › Analyse des écarts** (onglets Écarts et Atterrissage, messages clés, panneau de commentaires) et **Données › Versions et validation** ; « Version de référence » ajoutée dans Référentiels › Versions. Tests : 9 nouveaux tests du cœur (dont 4 scénarios du circuit sur la démonstration), 8 scénarios Playwright (effets, message clé, atterrissage, circuit complet jusqu'au verrouillage, duplication, contrôleur limité à son entité, direction en réponse seule, mobile). · **Reste** : phase 4 (tableaux de bord branchés sur le moteur). · **Décisions du propriétaire (03/12/2026)** : (1) volume / mix / prix par les **3 effets classiques** — volume = (Q réel − Q budget) × prix moyen budget ; mix = Σ Q réel BU × prix budget BU − Q réel × prix moyen budget ; prix = Σ Q réel BU × (prix réel − prix budget) ; le lien poste → inducteur se fait dans le plan de postes ; (2) méthode « tendance » = moyenne des **3 derniers mois réalisés**, modifiable de 1 à 12 ; (3) **commentaire obligatoire** avant validation d'une entité pour chaque poste dont l'écart **cumulé depuis le début d'exercice** par rapport à la version de référence (par défaut le budget initial du même exercice) dépasse le seuil (poste, sinon entité, sinon défaut) ; (4) **verrouillage** possible seulement quand toutes les entités avec données sont validées ; le déverrouillage exige un motif, est journalisé et rend la version au statut validé. · **Décisions techniques** : commentaires stockés dans le `catalog` (`kind = COMMENT`) et statuts par entité dans l'enregistrement de version, sans migration ; les commentaires restent possibles sur une version verrouillée (ils annotent, ne modifient pas les chiffres) ; la duplication exige le droit « Gérer la structure ». · **Risques** : la mémoire de session de Claude n'a pas pu enregistrer ces décisions (réglage du compte) : elles sont consignées ici et dans la note de version.
- 04/12/2026 · Phase 4, partie 1/3 (v0.5.0) · **Fait** : dans `consolida-core`, module `consolidation::dashboard` : synthèse D01 (6 indicateurs dont marge d'EBITDA et indicateur par unité d'inducteur, mini-courbes de l'exercice, cascade par ligne et par entité, top 5 favorables et défavorables poste × entité), compte de résultat par SIG D02 (familles, postes, entités, BU, lignes système, soldes, colonnes N-1 et atterrissage, couverture des marges), **titres-messages générés** par le cœur, **titres modifiables** et journalisés (contrôleurs groupe seulement), mention de source (versions, lots, date d'extraction). Interface : barre de filtres commune (période mois / cumul / exercice / libre, version analysée, référence, N-1, périmètre, mode, répartition, unité) **inscrite dans l'adresse** (un lien partagé rouvre la même vue), panneau de remontée avec fil d'Ariane jusqu'à la ligne importée (fichier, onglet, auteur, date). Les pages Synthèse et Compte de résultat ne lisent plus les données de démonstration figées : un projet vide affiche un état vide illustré. Tests : 10 tests cœur (invariants au centime), tests e2e (total de la carte = total du compte de résultat, somme des lignes sources = chiffre affiché, filtres dans l'adresse, 3 rôles). **Reste** : v0.5.1 (D03, D04, D05, D06, D09, Analyse des écarts sur les filtres communs), v0.5.2 (D07, D08, D11, D12, D13, palette). **Décisions** : l'Analyse des écarts garde ses propres choix jusqu'en v0.5.1 ; en vue « Exercice », le réalisé partiel est comparé au budget annuel (l'atterrissage donne la fin d'année). **Risques** : aucun nouveau.
- 04/12/2026 · Phase 4, partie 2/3 (v0.5.1) · **Fait** : dans `consolida-core`, cascade des écarts D03 (par poste, par entité, par effet volume / mix / prix / autres postes ; variante atterrissage = réalisé jusqu'au dernier mois réalisé + référence des mois restants, comparé à la référence de l'exercice), carte de chaleur D04 (postes × entités ou BU, statut selon le seuil de l'entité ou le seuil par défaut, gravité au-delà de 2 × le seuil), tendances D05 (12 ou 24 mois, 4 indicateurs, atterrissage central = budget restant, zone = minimum et maximum des méthodes budget, tendance 3 mois et N-1 — cette dernière seulement si N-1 couvre tous les mois restants), axes transverses D06 (marge seulement sur les BU avec produits et charges, couverture renvoyée), contrôles D09 (7 contrôles ; l'intégrité du journal n'est vérifiée que pour les rôles qui peuvent le lire). Interface : 5 nouvelles pages sur la barre de filtres commune, avec titres-messages générés, sources et remontée aux lignes ; l'Analyse des écarts suit les filtres communs. Tests : 8 tests cœur au centime + concordance sur la démonstration, temps < 0,2 s sur 1 million de montants, tests e2e (la cascade aboutit au résultat net du compte de résultat, clic sur une case de la carte de chaleur, 24 mois, axes, contrôles avec `ctrl.ua` sans accès au journal), captures PC et mobile en clair et sombre. **Reste** : v0.5.2 (D07, D08, D11, D12, D13, palette de commandes). **Décisions** : la cascade « par effet » ne décompose en volume / mix / prix que les postes liés à un inducteur, les autres forment « Autres postes » ; la zone d'incertitude ne prend pas de méthode N-1 incomplète. **Risques** : aucun nouveau.
- 04/12/2026 · Phase 4, partie 3/3 (v0.5.2) · **Fait** : dans `consolida-core`, **KPI sectoriels D07** (catalogue de 15 indicateurs : 6 tous secteurs — marge brute, EBITDA, résultat d'exploitation, poids de la masse salariale et des charges externes, couverture des charges — 5 enseignement supérieur — chiffre d'affaires, coût complet et masse salariale par étudiant, coût par heure d'enseignement, heures par étudiant — 4 santé — taux d'occupation des lits, durée moyenne de séjour, chiffre d'affaires et coût par journée), calculés par secteur sur les entités du périmètre, avec la liste des indicateurs non calculables et des inducteurs à importer ; **reporting par poste D12** (un poste ou une famille, par poste, entité, BU, axe et mois ; charges lues en valeur absolue) ; **constructeur de vues D11** (1 ou 2 dimensions en lignes, mesures ou mois en colonnes, familles retenues, 5 visuels) et **vues enregistrées** dans le fichier projet (auteur ou administrateur pour modifier, auditeur en lecture, journalisées). Démonstration enrichie : heures d'enseignement, lits, journées et admissions. Interface : pages `/kpi`, `/lines`, `/views`, palette de commandes sur les données réelles (entités et BU → périmètre, postes → reporting, changement de version comparée, vues), onglet mobile « KPI » à la place de « Pédago » (la pédagogie reste dans « Plus »). Correction : la Synthèse débordait de 18 px sur téléphone (tableau des principaux écarts), ce qui décalait la barre d'onglets ; un test e2e vérifie désormais l'absence de défilement horizontal sur 7 pages. Tests : 3 nouveaux tests cœur (secteurs selon le périmètre, occupation exacte, reporting = compte de résultat, vues = moteur, droits sur les vues), performance < 0,2 s, 19 tests e2e (2 rôles, PC et mobile), captures 20 à 22 en clair et sombre. **Reste** : phase 4 terminée hormis la comparaison aux captures de référence (en attente de validation des captures par le propriétaire) ; D08 sur le moteur en v0.6.0 ; cibles et éditeur de KPI en v0.8.0. **Décisions** : les cibles des KPI ne sont pas inventées (v0.8.0) ; un indicateur sans son inducteur est listé « non calculable » au lieu d'afficher 0 ; la cascade du constructeur exige Référence, Comparée et Écart et 25 lignes au plus (pas de regroupement « autres » calculé dans l'interface). **Risques** : aucun nouveau. **Recommandation** : lancer la « Version officielle » (Windows, macOS, Linux) sur cette version.
- 04/12/2026 · Phase 5, étape 1 (v0.6.0) · **Fait** : rétro-analyse complète des deux classeurs de référence, documentée dans `crates/consolida-core/src/pedagogy/RULES.md` (35 règles statistiques, 31 règles nominatives, chacune avec sa cellule d'origine et un exemple chiffré). Les deux classeurs ont été réimplémentés indépendamment à partir des seuls onglets de saisie : **0 écart** avec `expected_results.json` et avec les valeurs mises en cache (Santé : 48 valeurs indicateurs × filières et 15 promotions ; Architecture : 36 valeurs du tableau de bord et les 4 colonnes de `COÛT PÉDAGOGIQUE`, scénarios 300 et 350 MAD/h compris). Aucun code du moteur n'est écrit, comme le prévoit le plan. **Reste** : tout le reste de la phase 5, après validation. **Décisions demandées au propriétaire** (RULES.md §4) : (1) corriger les étiquettes de trois tableaux mal lus dans `expected_results.json` (valeurs exactes, colonnes fausses) ; (2) sens de la « Majoration » de la retenue à la source, différent dans le fichier Santé et dans le PRD ; (3) précision des heures : les centièmes d'heure de la règle C5 donnent un écart de 9,80 MAD sur Santé, hors tolérance ; (4) confirmation du traitement des codes d'intervenants différents entre maquette et référentiel (Architecture). **Risques** : aucun tant que ces points sont tranchés avant le moteur. Le critère d'acceptation « vacataires remplacés par des semi-permanents » est libellé à l'envers : le fichier fait passer les semi-permanents en vacataires à 300 MAD/h.
- 04/12/2026 · Phase 5, partie 1/2 (v0.6.0) · **Fait** : dans `consolida-core`, **moteurs statistique et nominatif** réimplémentés à partir des seuls onglets de saisie (RULES.md), avec les décisions du propriétaire (étiquettes corrigées, sens de la majoration, heures en dix-millièmes, codes d'intervenants signalés) ; **lecture des classeurs** (détection de la méthode, onglets de saisie, nombres et dates) ; test `pedagogy_matches_excel_fixtures` au vert (**303 valeurs, 0 écart**, scénarios 300 et 350 MAD/h compris). Service : import (droits « Modifier les données » **et** « Voir les salaires », limites de taille, journal qui garde le nom du fichier et jamais les salaires), suppression, vue d'ensemble recalculée à chaque lecture. Démonstration : deux classeurs générés (Santé et Architecture), sans donnée réelle. Interface : page D08 sur le moteur (méthode statistique : filières, natures, maquettes, promotions ; méthode nominative : décaissé ou valorisé, scénarios, coût par promotion, service des permanents, vacataires, natures ; filtres promotion et semestre ; avertissements par ligne source) ; détail par enseignant masqué pour les rôles sans droit sur les salaires. Tests : 3 tests cœur de service (rôles, limites, journal), 3 tests e2e dont l'**import des deux classeurs de référence par le navigateur**, qui retrouve les chiffres d'Excel ; captures D08 en clair et sombre, PC et mobile. **Reste (v0.6.1)** : éditeurs (descriptifs, taux, référentiel des enseignants, affectations en grille, calendrier, paramètres), contrôle de concordance à l'import contre les valeurs en cache d'Excel, bascule statistique → nominatif, export Excel, passerelle vers le budget complet. **Décision** : la phase 5 est découpée en deux versions, comme la phase 4, pour livrer tôt le moteur validé. **Risques** : les éditeurs en grille sont le plus gros morceau restant ; aucun risque sur les calculs.
- 04/12/2026 · Phase 5, partie 2/2 (v0.6.1) · **Fait** : **contrôle de concordance** à l'import contre les totaux mis en cache par Excel (Santé 92 totaux, Architecture 39, 0 écart), panneau des écarts ; **passerelle vers le budget complet** (moteur cœur au plus grand reste, aucun centime perdu ; réglages modelables : compte de chaque catégorie, calendrier mensuel avec poids S1, S2 et année, frais de scolarité par filière ; base des permanents décaissée ou valorisée choisie à la publication ; mois hors exercice signalés ; publication en lot d'import `PEDAGOGIE-STAT`/`PEDAGOGIE-NOM` qui remplace la précédente de la même cible, annulable, journalisée) ; **export Excel** en valeurs (8 à 9 feuilles, textes neutralisés contre l'injection de formules, enseignants par code, réservé aux rôles qui voient les salaires, journalisé) ; **vue Hypothèses** (paramètres, scénario, effectifs, affectations en grille, enseignants) avec validation par le cœur et journal par partie modifiée sans montants ; **bascule d'une filière au nominatif** (lignes d'affectation générées depuis les descriptifs, sans enseignant). Tests : 13 nouveaux tests cœur, 4 nouveaux tests e2e (passerelle, export relu avec SheetJS, hypothèses et bascule), captures passerelle et hypothèses. · **Décisions du propriétaire (04/12)** : calendrier de la méthode statistique « modelable et paramétrable » ; base des permanents « choix à la publication » ; compte de la retenue à la source « modelable et paramétrable » (aucun compte par défaut) ; chiffre d'affaires de scolarité publié. · **Reste** : éditeur des descriptifs versionnés et comparateur, natures de séance, grille des taux, calendrier nominatif, scénarios côte à côte (EX-PE71 partiel, signalé au propriétaire). · **Questions pour le propriétaire** : (1) planifier les éditeurs restants (v0.6.2, ou après la phase 6) ; (2) bascule : la filière basculée reste aussi dans le budget statistique (rien n'est retiré) ; faut-il l'en retirer ? · **Risques** : une publication faite sur une version ensuite verrouillée ne peut plus être annulée (comportement voulu des versions verrouillées).
- 04/12/2026 · Phase 5, complément (v0.6.2) · **Fait** : **descriptifs versionnés** (lignes modifiables, nouvelle version par copie, renommage, suppression si aucune promotion ne suit le descriptif) et rattachement des promotions ; **comparateur de descriptifs** dans le cœur (`pedagogy/compare.rs`, année par année à effectifs identiques, totaux et écarts sur les années communes, années non décrites signalées) ; **grille des taux** (« Non autorisé », poids par filière) ; **scénarios** : variantes conservées dans le modèle, toutes les lignes du tableau d'Excel importées, édition côte à côte, scénarios comparés côte à côte sur le tableau de bord avec écarts calculés par le cœur ; **natures de séance** et **calendrier nominatif** éditables ; nouveaux contrôles (descriptif existant pour chaque promotion, noms uniques des scénarios et des natures, grades nommés) ; correction du débordement horizontal sur mobile. Tests : 7 nouveaux tests cœur et service, 4 tests Vitest, 3 nouveaux tests e2e, capture `4-budget-pedagogique-descriptifs`. · **Décisions du propriétaire (04/12)** : éditeurs restants faits avant la phase 6 (choix laissé à Claude) ; une filière basculée au nominatif reste aussi dans le budget statistique (option 1). · **Décision technique** : les descriptifs « Nouveau » et « Ancien » des fichiers de référence ne décrivent pas les mêmes années ; le comparateur compare donc année par année et totalise sur les années communes, sans extrapoler (cas d'usage : nouvelle version copiée puis modifiée). · **Reste** : rien pour la phase 5. · **Risques** : aucun nouveau.
- 04/12/2026 · Phase 6, partie 1/3 (v0.7.0) · **Fait** : commande d'export dans le cœur (`export_ops.rs`, `exportStart`) : droit `ShareExport` vérifié (direction et auditeur refusés, refus journalisé), export inscrit au journal d'audit, contexte commun (holding, devise, auteur, date) et codes `U01`, `U02`… qui remplacent les identifiants des personnes quand le masquage est actif (par défaut) ; **export Excel** depuis un menu « Exporter » sur les 10 pages de tableau de bord (synthèse, compte de résultat, cascade, carte de chaleur, tendances, axes, KPI, consolidation, reporting par poste, constructeur de vues) : feuille « Informations » en tête, un onglet par vue, titre, sous-titre et source, montants en valeurs avec formats, volets figés, filtres, aucune formule, neutralisation des injections ; périmètre de données imposé par les rapports du cœur (un contrôleur d'entité n'exporte que son entité ; aucun salaire dans ces exports). Tests : 4 tests cœur et service, 7 tests Vitest, 3 tests e2e, capture `3-compte-de-resultat-export`. · **Décisions** : phase 6 découpée en trois versions (Excel, PowerPoint, PDF) pour livrer plus tôt ; le budget pédagogique garde son export Excel détaillé (réservé aux rôles qui voient les salaires). · **Reste** : PowerPoint (v0.7.1), PDF (v0.7.2). · **Risques** : aucun nouveau.
- 05/12/2026 · Phase 6, partie 2/3 (v0.7.1) · **Fait** : **export PowerPoint** depuis le menu « Exporter » des 10 pages de tableau de bord (pptxgenjs, MIT) : page de garde (holding, logo PNG, auteur ou son code, date, devise), puis une diapositive par vue avec titre-message, sous-titre, unité, source, pied de page (holding, logo, numéro) aux couleurs du holding ; **graphes natifs modifiables** (données embarquées) : cascades de la synthèse et de la cascade des écarts (barres empilées, base invisible, axe tronqué comme à l'écran, baisses entre parenthèses), courbes des tendances, barres des axes transverses ; **tableaux natifs** paginés (14 lignes par diapositive, « (suite) »), en k MAD comme à l'écran ; le compte de résultat garde soldes et postes (le détail par entité et BU reste dans l'Excel). Géométrie de la cascade extraite et partagée avec l'écran. Contournement d'un défaut de pptxgenjs (nom du holding non échappé dans les propriétés du fichier, qui rendait le fichier illisible). Tous les fichiers des 10 pages s'ouvrent dans LibreOffice (vérifié dans la session). Tests : 4 tests Vitest, 1 test e2e (10 pages), capture du menu mise à jour. · **Décision** : les graphes PowerPoint suivent la grammaire de l'écran ; police Calibri (présente avec PowerPoint, équivalent métrique dans LibreOffice) car Inter ne peut pas être embarquée dans un .pptx. · **Reste** : PDF (v0.7.2) ; vérification manuelle dans PowerPoint et Google Slides par le propriétaire. · **Risques** : rendu des graphes à vérifier dans Google Slides (import parfois approximatif des graphes empilés).
