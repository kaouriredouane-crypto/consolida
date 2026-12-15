# Guide utilisateur de Consolida

> Version 2.0.0 · décembre 2026. Les captures montrent les données de démonstration du **Groupe Atlas**,
> un groupe fictif (universités et cliniques). Vos écrans auront la même organisation, avec vos chiffres.

Consolida est une application de bureau, **gratuite et 100 % locale**, pour consolider et suivre les budgets d'un
holding : budget, réalisé et atterrissage, par entité et par business unit (BU), avec un module spécialisé pour
le budget pédagogique de l'enseignement supérieur.

**Vos données ne quittent jamais votre ordinateur.** Tout est enregistré dans un seul fichier projet chiffré
(extension `.cbh`), protégé par votre mot de passe. Rien n'est envoyé sur Internet, sauf si vous créez vous-même
un partage par Internet (chapitre 10).

## Sommaire

1. [Installer Consolida](#1-installer-consolida)
2. [Créer votre projet](#2-créer-votre-projet)
3. [Se connecter, verrouiller, mot de passe perdu](#3-se-connecter-verrouiller-mot-de-passe-perdu)
4. [Se repérer dans l'application](#4-se-repérer-dans-lapplication)
5. [Paramétrer le groupe (référentiels)](#5-paramétrer-le-groupe-référentiels)
6. [Importer vos données](#6-importer-vos-données)
7. [Consolider et analyser](#7-consolider-et-analyser)
8. [Tableaux de bord](#8-tableaux-de-bord)
9. [Budget pédagogique](#9-budget-pédagogique)
10. [Exporter et partager](#10-exporter-et-partager)
11. [Utilisateurs, sauvegardes et journal](#11-utilisateurs-sauvegardes-et-journal)
12. [Questions fréquentes](#12-questions-fréquentes)

---

## 1. Installer Consolida

Chaque version est publiée sur GitHub, dans la page **Releases** du projet. Téléchargez le fichier qui
correspond à votre ordinateur :

| Ordinateur | Fichier | Remarque |
|---|---|---|
| Windows | `Consolida_<version>_x64-setup.exe` | Installeur classique |
| Windows (sans installation) | `Consolida_<version>_portable_win64.zip` | Dézippez, puis lancez `Consolida.exe` ; gardez `cloudflared.exe` dans le même dossier |
| macOS | `Consolida_<version>_macos_universel.dmg` | Version officielle uniquement |
| Linux | `Consolida_<version>_amd64.AppImage` ou `Consolida_<version>_amd64.deb` | Version officielle uniquement |

### Premier lancement sous Windows

Consolida est gratuit et n'est donc pas « signé » par un éditeur payant. Au premier lancement, Windows peut
afficher **« Windows a protégé votre ordinateur »** :

1. cliquez sur **Informations complémentaires** ;
2. cliquez sur **Exécuter quand même**.

Ce message n'apparaît qu'une fois. Une mise à jour s'installe par-dessus la version précédente : vos projets
sont conservés.

### Premier lancement sous macOS

1. Ouvrez le fichier `.dmg`, puis faites glisser **Consolida** dans le dossier **Applications**.
2. Ouvrez l'application une première fois : macOS refuse de la lancer.
3. Ouvrez **Réglages Système → Confidentialité et sécurité**.
4. En bas de la page, cliquez sur **Ouvrir quand même**, puis confirmez.

### Premier lancement sous Linux

- **Fichier `.deb`** (Ubuntu, Debian et dérivés) : double-cliquez dessus pour l'installer avec la logithèque, puis
  lancez Consolida depuis le menu des applications.
- **Fichier `.AppImage`** (toutes distributions) : clic droit → **Propriétés** → **Permissions**, cochez
  **Autoriser l'exécution du fichier comme un programme**, puis double-cliquez dessus.

### Essayer sans rien installer

Le fichier `prototype.html` de chaque Release s'ouvre d'un double-clic dans votre navigateur. Il contient les
données de démonstration ; ce que vous y saisissez disparaît à la fermeture de l'onglet.

---

## 2. Créer votre projet

Au lancement, l'écran d'accueil propose trois choix : **Créer un projet**, **Ouvrir un projet** (un fichier
`.cbh` existant) ou **Ouvrir les données de démonstration**, idéal pour découvrir l'application sans risque.

![Écran d'accueil](guide/01-accueil.jpg)

### Étape 1 : le projet

Cliquez sur **Créer un projet**, puis renseignez :

- l'**emplacement du fichier** (bouton « Choisir l'emplacement… ») ;
- le **nom du holding** ;
- le **mode** : **Budget complet** (consolidation multi-entités et multi-BU) ou **Budget pédagogique**
  (enseignement supérieur : heures, groupes, vacations) ;
- la **devise de consolidation** (MAD par défaut) et la **langue**.

![Création d'un projet](guide/02-nouveau-projet.jpg)

### Étape 2 : l'administrateur

Choisissez votre **identifiant**, votre **nom affiché** et un **mot de passe** solide (un indicateur de force
vous guide). Ce compte est l'**Administrateur groupe** : il a tous les droits.

### Étape 3 : la clé de récupération (très important)

Consolida affiche une **clé de récupération** de 13 groupes de 4 caractères. Elle permet de rouvrir le projet si
le mot de passe est perdu. **Elle n'est affichée qu'une seule fois.**

- Cliquez sur **Imprimer** et rangez la feuille en lieu sûr, hors de l'ordinateur (coffre, classeur fermé).
- Cochez **« J'ai conservé ma clé de récupération en lieu sûr »**, puis **Terminer**.

![Clé de récupération](guide/03-cle-de-recuperation.jpg)

> **Sans le mot de passe ni la clé de récupération, personne ne peut ouvrir le projet, pas même l'équipe de
> Consolida.** C'est ce qui garantit la confidentialité de vos chiffres.

### L'assistant de premier paramétrage

Un assistant en cinq étapes vous aide à démarrer : **Holding**, **Entités**, **Business units**,
**Plan de postes** et **Utilisateurs**. Chaque étape peut être passée, et tout reste modifiable ensuite dans
les **Référentiels** (chapitre 5).

![Assistant de premier paramétrage](guide/04-assistant.jpg)

- **Entités** : les sociétés du groupe (universités, cliniques, holding…).
- **Business units** : les BU de chaque entité, **productives** (avec des produits) ou **support** (siège,
  services centraux).
- **Plan de postes** : commun à tout le groupe. Les modèles correspondant aux secteurs de vos entités sont
  pré-cochés (CGNC marocain, enseignement supérieur, clinique, rubriques internationales). Le modèle **« CGNC
  complet »** (toujours proposé) contient tous les comptes de produits et de charges du CGNC jusqu'à 4 chiffres :
  cochez-le pour importer des balances au plan comptable marocain. Un projet existant peut l'ajouter dans
  **Paramétrage › Référentiels › Plan de postes › Importer des modèles**.

### Un projet encore vide

Tant qu'aucun montant n'est importé, chaque écran affiche une illustration, une phrase qui dit ce qui manque et
**un bouton qui vous mène à la bonne étape** : **Créer une version** (Référentiels › Versions), **Importer des
données** (Import des données) ou **Ajouter une entité** (Structure du groupe). Suivez ces boutons dans l'ordre :
entités, versions, puis import.

![Écran vide d'un projet neuf, avec son bouton « Créer une version »](guide/28-ecran-vide.jpg)

---

## 3. Se connecter, verrouiller, mot de passe perdu

À chaque ouverture du projet, saisissez votre identifiant et votre mot de passe.

![Écran de connexion](guide/05-connexion.jpg)

- **Verrouillage automatique** : après 10 minutes sans activité, le projet se verrouille ; ressaisissez votre
  mot de passe pour reprendre là où vous en étiez. Le cadenas en haut à droite verrouille immédiatement.
- **Erreurs de mot de passe** : après plusieurs essais faux, Consolida impose un délai croissant avant
  l'essai suivant.
- **Mot de passe temporaire** : un utilisateur créé par l'administrateur choisit son propre mot de passe à
  sa première connexion.

### Mot de passe ou identifiant perdu

Sur l'écran de connexion, cliquez sur **« Mot de passe ou identifiant perdu ? Utiliser la clé de
récupération »** :

1. saisissez la clé de récupération imprimée (tirets et majuscules facultatifs), puis cliquez sur **Afficher les
   administrateurs** ;
2. la liste des administrateurs du projet s'affiche, avec leur **identifiant** et leur nom : notez votre
   identifiant et sélectionnez votre compte ;
3. choisissez un nouveau mot de passe, puis cliquez sur **Réinitialiser et se connecter**.

Une clé erronée n'affiche rien et impose le même délai qu'un mauvais mot de passe. Chaque consultation de la liste
est inscrite au journal d'audit.

Si un autre utilisateur a perdu son mot de passe, l'administrateur le réinitialise dans
**Administration › Utilisateurs** (chapitre 11).

---

## 4. Se repérer dans l'application

- **Le menu de gauche** regroupe les pages : **Pilotage** (tableaux de bord), **Données** (import, versions,
  contrôles), **Métiers** (budget pédagogique, partage), **Paramétrage** et **Administration**. Le bouton
  « Replier le menu », en bas, le réduit à des icônes.
- **La barre de filtres**, en haut, s'applique à toutes les pages de pilotage : **période** (mois, cumul,
  exercice ou période libre), **versions comparées** (par exemple Réalisé 2027 contre Budget 2027) et
  **périmètre** (tout le holding, un regroupement, une entité ou une BU). Vos choix vous suivent d'une page
  à l'autre.
- **Deux exercices différents** (par exemple Réalisé 2025-2026 contre Budget 2026-2027) : par défaut, chaque
  version est lue **sur son propre exercice**, mois par mois (le 1er mois de l'une face au 1er mois de
  l'autre, puis les cumuls). Le choix **« Mois de la référence »**, dans « Tous les filtres », propose aussi
  **« Mêmes mois »** (les deux versions sur les mêmes mois du calendrier) ; il indique les mois lus pour la
  référence, que rappelle aussi le bandeau des versions. La colonne N-1, elle, est toujours lue douze mois
  plus tôt.
- **Agrégation / Consolidation** : l'agrégation additionne les entités ; la consolidation retire en plus les
  opérations entre sociétés du groupe.
- **Unité** : MAD, k MAD ou M MAD.
- **Recherche (Ctrl K)** : tapez le nom d'une page, d'une entité, d'un poste ou d'une vue pour y aller
  directement.
- **Thème et langue** : clair, sombre ou selon le système ; français ou anglais.
- **Style** (menu de l'utilisateur, en haut à droite) : trois présentations au choix, chacune en clair et en
  sombre. **Éditorial de cabinet** (par défaut : papier chaud, encre, titres à empattements),
  **Instrument de précision** (chiffres à chasse fixe, repères surlignés) et **Grille suisse** (sobre et très
  aérée). Les chiffres sont identiques ; seule l'apparence change. Votre choix est mémorisé sur l'ordinateur.

Sur téléphone ou petite fenêtre, le menu devient une barre en bas de l'écran (Synthèse, Résultat, Écarts,
KPI, Plus).

---

## 5. Paramétrer le groupe (référentiels)

Le menu **Paramétrage › Référentiels** rassemble tout ce qui décrit votre groupe. Chaque modification est
enregistrée et **journalisée** (qui, quand, quoi).

![Référentiels : plan de postes](guide/23-referentiels.jpg)

| Section | À quoi elle sert |
|---|---|
| **Holding** | Nom, devise, logo et couleur du groupe |
| **Versions** | Budget initial, réalisé, atterrissages, reprévisions : une version par jeu de chiffres |
| **Plan de postes** | Les postes du groupe (produits et charges), leur hiérarchie et leur référence CGNC |
| **Correspondances** | Comment les codes et libellés de vos fichiers sont rattachés aux postes du groupe |
| **Taux** | Taux de change moyen, de clôture ou budget, par mois |
| **Inducteurs** | Données d'activité (étudiants, lits, heures…) utilisées pour les KPI et les répartitions |
| **Seuils** | À partir de quel écart (en % et/ou en montant) un poste doit être commenté |
| **Répartitions** | Comment les charges des BU support sont réparties sur les BU productives |
| **Intragroupe** | Les flux entre sociétés du groupe à éliminer en consolidation |
| **Axes** | Axes d'analyse transverses (pôle, campus, programme…) |
| **KPI** | Bibliothèque d'indicateurs, KPI personnalisés et cibles |
| **Partage** | Autoriser ou non le partage par Internet (administrateur groupe) |

La page **Structure** (menu Paramétrage) décrit les entités : exercice, pourcentage de détention, dates
d'entrée et de sortie du périmètre, BU.

---

## 6. Importer vos données

**Données › Import** lit vos fichiers **Excel (.xlsx, .xlsm, .xls), OpenDocument (.ods) ou CSV**, quelle que soit
leur mise en forme. Le fichier est lu sur votre ordinateur ; **les formules ne sont jamais recalculées et les
macros sont ignorées**.

Choisissez d'abord **ce que vous voulez importer** : **Montants** (budget, réalisé, atterrissage),
**Inducteurs** (effectifs, heures, lits…), **Taux de change**, **Entités**, **Business units** ou
**Immobilisations** (registre des biens), **Investissements** (projets du budget), **Grand livre clients**
(factures et règlements) ou **Balance âgée clients**. Les taux, entités, BU, immobilisations, investissements et
comptes clients se lisent en une seule étape,
avec un aperçu. Les montants et les inducteurs suivent un assistant en 9 étapes :

| Étape | Ce que vous faites |
|---|---|
| 1. Fichier | Déposez le fichier ou cliquez pour le choisir (100 Mo au plus) |
| 2. Onglet et zone | Vérifiez l'onglet, la ligne d'en-tête et les lignes de données (détectées automatiquement) |
| 3. Orientation | Mois en colonnes, mois en lignes, ou colonne de période : reconnu automatiquement |
| 4. Colonnes | Vérifiez le rôle de chaque colonne (code poste, libellé, montant, entité, BU…) |
| 5. Contexte | Choisissez la version, l'entité et la BU si le fichier ne les indique pas |
| 6. Correspondance des postes | Rattachez les lignes inconnues à un poste du groupe ; la règle est retenue pour la prochaine fois |
| 7. Contrôles | Lisez les anomalies (montant illisible, période hors exercice, doublon…) |
| 8. Aperçu | Vérifiez les totaux avant d'écrire quoi que ce soit |
| 9. Validation | Ajoutez les montants, ou **remplacez** un import précédent |

![Import : onglet et zone de données](guide/07-import-zone.jpg)

![Import : correspondance des postes](guide/08-import-correspondance.jpg)

![Import : aperçu avant validation](guide/09-import-apercu.jpg)

Bon à savoir :

- **Les trimestres et semestres** (T1, S1) et les montants annuels sont répartis automatiquement sur les mois.
- **Une balance comptable** (colonnes « Débit » et « Crédit ») s'importe telle quelle : à l'étape 4, les colonnes
  sont reconnues comme **Débit** et **Crédit**, sur l'année entière. Le montant retenu vaut **débit − crédit pour un
  poste de charge** et **crédit − débit pour un poste de produit** (selon la nature du poste du groupe). Les
  **comptes de bilan (classes 1 à 5)** sont conservés pour la balance consolidée, au solde débit − crédit, au
  dernier mois de la balance ; ils forment un lot « Bilan » lié au lot du résultat (annuler l'un annule l'autre).
  Une balance annuelle est répartie à parts égales sur les 12 mois ; pour un profil mensuel réel, importez des
  balances mensuelles. Pour les créances et dettes intragroupe, ajoutez une colonne **Entité partenaire**.
- **Reconnaissance des comptes (CGNC)** : un compte de la balance est relié automatiquement au poste du groupe dont
  le numéro le commence (61311000 → 61311), sinon au seul poste du groupe qui porte sa référence CGNC (61330000 →
  le poste de référence 6133). Si plusieurs postes partagent la même référence, l'étape 6 vous laisse choisir :
  les postes proposés sont classés par numéro CGNC commun et restent dans la classe du compte (6 ou 7). Si le
  compte CGNC à 4 chiffres manque au plan du groupe (par exemple 6126 pour 6126300000), le bouton **« Créer 6126
  dans le plan du groupe et relier »** l'ajoute sous son compte parent et relie la ligne en un clic. Les
  lignes sans numéro de compte (« RESULTAT », sous-totaux) sont écartées et comptées à l'étape 7.
- **Pas encore de BU ?** À l'étape 5, choisissez **« Non réparti (pas encore de BU) »** (proposé d'office pour une
  balance) : les montants vont dans la BU « Non réparti » de l'entité (code `<entité>-NR`), créée automatiquement.
  Vous les répartirez plus tard par sous-compte, par pourcentage ou par clé de répartition ; la part non répartie
  reste visible.
- **L'exercice** d'une entité (par exemple de juillet à juin) se règle dans **Paramétrage › Structure**, champ
  « Début d'exercice ». Le champ « Exercice » d'une version est l'**année de clôture** : juillet 2025 – juin 2026
  s'écrit 2026.
- **Un même fichier importé deux fois** est signalé dès l'étape 1 : choisissez « Remplacer » à la dernière étape
  pour ne pas compter les montants deux fois.
- **Les profils** (onglet « Profils ») mémorisent les réglages d'un fichier récurrent : le mois suivant,
  l'import se fait en quelques clics.
- **L'historique** liste chaque lot importé (fichier, date, auteur) et permet d'en annuler un.
- Chaque montant affiché dans Consolida reste **traçable jusqu'à son fichier et son numéro de ligne**.

---

## 7. Consolider et analyser

### Consolidation

**Pilotage › Consolidation** calcule le résultat du périmètre choisi : éliminations intragroupe, conversion
des devises et répartitions des charges de structure, toutes tracées.

![Consolidation](guide/13-consolidation.jpg)

- L'onglet **Réciprocité intragroupe** compare ce que le vendeur a déclaré et ce que l'acheteur a déclaré ;
  l'écart n'est jamais absorbé en silence : il apparaît sur une ligne dédiée.
- L'onglet **Répartitions** montre comment chaque charge des BU support a été répartie.
- La **couverture des marges** indique sur quelles BU la marge est calculable (produits **et** charges).
- Les **points d'attention** signalent un taux de change manquant, une clé de répartition vide ou des lignes
  « à classer ».

### Balance consolidée

**Pilotage › Balance consolidée** présente la balance du groupe, du bilan (classes 1 à 5) au compte de résultat
(classes 6 et 7) : **une colonne par entité**, puis l'**agrégé**, les **éliminations** et le **consolidé**.

![Balance consolidée](guide/12-balance-consolidee.jpg)

1. Choisissez la **version** (un réalisé porte le bilan), le **mois d'arrêté** et le **niveau de détail** : classe,
   rubrique (2 chiffres), poste (3 chiffres) ou compte (4 chiffres).
2. Les soldes débiteurs sont positifs, les soldes créditeurs entre parenthèses. Une balance équilibrée donne un
   total nul : la puce **Balance équilibrée** le confirme.
3. **Éliminations intragroupe** : pour chaque paire d'entités, la part réciproque des créances et dettes (et des
   flux du résultat) est éliminée. Ce qui ne se correspond pas est isolé sur la ligne **Écart de réciprocité**,
   jamais absorbé ; le tableau **Réciprocité intragroupe** montre chaque paire, ce qui a été éliminé et l'écart à
   justifier.
4. **Cliquez sur un montant** pour voir ses lignes sources (lot, ligne du fichier, montant d'origine).

Bon à savoir :

- Les créances et dettes intragroupe sont repérées par la colonne **Entité partenaire** de la balance importée ;
  les flux du résultat aussi par les règles de *Paramètres › Flux intragroupe*.
- Chaque entité prend son dernier bilan à la date d'arrêté ; le résultat est cumulé jusqu'à ce mois.
- Une entité dans une autre devise est convertie au **taux de clôture** pour le bilan et au taux de la version
  pour le résultat ; la différence apparaît sur la ligne **Écart de conversion**.
- Un budget n'a pas de bilan : seul le résultat est présenté, et la page le signale.

### États CGNC consolidés

**Pilotage › États CGNC** présente le **bilan** et le **compte de produits et charges (CPC)** du groupe au modèle
normal du CGNC, après éliminations intragroupe, avec la colonne **N-1**.

![États CGNC consolidés](guide/13-etats-cgnc.jpg)

1. Choisissez la **version**, le **mois d'arrêté** et la version de comparaison (**Comparer à**). Par défaut, le
   réalisé le plus récent est comparé au réalisé de l'exercice précédent ; « Aucune comparaison » vide la colonne
   N-1.
2. Le bouton **Bilan / CPC** passe d'un état à l'autre.
   - **Actif** : colonnes Brut, Amortissements et provisions (comptes 28, 29, 39, 59), Net N, Net N-1.
   - **Passif** : capitaux propres, dont le **résultat net de l'exercice** (compte 119 et résultat de la période),
     financement permanent, passif circulant, trésorerie.
   - **CPC** : de I (produits d'exploitation) à XIII (résultat net).
3. **Comparatif** : le bilan N-1 est celui de la **fin de l'exercice précédent** ; le CPC N-1 est le cumul à la
   **même date un an plus tôt**. En fin d'exercice, cela donne les états annuels habituels.
4. La puce **Total actif = total passif** confirme l'équilibre du bilan.
5. **Cliquez sur un montant** pour voir ses lignes sources, avant éliminations.

Bon à savoir :

- Chaque compte va dans la rubrique de son préfixe CGNC le plus long. Un compte qui n'en a aucune apparaît sur une
  ligne « Comptes non classés » et la page le signale : il n'est jamais perdu.
- Les écarts de réciprocité restent sur des lignes dédiées : au bilan, en actif ou en passif circulant selon leur
  sens ; au CPC, juste avant le résultat avant impôts. L'écart de conversion de consolidation figure dans les
  capitaux propres.
- Les lignes dédiées n'apparaissent que lorsqu'elles portent un montant.
- Un contrôleur d'entité ne voit que son entité.

### Consolidation statutaire (CGNC)

**Pilotage › Consolidation statutaire** établit le bilan et le CPC consolidés **au sens statutaire** : chaque
filiale est intégrée selon la méthode qui découle du **registre des participations**, les titres sont éliminés
contre les capitaux propres, et Consolida calcule l'**écart d'acquisition**, les **réserves consolidées** et les
**intérêts minoritaires**. La page est réservée aux rôles groupe (Administrateur groupe, Contrôleur groupe,
Auditeur).

![Consolidation statutaire](guide/13-consolidation-statutaire.jpg)

1. Choisissez la **version**, le **mois d'arrêté** et la comparaison N-1, comme pour les États CGNC.
2. Le bandeau donne le total du bilan consolidé, le **résultat part du groupe**, les **intérêts minoritaires** et
   les **écarts d'acquisition nets**.
3. Onglet **Périmètre** : pour chaque entité, sa méthode, son **% d'intérêt** (produit des détentions directes et
   indirectes), son **% de contrôle** et la part intégrée. En dessous, le **rapprochement des titres** compare le
   coût des titres du registre aux comptes 251 de chaque société détentrice.
4. Onglets **Bilan** et **CPC** : les états consolidés, avec les lignes Écarts d'acquisition, Titres mis en
   équivalence, Réserves consolidées, Intérêts minoritaires, puis au CPC Résultat des sociétés intégrées, Quote-part
   des sociétés mises en équivalence, Dotation aux amortissements des écarts d'acquisition, Résultat consolidé,
   part des minoritaires et part du groupe.
5. Onglet **Écritures** : le journal de consolidation, filiale par filiale (élimination des titres, part des
   minoritaires dans le résultat, amortissement de l'écart, mise en équivalence, dividendes intragroupe, résultat
   antérieur à l'acquisition, part des minoritaires dans l'écart de conversion).
6. Onglet **Registre** : un lien par ligne (société détentrice, filiale, % d'intérêt, % de contrôle, contrôle
   conjoint, date d'acquisition, coût des titres, capitaux propres de la filiale à l'acquisition, durée
   d'amortissement de l'écart). **Ajouter un lien**, le modifier ou le supprimer est journalisé. Le registre
   s'importe aussi depuis Excel : Données › Import › **Registre des participations** (un modèle est proposé).

Méthode retenue :

- **Intégration globale** au-delà de 50 % de contrôle ; **intégration proportionnelle** en cas de contrôle
  conjoint ; **mise en équivalence** de 20 % à 50 % ; en dessous de 20 %, l'entité est **hors périmètre**.
- Une entité qui n'apparaît pas dans un registre non vide (ni détenue, ni détentrice) est hors périmètre. Si le
  registre est vide, toutes les entités sont additionnées et la page le signale.
- Un lien acquis après la date d'arrêté n'est pas encore pris en compte. Pour une filiale acquise **pendant
  l'exercice**, seul le résultat gagné **depuis le mois de l'acquisition** est consolidé ; le résultat des mois
  précédents rejoint les capitaux propres acquis (réserves et minoritaires). La page le signale.
- Les minoritaires portent leur part de l'**écart de conversion** d'une filiale tenue dans une autre devise.
- Le bouton **Exporter** produit le périmètre, le bilan, le CPC, le journal et le registre (Excel, PowerPoint,
  PDF).

### Retraitements IFRS

**Pilotage › Retraitements IFRS** propose, à partir des comptes CGNC, les retraitements nécessaires pour passer
aux normes IFRS. Chaque proposition **cite sa norme et ses paragraphes**, montre ses écritures (débit / crédit)
et les chiffres qui la justifient. **Rien n'est retenu sans validation** : seuls l'Administrateur groupe et le
Contrôleur groupe valident ou rejettent ; un contrôleur d'entité voit les propositions de son entité.

![Retraitements IFRS](guide/13-retraitements-ifrs.jpg)

1. Choisissez la **version** et le **mois d'arrêté**. Les soldes d'ouverture viennent automatiquement de la
   version de l'exercice précédent.
2. Le bandeau compte les propositions **en attente**, **validées** et **rejetées**, et donne l'effet validé sur
   les capitaux propres d'ouverture et sur le résultat.
3. Onglet **Propositions** (filtrable par norme) :
   - **IFRS 16 — Contrats de location** (§22, §26, §31, §36) : droit d'utilisation et dette locative à la place
     des loyers, calculés contrat par contrat depuis le **registre des contrats**. Pour une entité sans contrat,
     la proposition est **estimée** à partir du compte 6131 (durée et taux modifiables dans Hypothèses) et
     signalée comme telle.
   - **IAS 19 — Indemnités de fin de carrière** (§57, §67, §83, §120) : engagement calculé selon la méthode des
     unités de crédit projetées, sur l'**effectif** saisi, avec le **barème** de l'entité.
   - **IAS 38 — Non-valeurs** (§69, §71) : les frais préliminaires et charges à répartir (211, 212) sont passés
     en charges.
   - **IAS 36 — Dépréciation de l'écart d'acquisition** (§30, §33, §90, §104, §C4, §124) : proposée quand la
     valeur d'utilité d'une filiale est inférieure à sa valeur comptable (voir l'onglet Dépréciation).
   - **IAS 12 — Impôts différés** (§15, §24, §47, §61A) : impôt différé sur les seuls retraitements ci-dessus.
   - **Valider** ou **Rejeter** (motif obligatoire) ; **Rouvrir** annule la décision. Chaque décision est
     journalisée. Si le registre, les hypothèses ou les comptes changent ensuite, un message l'indique et la
     proposition repasse en attente.
4. Onglet **Contrats de location** : ajoutez, modifiez ou supprimez un contrat (entité, code, début, durée en
   mois, loyer, périodicité, terme à échoir ou échu, taux d'actualisation). Import : Données › Import ›
   **Contrats de location** (modèle fourni).
5. Onglet **Personnel** : matricule (code, jamais le nom), date de naissance, date d'entrée, salaire mensuel.
   Les dates et salaires ne sont visibles que de l'Administrateur groupe et du Contrôleur groupe ; les autres
   rôles voient seulement les effectifs. Import : Données › Import › **Recensement du personnel**.
6. Onglet **Dépréciation** (IAS 36) : une carte par filiale intégrée qui a un écart d'acquisition. Elle montre
   l'actif net à 100 %, l'écart d'acquisition majoré à 100 %, la **valeur comptable**, les flux actualisés, la
   valeur terminale, la **valeur d'utilité** et la marge. Saisissez les **5 flux annuels** du plan d'affaires, le
   **taux d'actualisation** et la **croissance à l'infini** (inférieure au taux), puis **Enregistrer le plan**.
   Sans saisie, les flux sont préremplis à partir du résultat de l'exercice annualisé (10 % et 2 %), ce qu'un
   avertissement rappelle. Si la valeur d'utilité est inférieure à la valeur comptable, une proposition IAS 36
   déprécie la part du groupe de l'écart d'acquisition ; une perte plus grande que l'écart d'acquisition est
   signalée, sans être affectée aux autres actifs. **Revenir au prérempli** efface le plan saisi.
   Une dépréciation **validée n'est jamais reprise** (IAS 36 §124) : aux arrêtés suivants d'une version
   « Réalisé », elle est reportée automatiquement, même si le plan devient favorable (ligne « Dépréciation déjà
   validée, reportée »). Seule une perte plus forte la remplace. La part validée sur un exercice précédent passe
   en report à nouveau, et non en charge de l'exercice.

   ![Tests de dépréciation IAS 36](guide/13-retraitements-ifrs-depreciation.jpg)

7. Onglet **Hypothèses** : taux d'impôt du groupe (20 % par défaut) et taux propres à une entité ; durée et taux
   des baux estimés ; taux d'actualisation, croissance des salaires, rotation, âge de départ (60 ans), heures par
   mois de salaire et **barème de l'indemnité**, prérempli avec l'article 53 du Code du travail (96 h, 144 h,
   192 h, puis 240 h par année d'ancienneté). Le groupe fixe les valeurs par défaut ; une entité peut avoir les
   siennes.

Le bouton **Exporter** produit les propositions, les écritures, les contrats, les tests de dépréciation et les
effectifs (sans salaire ni date de naissance).

### États IFRS

**Pilotage › États IFRS** présente les comptes consolidés selon les normes IFRS : **état de la situation
financière** (bilan), **compte de résultat par nature** et **état du résultat global**, N et N-1, selon IAS 1,
ainsi que le **tableau de variation des capitaux propres** et le **tableau des flux de trésorerie** (IAS 7).
Un tableau de **passage des capitaux propres CGNC aux IFRS** explique l'écart, norme par norme. Page réservée à
l'Administrateur groupe et au Contrôleur groupe.

![États IFRS](guide/13-etats-ifrs.jpg)

1. Choisissez la **version**, le **mois d'arrêté** et la version à **comparer** (N-1).
2. **Retraitements retenus** :
   - **Validés** (par défaut) : seuls les retraitements validés dans « Retraitements IFRS » entrent dans les états.
     Un avertissement compte les propositions encore en attente.
   - **Simulation** : toutes les propositions en attente sont ajoutées, pour voir l'effet complet. Le bandeau et les
     exports portent la mention « simulation » : ces états ne sont pas définitifs.
3. Le bandeau donne les **capitaux propres** et le **résultat net IFRS** (avec leur montant CGNC en dessous), les
   **autres éléments du résultat global** (écarts actuariels IAS 19 et écarts de conversion IAS 21) et le nombre de retraitements intégrés.
4. Onglet **Situation financière** : actifs non courants et courants, capitaux propres (part du groupe et intérêts
   minoritaires), passifs non courants et courants. Les dettes locatives (IFRS 16) sont séparées entre la part
   remboursable à **moins d'un an** (passif courant) et le reste (IAS 1 §69). Les droits d'utilisation et dettes
   locatives, la
   provision pour avantages du personnel (IAS 19) et les impôts différés (IAS 12) y ont leur propre ligne.
5. Onglet **Résultat global** : compte de résultat par nature jusqu'au résultat net (part du groupe et
   minoritaires), puis les autres éléments du résultat global (écarts actuariels non recyclables, **écarts de
   conversion** recyclables, part du groupe et minoritaires) et le résultat global total.
6. Onglet **Passage CGNC → IFRS** : une ligne par norme (IFRS 16, IAS 19, IAS 38, IAS 12, IFRS 3), avec ses
   paragraphes, son effet sur l'ouverture, le résultat, le résultat global, les capitaux propres et la part des
   minoritaires. En IFRS, l'**écart d'acquisition n'est plus amorti** (IFRS 3 §B63, test de dépréciation IAS 36) :
   l'amortissement CGNC est repris depuis l'ouverture de l'exercice comparatif.
7. Onglet **Capitaux propres** : tableau de variation de l'ouverture (clôture de la version comparée) à la
   clôture, en six colonnes : capital et primes, réserves et résultat, écarts de conversion, part du groupe,
   minoritaires, total. Les lignes : résultat net, autres éléments du résultat global, résultat global, écarts de
   conversion, variation du capital, puis **dividendes et autres mouvements**.
   - Sans saisie, les dividendes sont **déduits** de la variation des réserves, sur une seule ligne « Dividendes et
     autres mouvements ».
   - Pour les isoler, saisissez sous le tableau le **dividende voté par entité** (société mère et filiales
     intégrées). Le dividende de la mère sort du groupe ; celui d'une filiale ne sort que pour la **part des
     minoritaires** affichée. Le reste de la variation va en « Autres mouvements », jamais absorbé en silence.
     La saisie est réservée au contrôle groupe ; l'auditeur la consulte.
8. Onglet **Flux de trésorerie** : tableau des flux par la **méthode indirecte**, à partir du résultat net :
   - **activité** : résultat net, dotations aux amortissements, quote-part des mises en équivalence, résultat de
     cession, charges d'intérêts, puis variation des stocks, des créances, des dettes fournisseurs et des autres
     postes d'exploitation ;
   - **investissement** : acquisitions et cessions d'immobilisations, variation des actifs financiers ;
   - **financement** : capital, dividendes, emprunts, remboursement des dettes locatives (IFRS 16), **intérêts
     versés** (classés en financement) ;
   - puis l'incidence des devises, la variation de la trésorerie nette, la trésorerie d'ouverture et de clôture.
   Le tableau se rapproche au centime de la variation de trésorerie du bilan ; une ligne « Écart non expliqué »
   apparaîtrait sinon. Les nouveaux contrats de location n'ont pas d'effet de trésorerie.
   Ces deux états demandent un bilan d'ouverture : choisissez une version dans **Comparer à**.
   La **colonne N-1** du tableau des flux et le **tableau de variation N-1** (IAS 1 §38) apparaissent dès que la
   clôture de l'exercice qui précède N-1 est importée dans un réalisé ; sinon, un message l'indique.
9. **Exporter** produit un classeur Excel (situation financière, résultat global, capitaux propres, flux,
   passage), un PowerPoint ou un PDF.

![Variation des capitaux propres IFRS](guide/13-etats-ifrs-capitaux-propres.jpg)

![Tableau des flux de trésorerie IFRS](guide/13-etats-ifrs-flux.jpg)

Les minoritaires supportent leur quote-part de chaque retraitement au **pourcentage d'intérêt** (IFRS 10 §B94).

### Tableau de bord consolidé

**Pilotage › Tableau de bord consolidé** réunit, sur une page, les indicateurs clés du groupe après éliminations
intragroupe, comparés à N-1. Il se règle comme les états CGNC (version, mois d'arrêté, **Comparer à**).

![Tableau de bord consolidé](guide/13-tableau-de-bord-consolide.jpg)

1. **Indicateurs clés**, avec la valeur N, la variation et la valeur N-1. Une flèche verte signale une évolution
   favorable, une rouge une évolution défavorable.
   - **Activité et résultat** : chiffre d'affaires, valeur ajoutée, EBE, résultat net, capacité d'autofinancement.
   - **Structure financière** :
     - fonds de roulement = financement permanent − actif immobilisé net ;
     - besoin en fonds de roulement = actif circulant − passif circulant, hors trésorerie ;
     - trésorerie nette = trésorerie actif − trésorerie passif ;
     - autonomie financière = capitaux propres ÷ total du bilan ;
     - endettement financier = dettes de financement ÷ capitaux propres ;
     - liquidité générale = (actif circulant + trésorerie actif) ÷ (passif circulant + trésorerie passif).
   - **Rentabilité** : rentabilité des capitaux propres (résultat net ÷ capitaux propres), taux d'EBE et taux de
     marge nette (rapportés au chiffre d'affaires).
2. **Du chiffre d'affaires au résultat net** : la cascade des soldes intermédiaires de gestion.
3. **Structure du bilan** : actif et passif par grandes masses, N et N-1.
4. **Contribution des entités** : chiffre d'affaires, valeur ajoutée, EBE et résultat net de chaque entité, après
   éliminations. Chaque élimination est imputée à l'entité dont le compte est éliminé. La somme des contributions
   égale donc le total du groupe.
5. **État des soldes de gestion** :
   - le **tableau de formation des résultats (TFR)**, de la marge brute (I) au résultat net (X). Cliquez sur un
     montant d'une ligne du CPC pour voir ses lignes sources ;
   - la **capacité d'autofinancement (CAF)**, par la méthode additive du CGNC.

Bon à savoir :

- Le bilan N-1 est celui de la fin de l'exercice précédent ; le CPC N-1 est le cumul à la même date un an plus
  tôt, comme pour les états CGNC.
- La rentabilité des capitaux propres n'est pas annualisée. En cours d'exercice, elle porte sur le résultat cumulé
  depuis le début de l'exercice.
- Pour la CAF, seules les dotations et reprises sur immobilisations et provisions durables sont prises en compte
  (pas celles sur l'actif circulant et la trésorerie). Les reprises sur subventions d'investissement (757) sont
  déduites. Les dividendes ne figurent pas dans une balance : l'autofinancement après distribution n'est pas
  présenté.
- Un ratio dont le dénominateur est nul s'affiche « n.d. ».

### Trésorerie

**Pilotage › Trésorerie** calcule les délais de paiement, la rotation des stocks et la trésorerie à partir des
balances déjà importées (aucun import supplémentaire). Choisissez la version et le mois d'arrêté.

![Trésorerie](guide/13-tresorerie.jpg)

1. **Indicateurs à la clôture**, avec leur variation par rapport au mois précédent (flèche verte si favorable) :
   - **délai clients (DSO)** = créances clients (3421, 3423, 3424, 3425) ÷ chiffre d'affaires TTC × jours ;
   - **délai fournisseurs (DPO)** = dettes fournisseurs (4411, 4413, 4415, 4417) ÷ achats et charges externes TTC
     (611, 612, 613/614) × jours ;
   - **rotation des stocks (DIO)** = stocks nets ÷ achats consommés (611 + 612) × jours ;
   - **cycle de conversion** = DSO + DIO − DPO ;
   - **BFR en jours de chiffre d'affaires** = besoin en fonds de roulement ÷ chiffre d'affaires hors taxes × jours ;
   - **trésorerie nette** = trésorerie actif − trésorerie passif.
2. **Évolution des délais** et **évolution de la trésorerie nette**, fin de chaque mois de l'exercice.
3. **Indicateurs par entité**, sur la balance propre de chaque entité (avant éliminations), avec son **taux de
   TVA**.
4. **Soldes et flux utilisés** : les montants qui entrent dans les calculs. Cliquez sur un montant (ou sur les
   créances et dettes d'une entité) pour voir ses lignes sources.

Bon à savoir :

- Les **jours** sont les jours réels du calendrier, depuis le début de l'exercice jusqu'à la fin du mois d'arrêté
  (212 jours de septembre à mars). Pour une entité dont l'exercice commence en janvier, ils partent de janvier.
- Les créances et les dettes sont TTC : le chiffre d'affaires et les achats sont donc majorés de la **TVA de
  chaque entité** (20 % par défaut). Un administrateur peut changer le taux dans le tableau par entité, par
  exemple 0 % pour une entité exonérée. Chaque changement est inscrit au journal.
- Pour le groupe, chaque entité contribue avec ses flux après éliminations, à son propre taux de TVA.
- Les avances (4421 clients créditeurs, 3411 fournisseurs débiteurs) ne sont pas comptées.
- Les courbes ne montrent que les mois qui ont un bilan importé : un bilan ancien face à des flux récents
  fausserait les délais.
- Sans stocks, la rotation des stocks s'affiche « n.d. » et le cycle se calcule sans elle.
- Un contrôleur d'entité ne voit que son entité.

### Plan de trésorerie

**Pilotage › Plan de trésorerie** prévoit les encaissements et les décaissements à partir de la trésorerie de
clôture, de la prévision (l'**atterrissage**, sinon le **budget**) et des délais de paiement.

![Plan de trésorerie](guide/13-plan-de-tresorerie.jpg)

1. **Réglages** : la version réalisée et le mois de clôture donnent la trésorerie de départ ; la **prévision**
   est automatique (atterrissage s'il contient des montants, sinon budget révisé, sinon budget initial) ou choisie
   dans la liste ; le **périmètre** est le groupe ou une entité ; l'**horizon** est de **12 mois glissants**,
   **jusqu'à la fin de l'exercice** ou de **13 semaines**.
2. **Trésorerie prévisionnelle** : trésorerie de départ, **point bas** (et la période où il est atteint),
   trésorerie finale et nombre de périodes en négatif.
3. **Trajectoire** de la trésorerie en fin de chaque période.
4. **Plan de trésorerie** : encaissements clients et autres encaissements, règlements fournisseurs, salaires,
   impôts et taxes, charges financières, **TVA nette** et flux saisis, puis le flux net et la trésorerie de fin de
   période.
5. **Délais de paiement utilisés** : pour chaque entité, ses délais **réels** de la clôture (DSO, DPO de la page
   Trésorerie) ou des délais **saisis** en jours.
6. **Flux saisis** (choisissez d'abord une entité dans « Périmètre ») : investissements, cessions, emprunts reçus
   et remboursés, dividendes reçus et versés, apports en capital, comptes courants d'associés, impôt sur les
   sociétés et régularisations de TVA, mois par mois.

Bon à savoir :

- Les ventes et les achats de la prévision sont pris **TTC** et encaissés ou payés après le délai de l'entité (un
  mois compte pour 30 jours). Les créances et les dettes de la clôture se dénouent pendant ce délai.
- La **TVA nette** (collectée − déductible) d'un mois est payée le mois suivant ; un crédit de TVA est reporté.
- Les salaires, impôts et taxes et autres charges sont payés le mois même ; les dotations, reprises et éléments
  non courants ne sont pas des flux de trésorerie.
- Pour le groupe, les flux entre entités du groupe sont exclus.
- En 13 semaines, les flux d'un mois sont répartis au prorata des jours de chaque semaine.
- Les montants saisis sont positifs, sauf les comptes courants et la régularisation de TVA (+ reçu, − payé).
  Laisser vide ou 0 efface le flux. Chaque enregistrement est inscrit au journal.
- Un message signale un exercice sans prévision, ou une entité sans délai réel (délai de 0 jour retenu tant
  qu'aucun délai n'est saisi).

### Immobilisations

**Pilotage › Immobilisations** présente le tableau des immobilisations de l'exercice, calcule le plan
d'amortissement de chaque bien et rapproche le **registre des biens** de la balance.

![Immobilisations](guide/13-immobilisations.jpg)

1. **Réglages** : la version réalisée et le mois de clôture (la balance rapprochée) ; le **périmètre** est le
   groupe ou une entité.
2. **Bandeau** : valeur brute, amortissements cumulés et valeur nette comptable à la clôture, acquisitions et
   dotations de l'exercice, écart d'amortissements avec la balance.
3. **Tableau des immobilisations** par rubrique (232 constructions, 233 matériel…) : brut à l'ouverture,
   acquisitions, cessions, brut à la clôture, amortissements à l'ouverture, dotations, reprises sur cessions,
   amortissements à la clôture et VNC.
4. **Rapprochement avec la balance** : brut et amortissements du registre face aux comptes 2 et 28 de la balance,
   et dotations de l'exercice face aux comptes 6191, 6192 et 6193. Écart = balance − registre ; un écart non nul
   est signalé en haut de la page.
5. **Registre des biens** : recherche, **Ajouter un bien**, modifier, supprimer, et l'icône calendrier qui ouvre le
   **plan d'amortissement** du bien, exercice par exercice.

Pour remplir le registre : saisissez les biens un par un, ou téléchargez le modèle Excel dans
**Import › Immobilisations**, complétez-le et importez-le (un bien existant, même entité et même code, est mis à
jour).

Bon à savoir :

- **Linéaire au jour près** : la dotation d'une période est proportionnelle au nombre de jours écoulés depuis la
  mise en service ; elle s'arrête le jour de la cession.
- **Dégressif** (coefficients marocains) : taux linéaire × 1,5 pour une durée de 3 ou 4 ans, × 2 pour 5 ou 6 ans,
  × 3 au-delà ; durée en années entières. La première année court du mois d'acquisition à la fin de l'exercice ;
  on passe au linéaire quand il devient plus favorable ; en cas de cession, le mois de cession compte.
- Les **terrains** (231), les immobilisations **en cours** (239) et les immobilisations financières ne sont pas
  amortis.
- Une **cession** se saisit avec sa date et son prix : le bien sort du brut, ses amortissements sont repris et le
  résultat de cession (prix − VNC) s'affiche dans le registre. Pour une mise au rebut, saisissez un prix de 0.
- Un contrôleur d'entité ne voit et ne modifie que les biens de son entité ; la direction consulte sans modifier.
  Chaque ajout, modification ou suppression est inscrit au journal.

### Budget d'investissements

**Métiers › Investissements** prépare les investissements de l'année budgétaire et verse leurs dotations
aux amortissements dans le budget.

![Budget d'investissements](guide/13-investissements.jpg)

1. **Réglages** : la **version budgétaire** et l'**entité**.
2. **Bandeau** : coût HT des projets, TVA payée, décaissements TTC de l'exercice, dotations des projets,
   dotations prévues (registre + projets) et dotations publiées (« À jour » ou « À republier »).
3. **Projets d'investissement** : **Ajouter un projet**, modifier, supprimer. Pour chaque projet : code,
   libellé, compte d'immobilisation, date de mise en service, montant **HT**, durée, mode (linéaire ou
   dégressif), taux de TVA et **échéancier de paiement** (mois et pourcentage, 100 % au total ; par défaut 100 %
   le mois de mise en service).
4. **Dotations de l'exercice** par compte (6191, 6192, 6193…) : part du registre des biens, part des projets,
   montant publié et autres montants du budget sur ce compte.
5. **Publier dans le budget** verse les dotations, mois par mois, dans la version, sur la BU « Non réparti » de
   l'entité. Une nouvelle publication remplace la précédente ; un message signale une publication dépassée.

Pour remplir les projets : saisissez-les un par un, ou téléchargez le modèle Excel dans
**Import › Investissements**, complétez-le et importez-le (un projet existant, même version, même entité et même
code, est mis à jour). L'échéancier s'écrit « 01/2027 : 40 ; 03/2027 : 60 ».

Bon à savoir :

- Les dotations des projets suivent les mêmes règles que le registre (linéaire au jour près, dégressif
  marocain), à partir de la date de mise en service.
- Le **plan de trésorerie** reprend les projets de la version budgétaire : chaque paiement est décaissé HT + TVA
  le mois prévu, et la TVA est récupérée le mois suivant (elle réduit la TVA nette à payer). Taux de 0 % : aucune
  TVA.
- Si le budget contient déjà des dotations venues d'ailleurs (saisie du budget global, import), elles sont
  affichées en « autres montants » pour éviter un double compte.
- Une version verrouillée, ou un rôle sans droit de saisie, ouvre la page en lecture seule. Chaque ajout,
  modification, suppression et publication est inscrit au journal.

### Comptes clients

**Pilotage › Comptes clients** suit les créances clients de chaque entité à la fin d'un mois du réalisé : balance
âgée, principaux débiteurs, délai de paiement (DSO) et rapprochement avec la balance générale.

![Comptes clients](guide/13-comptes-clients.jpg)

1. **Réglages** : la **version réalisée**, le **mois d'arrêté** et le **périmètre** (groupe ou une entité).
2. **Bandeau** : encours clients, montant échu, échu depuis plus de 90 jours, **DSO**, poids des 10 premiers
   débiteurs et écart avec la balance.
3. **Balance âgée** : retard par rapport à l'échéance, par tranche (non échu, 0-30, 31-60, 61-90, 91-180, 181-360,
   plus de 360 jours), en graphe et en tableau par entité. Les règlements non affectés à une facture sont isolés
   (« Crédits non affectés »).
4. **Principaux débiteurs** : les 100 plus gros encours, avec la part de chacun et son DSO. Les **noms des
   clients ne sont visibles que des rôles Administrateur groupe et Contrôleur groupe** (loi 09-08) ; les autres
   rôles voient les codes et « Nom masqué ».
5. **Évolution** de l'encours, de l'échu et du DSO sur les 12 dernières fins de mois.
6. **Rapprochement avec la balance** : débits clients face aux comptes 3421 à 3425, crédits clients face au
   compte 4421, et l'écart de chaque entité.
7. **Fichiers clients importés** : chaque grand livre et chaque balance âgée, avec son lot d'import ; un rôle qui
   peut saisir les données de l'entité peut les supprimer (la suppression est journalisée).

Deux façons d'alimenter la page, au choix pour chaque entité, dans **Données › Import** :

- **Grand livre clients** : une ligne par facture, avoir ou règlement (montant positif pour une facture, négatif
  pour un avoir ou un règlement, ou deux colonnes Débit et Crédit), avec l'échéance et le lettrage s'il existe.
  Consolida calcule la balance âgée à chaque fin de mois et le DSO. Un nouvel import remplace le grand livre de
  l'entité.
- **Balance âgée clients** : les soldes par client et par tranche à une date d'arrêté, tels que votre logiciel
  comptable les sort. Une balance de même entité et même date est remplacée. Le DSO n'est pas calculé dans ce
  cas (il faut les factures).

Bon à savoir :

- Les règlements soldent d'abord les factures de même lettrage, puis les factures à l'échéance la plus ancienne.
  Une pièce sans échéance est échue à sa date.
- Le **DSO** vaut l'encours × 365 / les factures des 365 derniers jours.
- Une balance âgée n'est utilisée que si elle est datée du mois d'arrêté choisi ; si une entité a les deux, le
  grand livre est préféré.
- Une entité qui tient ses comptes clients dans **une autre devise** est convertie au **cours de clôture** du mois
  (Paramètres › Taux de change), montant par montant. Sans ce cours, elle est écartée et un message l'indique.

La page a trois onglets : **Vue d'ensemble** (ci-dessus), **Provisions** et **Relances**. Le bouton **Exporter**
produit un classeur (ou une présentation, ou un PDF) avec la balance âgée, les principaux débiteurs, les
provisions et les relances ; les
clients y figurent **par leur code seulement**, jamais par leur nom.

#### Provisions pour créances douteuses

![Provisions](guide/13-comptes-clients-provisions.jpg)

1. **Grille de provisionnement** : un taux par tranche d'antériorité, appliqué à la base **hors taxes** des
   créances (taux de TVA de l'entité, réglé dans la page Trésorerie). Par défaut : 0 % jusqu'à 90 jours, 25 % de
   91 à 180 jours, 50 % de 181 à 360 jours, 100 % au-delà. Seuls l'Administrateur groupe et le Contrôleur groupe
   la modifient ; les taux ne peuvent pas baisser avec l'ancienneté.
2. **Provisions proposées et comptabilisées** : pour chaque entité, la provision proposée face au compte **3942**
   de la balance. L'écart indique l'écriture à passer : **dotation 6196** s'il manque de la provision, **reprise
   7196** s'il y en a trop. Consolida ne passe aucune écriture.
3. **Clients à provisionner** : la provision de chaque client et son traitement. Le crayon (ou **Ajouter une
   exception**) permet d'**exclure** un client (par exemple une créance garantie) ou de lui **forcer un taux**
   (par exemple un litige) ; le motif est obligatoire. Choisir « Grille » supprime l'exception.

#### Relances

![Relances](guide/13-comptes-clients-relances.jpg)

Tous les clients en retard de plus de 30 jours, avec le **niveau de relance proposé** selon leur plus ancienne
créance échue : **relance amiable** au-delà de 30 jours, **2e relance** au-delà de 60 jours, **mise en demeure**
au-delà de 90 jours. L'icône d'envoi enregistre la dernière relance (niveau, date, commentaire facultatif) ; la
gomme l'efface. Un client est signalé **« Relance en retard »** tant que la dernière relance est plus douce que le
niveau proposé. Chaque enregistrement est journalisé. Dans l'export, les commentaires sont retirés si les noms
sont masqués.

### Facturation clients

**Métiers › Facturation clients** suit, pour chaque entité, les clients, les factures et avoirs **émis par votre
logiciel comptable**, et les encaissements. Consolida n'émet pas de factures officielles : il sert au suivi et au
recouvrement. Tout ce qui est saisi ici alimente directement **Comptes clients** (balance âgée, DSO, provisions et
relances), en plus des grands livres importés.

La page a trois rubriques :

1. **Factures et avoirs** : recopiez la pièce en **brouillon** (numéro du logiciel comptable, lignes, quantité,
   prix unitaire hors taxes, remise, taux de TVA 20 %, 10 % ou exonéré, compte de produit), puis **Valider**. Le
   numéro du logiciel comptable est gardé tel quel et ne peut être saisi qu'une fois par entité ; laissé vide,
   Consolida donne un numéro interne (`FA-2027-00001`, `AV-…`), sans trou. Une pièce validée ne se modifie plus
   et ne se supprime plus : on l'annule par un **avoir**. Le panneau **Écriture** montre l'écriture CGNC
   correspondante (3421 au débit, 712x et 4455 au crédit), pour contrôler celle de votre logiciel.
2. **Encaissements** : virement, chèque, espèces, effet ou carte. Le montant est affecté aux factures du client,
   automatiquement (la plus ancienne d'abord) ou à la main. Ce qui n'est affecté à aucune facture reste une
   **avance** (compte 4421).
3. **Clients** : code, nom, particulier ou entreprise, ICE, IF, RC, adresse, e-mail, délai de paiement et taux de
   TVA par défaut. Pour une **entreprise**, le délai ne peut pas dépasser **120 jours** (loi 69-21) ; sans
   précision, il est de 60 jours.

Bon à savoir :

- Le bandeau donne l'encours, l'échu, les avances et le nombre de factures validées. Un trou dans la suite des
  numéros internes est signalé.
- Il faut le droit de **saisie des données** de l'entité pour créer ou valider. La direction et l'auditeur
  consultent la page en lecture seule, avec les **codes clients** à la place des noms.
- Les écritures affichées ne sont **jamais passées** dans la comptabilité : elles servent de contrôle.
- Chaque création, validation, encaissement et suppression est inscrit au journal.

### Remonter jusqu'à la source

Sur le compte de résultat et la consolidation, **cliquez sur un montant** : Consolida affiche les lignes qui
le composent, avec le lot d'import, le numéro de ligne du fichier et, s'il y a lieu, le taux de change utilisé.

![Remontée d'un montant jusqu'à ses lignes sources](guide/12-remontee.jpg)

### Analyse des écarts

**Pilotage › Analyse des écarts** liste les écarts par poste, avec leur sens (favorable ou défavorable), les
**seuils de significativité**, la décomposition **volume, mix et prix**, et l'**atterrissage** de l'exercice
(onglet dédié). Vous pouvez commenter chaque écart.

![Analyse des écarts](guide/14-analyse.jpg)

### Versions et validation

**Données › Versions et validation** organise le circuit budgétaire :

1. chaque **contrôleur d'entité** saisit ou importe ses chiffres, commente les écarts au-dessus du seuil, puis
   **soumet** son entité ;
2. le **contrôle de gestion groupe** **valide** ou **renvoie** chaque entité ;
3. une fois toutes les entités validées, l'**administrateur groupe** **verrouille** la version : plus aucune
   modification n'est possible (une tentative est refusée et journalisée). **Dupliquer** une version permet de repartir d'une
   copie, par exemple pour un atterrissage.

![Versions et validation](guide/15-versions.jpg)

### Contrôles et qualité

**Données › Contrôles et qualité** rassemble les vérifications : BU sans données, lignes à classer, anomalies
d'import, écarts de réciprocité, avancement du circuit des versions.

---

## 8. Tableaux de bord

Toutes les pages de **Pilotage** partagent la barre de filtres. Chaque page commence par un **titre-message**
généré à partir des chiffres (par exemple « Le résultat net atteint 47,1 M MAD, 320 k MAD au-dessus du
budget… ») ; le crayon permet de le réécrire, et « Revenir au titre généré » de le rétablir.

| Page | Pour quoi faire |
|---|---|
| **Synthèse** | La page de la direction : indicateurs clés, tendances, principaux écarts |
| **Compte de résultat** | Les soldes intermédiaires de gestion, dépliables poste par poste |
| **Cascade des écarts** | Du budget au réalisé, l'effet de chaque poste ou de chaque entité |
| **Carte de chaleur** | Écarts par entité et par poste, en couleur |
| **Tendances** | Évolution mensuelle, comparée au budget et à l'année précédente |
| **Axes transverses** | Résultats par pôle, campus, programme… |
| **KPI** | Indicateurs sectoriels (coût par étudiant, taux d'occupation…) avec leurs cibles |
| **Reporting par poste** | Le détail d'un poste par entité, BU et mois |
| **Constructeur de vues** | Composez votre propre tableau ou graphe, et enregistrez la vue |

**Présenter en comité.** Sur la Synthèse, le bouton **« Présenter »** affiche la page en plein écran, page par
page comme un diaporama (une couverture, puis les blocs de la synthèse) : flèches **←** et **→** pour avancer ou revenir, **Échap** pour quitter. Les
graphes restent cliquables pendant la présentation, pour répondre à une question en remontant au détail.

![Synthèse pour la direction](guide/10-synthese.jpg)

![Compte de résultat consolidé](guide/11-compte-de-resultat.jpg)

![Cascade des écarts](guide/16-cascade.jpg)

![Carte de chaleur](guide/17-carte-de-chaleur.jpg)

![KPI sectoriels](guide/18-kpi.jpg)

Sur la Synthèse, le bouton **Détail** d'un indicateur ouvre sa décomposition par entité, puis par BU.

---

## 9. Budget pédagogique

**Métiers › Budget pédagogique** calcule le coût des enseignements (vacations, stages, surveillance, retenue à
la source). Le budget se **saisit entièrement dans l'application** ; un classeur Excel de référence peut aussi
être importé.

![Budget pédagogique](guide/19-pedagogie.jpg)

1. **Créer un budget sans Excel** : cliquez sur **Créer un budget**, donnez-lui un nom, puis saisissez dans
   l'onglet **Hypothèses**, dans cet ordre :
   - **Filières** : ajoutez chaque filière (code court), le nombre d'enseignants par groupe APP et, si besoin,
     le coût des permanents (coût horaire, ou masse salariale × quote-part) ;
   - **Descriptifs** : **Nouveau descriptif** crée une maquette ; ajoutez ses modules avec leurs heures de CM,
     APP, TD, TP, stage et évaluation ;
   - **Effectifs** : ajoutez une promotion par année d'études, avec la maquette suivie et l'effectif ;
   - **Taux horaires** : la grille des vacataires par grade et le poids de chaque grade par filière ;
   - **Paramètres** et **Scénarios** : les valeurs proposées (tailles de groupes, part des vacataires…) sont à
     adapter à votre établissement.

   Cliquez sur **Enregistrer** : le tableau de bord se calcule aussitôt. Un budget statistique existant n'est
   jamais écrasé : retirez-le d'abord pour en créer un autre.
2. Ou cliquez sur **Importer un classeur** et choisissez votre classeur de budget pédagogique. Consolida reconnaît
   les deux modèles de référence, recalcule tout avec son propre moteur et **compare ses totaux à ceux
   d'Excel** : le message indique le nombre d'écarts éventuels.
3. Choisissez la **méthode** :
   - **statistique** : à partir des effectifs, des heures des maquettes et des taux moyens ;
   - **nominative** : enseignant par enseignant, avec leurs affectations et leurs taux.
4. L'onglet **Hypothèses** permet de modifier les effectifs, les taux, les affectations, les descriptifs de
   formation, le calendrier et les scénarios ; les résultats se recalculent aussitôt.
5. La **passerelle** publie le budget pédagogique dans la consolidation du groupe, poste par poste ; une
   publication peut être annulée.
6. L'affichage **Pilotage** sert à décider et à présenter :
   - le **centre d'alertes** regroupe tout ce qui demande une action : marge négative, promotion sous son seuil
     d'effectif, part des vacataires au-dessus du plafond, part des permanents sous la cible, permanents en
     sous-service ou en heures complémentaires, intervenants absents du référentiel, frais de scolarité non
     saisis. Chaque alerte a un bouton qui mène à l'endroit où l'on corrige ;
   - la **rentabilité** par filière et par promotion : chiffre d'affaires de scolarité, coût complet, marge et
     **seuil d'effectif** (le nombre d'étudiants qui couvre le coût). Par défaut, le moteur recalcule les groupes
     pour chaque effectif, d'après les tailles de groupe et les seuils d'ouverture des **Hypothèses** ; le choix
     **Actuels** montre le seuil avec le nombre de groupes d'aujourd'hui. « Hors d'atteinte » signifie que chaque
     groupe supplémentaire coûte plus que les frais des étudiants qu'il accueille. Pour la
     méthode statistique, les frais de scolarité se saisissent dans la passerelle ; sans eux, aucune marge
     n'est affichée ;
   - **Présenter** ouvre le mode comité (couverture, chiffres clés, alertes, rentabilité) ; **Exporter** produit
     le même contenu en PowerPoint, PDF ou Excel, et **Partager** l'ajoute à un partage.

Seuls l'administrateur groupe et le contrôleur groupe peuvent importer un classeur. Les salaires et taux
individuels ne sont visibles que par ces deux rôles.

### Le budget global de l'entité

Le menu **Métiers › Budget global** construit la balance budgétaire des classes 6 et 7 de chaque entité, compte
par compte. Le budget pédagogique en est la partie opérationnelle : ce qu'il publie par sa passerelle y apparaît
automatiquement.

1. Choisissez la **version budgétaire** (initiale, révisée ou scénario), l'**entité** et la **référence** : le
   réalisé N-1 est proposé, mais vous pouvez prendre le budget N-1, une autre version, ou aucune.
2. La grille montre, pour chaque compte, la référence, les montants **verrouillés** (cadenas : budget pédagogique
   publié et autres imports de la version, modifiables à leur source), votre **saisie** et le **budget** total.
3. Pour chaque compte, choisissez la **répartition** : 12 parts égales, profil de la référence, ou 12 mois saisis.
   La flèche à gauche du compte ouvre le détail mensuel ; modifier un mois fait passer le compte en « 12 mois
   saisis ».
4. **Référence + %** reprend la référence de chaque compte majorée du pourcentage choisi. **Ajouter un compte**
   ajoute un compte du plan que l'entité n'utilise pas encore.
5. **Enregistrer** verse la saisie dans la version, sur la BU « Non réparti » de l'entité. Un nouvel
   enregistrement remplace le précédent ; le lot apparaît dans **Import**, où il peut être annulé. La répartition
   vers les BU se fait ensuite dans **Répartition analytique**.

Les sous-totaux produits, charges et résultat se mettent à jour à chaque saisie. Une version verrouillée, ou un
rôle sans droit de saisie, ouvre la page en lecture seule.

### La répartition analytique

Le menu **Métiers › Répartition analytique** ventile les montants de la BU « Non réparti » d'une entité (budget
global saisi, ou balance importée sans BU) vers ses BU. Elle vaut pour le budget comme pour le réalisé, pour les
produits comme pour les charges.

1. Choisissez la **version** et l'**entité**. Le tableau « Répartition par compte » liste les montants de la BU
   « Non réparti », compte par compte et sous-compte par sous-compte.
2. **Nouvelle règle** : choisissez ce que la règle vise.
   - un **sous-compte** de l'entité, par le début de son numéro (« 61311 » vise 61311000, 613115…) ;
   - un **poste** du plan du groupe, avec ses sous-postes ;
   - une **nature** : produits, charges, ou tout.
3. Choisissez la méthode.
   - **Pourcentages par BU** : le total peut rester sous 100 %, et le reste demeure non réparti (charges fixes non
     imputables).
   - **Clé de répartition** : une clé de *Paramètres › Clés de répartition* (parts fixes, inducteur ou chiffre
     d'affaires), limitée aux BU de l'entité.
4. Pour chaque montant, **la règle la plus précise s'applique** : sous-compte, puis poste, puis nature. Le tableau
   montre la règle retenue, la part de chaque BU et la colonne **Non réparti**.
5. **Appliquer la répartition** écrit le résultat dans un lot « Répartition analytique », qui remplace le
   précédent. Les montants d'origine ne changent pas et restent traçables. Si le budget ou les règles changent
   ensuite, l'état passe à **À recalculer** : appliquez de nouveau.

Les règles valent pour toutes les versions de l'entité. Une version verrouillée, ou un rôle sans droit de saisie,
ouvre la page en lecture seule.

---

## 10. Exporter et partager

### Exporter une page

Sur chaque page de pilotage, le bouton **Exporter** propose :

- **Excel (.xlsx)** : un onglet « Sommaire » avec des liens vers chaque onglet, puis un onglet par vue (titre-message,
  tableau aux couleurs du groupe, totaux mis en valeur, négatifs entre parenthèses, source). Le classeur s'imprime
  directement en A4 paysage, avec un pied de page « Strictement confidentiel » numéroté ;
- **PowerPoint (.pptx)** : une couverture, une diapositive « Les messages clés » qui reprend le titre de chaque
  diapositive avec sa page, puis une diapositive par vue avec des graphes PowerPoint modifiables ;
- **PDF** : un rapport A4 paysage, avec page de garde, sommaire et commentaires des écarts.

L'option **« Remplacer les noms des personnes par des codes »** est cochée par défaut (protection des données
personnelles, loi 09-08).

![Menu Exporter](guide/20-exporter.jpg)

Depuis la version 2.0, le bouton **Exporter** est aussi présent sur tous les écrans financiers du menu Pilotage :

| Écran | Contenu de l'export |
|---|---|
| Balance consolidée | La balance par entité (agrégation, éliminations, consolidé) et le contrôle des paires réciproques |
| États CGNC | Le bilan actif, le bilan passif et le CPC, en N et N-1 |
| Tableau de bord consolidé | Les indicateurs, la cascade du résultat, la structure du bilan, le TFR, la CAF et la contribution des entités |
| Trésorerie | Les indicateurs à la clôture, les montants, l'évolution des délais et le détail par entité |
| Plan de trésorerie | Le plan mois par mois (ou semaine par semaine), avec la trésorerie de fin de période en graphe |
| Immobilisations | Le tableau des immobilisations par rubrique et le registre des biens |
| Comptes clients, Consolidation statutaire, Retraitements et États IFRS | Comme décrit dans leurs sections du chapitre 7 |

Chaque onglet Excel rappelle sa **source** sous le tableau. Les droits sont respectés : un contrôleur d'entité
n'exporte que son périmètre, et **aucun salaire individuel** ne figure dans ses exports.

![Exporter depuis l'écran Trésorerie](guide/65-export-tresorerie.jpg)

### Partager en lecture seule

Le bouton **Partager** ajoute la page à un « panier » de partage (jusqu'à 20 vues, chacune avec ses filtres).
Cliquez ensuite sur **Créer le partage** et choisissez le **canal** :

| Canal | Comment le lecteur l'ouvre | Protection |
|---|---|---|
| **Fichier** | Un fichier HTML chiffré, lisible hors ligne dans n'importe quel navigateur | Code d'ouverture de 12 caractères, affiché une seule fois |
| **Wi-Fi local** | Un lien et un QR code, depuis un appareil connecté au même Wi-Fi | Code PIN ; blocage après 5 codes faux ; révocable |
| **Internet** | Un lien sécurisé (https) et un QR code, lisibles de partout | Code PIN ; 24 heures au plus ; révocable |

![Créer un partage](guide/21-partage.jpg)

- Le contenu est **figé** (les chiffres au moment du partage) et en **lecture seule**.
- **Transmettez le code par un autre canal** que le fichier ou le lien (téléphone, SMS).
- Pour le Wi-Fi et Internet, votre ordinateur doit rester allumé avec Consolida ouvert : le partage s'arrête à
  la fermeture de l'application. Windows peut demander d'autoriser Consolida sur le réseau : choisissez
  « Réseaux privés » puis « Autoriser l'accès ».
- Le partage par **Internet** est désactivé par défaut : l'administrateur groupe l'active dans
  **Référentiels › Partage**, après avoir lu l'avertissement.

La page **Partage › Partages actifs** liste tous les partages, avec leur expiration. Elle permet de **révoquer**
un lien, de **débloquer** un partage après des codes faux, et de consulter le **journal des accès**.

![Partages actifs](guide/22-partages-actifs.jpg)

---

## 11. Utilisateurs, sauvegardes et journal

### Utilisateurs et rôles

**Administration › Utilisateurs** (administrateur groupe) : créez les comptes, avec un **rôle** et un
**périmètre** (tout le groupe, des entités entières ou des BU isolées). Le nouvel utilisateur reçoit un mot de
passe temporaire, à changer à sa première connexion.

![Utilisateurs](guide/24-utilisateurs.jpg)

| Rôle | Peut |
|---|---|
| **Administrateur groupe** | Tout, y compris les utilisateurs, les sauvegardes et le partage par Internet |
| **Contrôleur groupe** | Paramétrer, importer, valider les entités, voir les données personnelles, exporter et partager, consulter le journal |
| **Contrôleur d'entité** | Sur son périmètre : importer, commenter, soumettre son entité, exporter et partager |
| **Direction** | Consulter les tableaux de bord de son périmètre et répondre aux commentaires |
| **Auditeur** | Tout consulter, y compris le journal d'audit, sans rien modifier ni exporter |

### Sauvegardes et restauration

**Administration › Sauvegardes** (application de bureau) :

- une **copie chiffrée automatique** est faite toutes les 3 minutes en cas de modification, et une à la
  fermeture de l'application ;
- **Sauvegarde nommée** crée une copie à garder, par exemple « Avant présentation au COMEX » ;
- **Changer…** choisit le dossier de sauvegarde. Un disque externe ou un dossier synchronisé protège contre la
  perte de l'ordinateur ; les copies restent chiffrées.

**Indicateur de sauvegarde.** Dans la barre du haut, à côté du choix de la langue, une petite icône de disquette
indique l'âge de la dernière copie : « 2 min » sur un écran de portable, « Sauvegardé il y a 2 min » sur un grand
écran. Survolez-la (ou atteignez-la avec la touche Tab) pour voir la date exacte de la dernière copie. La pastille
est **verte** quand tout est copié, **bleue** quand des modifications récentes attendent la prochaine copie (moins
de 3 minutes), **orange** si le dossier de sauvegarde est indisponible (disque débranché : choisissez un autre
dossier). Vos modifications, elles, sont toujours enregistrées aussitôt dans le fichier projet.

![Indicateur de sauvegarde dans la barre du haut](guide/27-indicateur-sauvegarde.jpg)

Pour **restaurer**, cliquez sur **Restaurer** en face de la sauvegarde voulue. L'état actuel est d'abord sauvegardé
(« Avant restauration »), puis le projet se rouvre verrouillé : connectez-vous avec le **mot de passe en vigueur
à la date de la sauvegarde**.

### Journal d'audit

**Administration › Journal d'audit** trace chaque action (connexion, import, modification d'un référentiel,
validation, export, partage…). Les entrées sont **chaînées** : toute modification après coup est détectée par le
bouton de vérification d'intégrité.

![Journal d'audit](guide/26-journal.jpg)

---

## 12. Questions fréquentes

**J'ai perdu mon mot de passe.** Utilisez la clé de récupération depuis l'écran de connexion (chapitre 3). Un
autre utilisateur peut aussi demander à l'administrateur de réinitialiser son mot de passe.

**J'ai oublié l'identifiant de l'administrateur.** La clé de récupération affiche la liste des administrateurs
du projet avec leur identifiant (chapitre 3). À la création d'un projet, l'identifiant proposé est `admin`.

**J'ai perdu le mot de passe et la clé de récupération.** Le projet ne peut plus être ouvert : c'est la garantie
qu'un voleur ne le pourrait pas non plus. Restaurez une sauvegarde dont vous connaissez le mot de passe.

**Comment passer le projet à un collègue ?** Copiez le fichier `.cbh` (clé USB, partage réseau) et créez-lui un
compte dans Administration › Utilisateurs. Le fichier reste chiffré pendant le transport.

**Un montant me semble faux.** Cliquez dessus pour remonter à ses lignes sources : fichier, lot d'import et
numéro de ligne. Corrigez le fichier, puis réimportez-le en choisissant « Remplacer ».

**Une version verrouillée doit être corrigée.** L'administrateur groupe peut la **déverrouiller** (action
journalisée), ou la **dupliquer** pour travailler sur une copie.

**Consolida envoie-t-il des données sur Internet ?** Non. Il n'y a ni compte, ni télémétrie, ni rapport de
plantage. Seules deux actions, toujours déclenchées par vous, sortent de l'ordinateur : le partage par Internet
(un instantané chiffré, dont la clé n'est jamais transmise au serveur) et la recherche web d'une définition de KPI
(ouverture de votre navigateur).

**L'application est lente à l'ouverture d'un très gros projet.** C'est normal : les montants sont chargés en
mémoire à l'ouverture (environ 2,5 secondes pour un million de montants), pour que chaque page s'affiche ensuite
instantanément.
