# Consolida — Guide de démarrage (à lire en premier)

Ce pack contient tout ce qu'il faut pour que **Claude Code, dans le cloud**, construise ton application. Tu n'as besoin que de ton **navigateur** : aucun terminal, aucune installation.

## Contenu du pack
| Élément | À quoi il sert |
|---|---|
| `00_LISEZ-MOI_GUIDE_DEMARRAGE.md` | Ce guide |
| `01_PROMPT_PRINCIPAL.md` | Le message à coller dans la **première** session Claude Code |
| `depot/` | **Tout son contenu va dans ton dépôt GitHub** : `CLAUDE.md`, `docs/` (PRD, ARCHITECTURE, DESIGN, PLAN) et `fixtures/` (tes 2 fichiers Excel anonymisés, avec les résultats de référence) |

---

## Étape 1 — Créer ton compte GitHub (5 minutes, une seule fois)
1. Va sur **github.com** → **Sign up**, puis crée ton compte (gratuit).
2. Conseillé : active la double authentification (photo de profil → **Settings** → **Password and authentication**).
3. **N'ajoute aucun moyen de paiement.** Sans carte bancaire, GitHub ne peut rien te facturer. Si le quota gratuit de compilation est épuisé, les compilations s'arrêtent jusqu'au mois suivant, sans aucun frais.

## Étape 2 — Créer le dépôt privé
1. En haut à droite, **+** → **New repository**.
2. Repository name : `consolida` · cocher **Private** · cocher **Add a README file**.
3. **Create repository**.

## Étape 3 — Déposer les fichiers du pack
1. Sur ton PC, dézippe le pack (clic droit → **Extraire tout**).
2. Ouvre le dossier `depot`. Tu y vois `CLAUDE.md`, `docs` et `fixtures`.
3. Sur la page de ton dépôt GitHub : **Add file** → **Upload files**.
4. Sélectionne **les 3 éléments** du dossier `depot` (`CLAUDE.md`, `docs`, `fixtures`), puis **glisse-les** dans la zone de dépôt de GitHub. Les dossiers sont acceptés si tu utilises Chrome ou Edge.
5. En bas, dans « Commit changes », écris `Cahier des charges validé`, puis clique sur **Commit changes**.
6. Vérifie que tu vois bien à la racine du dépôt : `CLAUDE.md`, `docs/`, `fixtures/`, `README.md`.

## Étape 4 — Autoriser GitHub Actions à publier les versions (indispensable)
1. Dans ton dépôt : **Settings** → **Actions** → **General**.
2. Section **Workflow permissions** : choisis **Read and write permissions**, puis **Save**.
   *(Sans ce réglage, les Releases ne pourront pas être créées.)*

## Étape 5 — Connecter Claude Code au dépôt
1. Va sur **claude.ai/code** (connecté avec ton compte Claude).
2. Suis l'accueil : **connecte GitHub**, et installe l'application **Claude GitHub App**. Quand GitHub te le demande, choisis **Only select repositories** → `consolida`.
3. Garde l'environnement proposé par défaut (accès réseau « Trusted »). Il permet à Claude Code de télécharger les bibliothèques gratuites (npm, crates.io…).
4. Sélectionne le dépôt `consolida`.

## Étape 6 — Lancer le projet
1. Ouvre `01_PROMPT_PRINCIPAL.md`, copie **le bloc entier**, colle-le dans Claude Code et envoie.
2. Claude Code va d'abord lire les documents, puis te présenter sa compréhension, les points à clarifier et son plan pour la phase 0. Réponds à ses questions, puis écris **« go »**.

---

## Le cycle de chaque phase (toujours le même)
1. **Claude Code travaille** dans le cloud, puis ouvre une **Pull Request** (PR) et te dit quoi faire.
2. **Tu fusionnes la PR** : onglet **Pull requests** → la PR → **Merge pull request** → **Confirm merge**.
3. **La compilation démarre toute seule** : onglet **Actions**, compte environ 15 à 30 minutes. Une coche verte signifie que c'est réussi.
4. **Tu télécharges la version** : page d'accueil du dépôt → à droite, **Releases** → la dernière version. Tu y trouves :
   - `Consolida_x.y.z_x64-setup.exe` : l'installeur Windows ;
   - `Consolida_x.y.z_portable_win64.zip` : la version **portable** (dézipper, puis lancer, sans installation) ;
   - `Consolida_x.y.z_source.zip` : le **code source complet** de cette version ;
   - les captures d'écran et la **note de version** (ce qui est fait, ce qu'il faut tester).
5. **Tu testes**, puis :
   - si tu as des retours → utilise le **prompt de correction** (`docs/PLAN.md`, en bas) ;
   - si tout est bon → colle le **prompt de lancement** de la phase suivante (`docs/PLAN.md`).
6. Pour reprendre après une pause ou dans une nouvelle session → colle le **prompt de reprise** (`docs/PLAN.md`, en bas).

### Les deux moments où ta validation est obligatoire
- **Phase 0 bis (maquette du design)** : ouvre `prototype.html` (double-clic), regarde les captures, puis écris « Maquette validée » ou demande des ajustements. Rien d'autre n'est construit avant ta validation.
- **Phase 5 (budget pédagogique)** : Claude Code te présentera `RULES.md`, les règles de calcul retrouvées dans tes fichiers Excel. Vérifie-les avant qu'il code le moteur.

### Version officielle pour Windows, Mac et Linux
Quand Claude Code te le dit (en phase 9, ou à tout moment) : onglet **Actions** → workflow **Version officielle** → **Run workflow** → **Run workflow**.

---

## Premier lancement de l'application (normal : elle n'est pas signée)
- **Windows** : si un écran bleu « Windows a protégé votre ordinateur » apparaît → **Informations complémentaires** → **Exécuter quand même**.
- **Mac** : au premier blocage → **Réglages Système** → **Confidentialité et sécurité** → **Ouvrir quand même**.

## Règles d'or
1. **Ne dépose jamais de fichier réel** (budgets réels, noms, salaires) dans le dépôt GitHub. Tes vraies données vont **uniquement** dans l'application, sur ton PC, dans le fichier chiffré `.cbh`.
2. **Imprime et range la clé de récupération** affichée à la création d'un fichier projet. Sans elle, un mot de passe oublié signifie des données perdues.
3. Choisis un **dossier de sauvegarde** sur un disque externe ou une clé USB.
4. Suivi du quota gratuit : photo de profil → **Settings** → **Billing and plans** → **Usage**.

## En cas de problème
Décris simplement le problème à Claude Code, avec une capture d'écran si possible. Il ne doit jamais te demander d'utiliser un terminal ; s'il le fait, rappelle-lui la règle n°1 de `CLAUDE.md`.
