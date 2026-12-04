# PRD — Consolida : cahier des charges fonctionnel

Version 1.0 — validée par le propriétaire le 27/11/2026.
Toutes les exigences ci-dessous sont **validées**. Les identifiants (`EX-…`) servent à les référencer dans le PLAN, les PR et les tests.

---

## 1. Contexte et objectifs

### 1.1 Contexte
Un holding marocain de l'enseignement supérieur privé détient plusieurs entités : des universités ou pôles (Santé : médecine, dentaire, pharmacie ; Architecture ; etc.) et des **cliniques**. Chaque entité a plusieurs business units (BU). Les budgets arrivent dans des formats hétérogènes : certains ne couvrent que les charges, d'autres que les produits, d'autres les deux. Les exercices diffèrent (année académique de septembre à août, année civile). Le contrôle de gestion groupe consolide aujourd'hui sous Excel, au prix de beaucoup de manipulations et sans aucune traçabilité.

### 1.2 Objectifs
1. Consolider de façon **crédible et auditable** des budgets hétérogènes, à tous les niveaux : BU, entité, regroupement libre d'entités, holding.
2. Suivre l'exécution : budget, réalisé, écarts, atterrissage.
3. Produire des **tableaux de bord et des reportings au niveau des Big Four et de McKinsey**.
4. Proposer un mode **« Budget pédagogique »** qui remplace les modèles Excel actuels (voir `fixtures/pedagogique/`).
5. Rester **générique** : utilisable par n'importe quel holding, de n'importe quel secteur, sans programmation.
6. Être **gratuit, local et sécurisé**, avec un **design premium et moderne**.

### 1.3 Utilisateurs types
| Persona | Besoins |
|---|---|
| Contrôleur de gestion groupe (utilisateur principal, administrateur) | Paramétrer, importer, consolider, analyser, commenter, présenter au COMEX |
| Contrôleur d'entité | Importer et corriger les budgets de ses entités et BU |
| Direction (DG, DAF, COMEX) | Consulter les tableaux de bord sur PC et sur mobile, recevoir des exports |
| Auditeur (interne ou externe) | Vérifier la traçabilité, le journal et les contrôles |

### 1.4 Glossaire
- **Holding** : racine du périmètre d'un fichier projet.
- **Entité** : société ou établissement juridique ; possède une devise, un exercice et un pourcentage de détention.
- **BU** : business unit d'une entité ; a un **type budgétaire** (charges seules, produits seuls ou mixte) et un **rôle** (productive ou support).
- **Axe transverse** : dimension libre qui relie des BU de plusieurs entités (par exemple « Activité groupe » : Formation santé, Soins, Ingénierie…).
- **Poste** : élément du plan de postes commun au groupe (3 niveaux : rubrique > poste > sous-poste).
- **Version** : jeu de données daté et typé (budget initial, révisé n, réalisé, atterrissage, scénario).
- **Inducteur** : volume non monétaire (effectifs, lits, journées, ETP, m²…).
- **Flux interne** : opération entre deux entités du groupe, à éliminer en consolidation.

---

## 2. Fichier projet, démarrage et modes

- **EX-F01** Un fichier projet `.cbh` contient tout : paramétrage, données, utilisateurs et journal. On peut en ouvrir un seul à la fois, et la liste des fichiers récents est conservée.
- **EX-F02** À la création, on choisit le **mode** : `Budget complet` ou `Budget pédagogique`. On choisit aussi le nom du holding, la devise de consolidation (MAD par défaut) et la langue.
- **EX-F03** À la création, on définit le compte administrateur (identifiant et mot de passe d'au moins 12 caractères, avec une jauge de robustesse). Une **clé de récupération** est générée (24 mots ou 32 caractères en groupes ; *réalisé en phase 1 : 52 caractères en 13 groupes de 4, pour 256 bits d'entropie conformément à ARCHITECTURE §6.1*) et affichée **une seule fois**, avec un bouton « Imprimer » et une case « J'ai conservé ma clé » obligatoire.
- **EX-F04** Un **assistant de premier paramétrage** (5 étapes, ignorable) : holding, entités, BU, plan de postes (modèle proposé), utilisateurs.
- **EX-F05** Un bouton « Ouvrir les données de démonstration » charge le holding fictif : 2 universités, 1 clinique, 8 BU, 24 mois de budget, de réalisé et de N-1, des inducteurs, un budget pédagogique.
- **EX-F06** Le mode `Budget pédagogique` peut activer la **passerelle** vers un fichier `Budget complet` (voir §10.9).
- **EX-F07** À l'ouverture, l'application vérifie la version de schéma du fichier. Si une conversion est nécessaire, elle fait d'abord une sauvegarde, puis convertit, et l'indique à l'utilisateur.

---

## 3. Paramétrage (mode Budget complet)

### 3.1 Structure
- **EX-P01** Holding : nom, logo (PNG ou SVG, utilisé dans l'interface et les exports), couleur d'accent, devise de consolidation.
- **EX-P02** Entités : code, nom, secteur (liste ouverte : Enseignement supérieur, Santé/Clinique, Services, Industrie, Commerce, Immobilier, Holding, Autre), devise, **mois de début d'exercice** (1 à 12), pourcentage de détention (champ stocké, utilisé plus tard), dates d'entrée et de sortie du périmètre, statut actif.
- **EX-P03** BU : code, nom, entité, **type budgétaire** (`CHARGES` | `PRODUITS` | `MIXTE`), **rôle** (`PRODUCTIVE` | `SUPPORT`), responsable (texte), actif.
- **EX-P04** Jusqu'à **3 axes transverses** nommés librement, chacun avec ses valeurs. Chaque BU peut être rattachée à une valeur par axe. L'écran de rattachement est une matrice BU × axes, avec édition en masse.
- **EX-P05** Regroupements d'entités enregistrés (par exemple « Pôle Santé » = entités A + B), réutilisables comme périmètre.

### 3.2 Plan de postes du groupe
- **EX-P10** Hiérarchie sur 3 niveaux, avec pour chaque poste : code, libellé fr et en, **nature** (`PRODUIT` | `CHARGE`), **famille de gestion** (pour les soldes intermédiaires de gestion : chiffre d'affaires, autres produits, achats consommés, charges externes, impôts et taxes, charges de personnel, dotations, autres charges, financier, non courant, impôt sur les résultats), référence au CGNC (facultative), ordre d'affichage.
- **EX-P11** Modèles fournis : « CGNC simplifié (classes 6 et 7) », « Enseignement supérieur », « Clinique », « Générique international ». On les importe puis on les modifie.
- **EX-P12** **Correspondance par entité** : règles qui relient le code ou le libellé source d'une entité à un poste du groupe. Types de règles : égalité exacte, préfixe (`6134*`), expression régulière, plage de comptes. Les règles sont priorisées. Une prévisualisation montre les lignes non reliées.
- **EX-P13** Les correspondances sont mémorisées et réappliquées automatiquement aux imports suivants. Une ligne non reliée bloque la validation de l'import (ou va dans un poste « À classer », selon le paramétrage).

### 3.3 Autres référentiels
- **EX-P20** Devises et **taux de change** (moyen mensuel pour le compte de résultat, de clôture, budgétaire), avec saisie ou import.
- **EX-P21** **Unités d'inducteurs** : catalogue paramétrable (code, libellé, unité, mode d'agrégation : somme, moyenne ou dernière valeur), avec des modèles par secteur : effectif étudiants, nouveaux inscrits, diplômés, heures d'enseignement, lits, journées d'hospitalisation, admissions, consultations, actes, passages aux urgences, ETP, m², etc.
- **EX-P22** **Seuils de significativité** : un défaut (par exemple |écart| > 5 % **et** > 50 000 MAD), surchargeable par poste et par entité. Au-delà du seuil, un code couleur s'affiche et un commentaire devient obligatoire avant validation du reporting.
- **EX-P23** **Clés de répartition** : par inducteur (ETP, m², effectifs…), par chiffre d'affaires, ou par pourcentages fixes ; rattachées à une BU support source et à un ensemble de BU cibles.
- **EX-P24** **Règles de flux internes** (voir §6.3).
- **EX-P25** **Utilisateurs et rôles** (voir §13).

---

## 4. Import des données

### 4.1 Types d'import
`Budget` · `Réalisé` · `Atterrissage` · `Inducteurs` · `Taux de change` · `Descriptif et budget pédagogique` (mode pédagogique) · `Plan de postes` · `Structure` (entités, BU, axes).

### 4.2 Formats
- **EX-I01** Version 1 : **.xlsx, .xls, .xlsm** (macros ignorées), **.csv** (séparateur et encodage détectés, UTF-8 ou Windows-1252), **.ods**.
- **EX-I02** Version 2 : modèles d'import pour les exports de logiciels comptables (Sage, SAP, Odoo…), sous forme de profils préparamétrés.
- **EX-I03** Le PDF et l'OCR sont hors périmètre de la version 1.

### 4.3 Assistant d'import (déroulé obligatoire)
1. **Fichier** : glisser-déposer ou parcourir ; calcul de l'empreinte SHA-256 ; avertissement si le même fichier a déjà été importé.
2. **Onglet et zone** : choix de l'onglet ; détection automatique de la ligne d'en-tête et de la zone de données ; ajustement manuel possible.
3. **Orientation** : mois en colonnes, mois en lignes, ou colonne de période ; reconnaissance des intitulés de mois en français et en anglais (« Janv », « janvier », « 01/2027 », « T1 », « S1 »…).
4. **Colonnes** : correspondance de chaque colonne avec un champ (code poste, libellé, montant, période, entité, BU, entité partenaire, inducteur…).
5. **Contexte** : **période** (exercice et mois de début), **entité**, **BU**, **version**. Chacun peut être fixé pour tout le fichier ou lu dans une colonne.
6. **Correspondance des postes** : application des règles mémorisées ; table des lignes non reliées, que l'on relie en un clic (avec suggestions par similarité de libellé).
7. **Contrôles** : montants non numériques, doublons, périodes hors exercice, BU incohérente avec son type budgétaire (par exemple un produit dans une BU `CHARGES` donne un avertissement), totaux du fichier comparés aux totaux importés.
8. **Aperçu** : tableau croisé poste × mois du résultat, avec les totaux.
9. **Validation** : mode `Ajouter` ou `Remplacer` (remplace les données de la même version, de la même entité et de la même BU sur les périodes concernées). Création d'un **lot d'import** traçable.

- **EX-I10** Les formats de nombre marocains et français sont reconnus : espace ou espace insécable comme séparateur de milliers, virgule décimale, négatifs entre parenthèses, suffixes « MAD » ou « DH ».
- **EX-I11** Le **profil d'import** (zone, orientation, colonnes, contexte, correspondance) est enregistré sous un nom et proposé automatiquement si la structure du fichier est reconnue.
- **EX-I12** Un lot peut être **annulé** (suppression logique, tracée), à condition que la version ne soit pas verrouillée.
- **EX-I13** Un **modèle Excel standard** est téléchargeable pour chaque type d'import.
- **EX-I14** Chaque fait importé garde la référence du lot, de l'onglet et de la ligne source, pour la remontée depuis les tableaux de bord.

---

## 5. Versions et circuit de validation

- **EX-V01** Types de version : `BUDGET_INITIAL`, `BUDGET_REVISE` (numérotées), `REALISE`, `ATTERRISSAGE` (une par mois de calcul), `SCENARIO` (nom libre, par exemple « Optimiste »), `N-1` (réalisé de l'exercice précédent, importé comme `REALISE` de l'année N-1).
- **EX-V02** Statuts : `BROUILLON` → `SOUMIS` → `VALIDE` → `VERROUILLE`. Le statut se gère au niveau de la version **et** par entité. Seul l'administrateur groupe verrouille et déverrouille ; le déverrouillage exige un motif et est journalisé.
- **EX-V03** Pour modifier une version verrouillée, on la duplique (par exemple « Révisé 2 » créé à partir de « Révisé 1 »).
- **EX-V04** **Atterrissage** : trois méthodes au choix, par poste ou en global. (a) Réalisé cumulé + budget restant ; (b) réalisé cumulé + tendance (moyenne des n derniers mois) ; (c) saisie ou import manuel. L'application affiche l'atterrissage comparé au budget, avec l'écart.

---

## 6. Moteur de consolidation

### 6.1 Périmètres
- **EX-C01** Périmètre au choix : une BU, plusieurs BU, une entité, un regroupement enregistré, une sélection libre d'entités ou de BU, le holding entier, ou une valeur d'axe transverse (par exemple toutes les BU « Formation santé » du groupe).

### 6.2 Modes
- **EX-C02** **Agrégation brute** (somme simple) **ou** **consolidation** (avec éliminations des flux internes). Le choix se fait dans la barre de filtres commune, et une vue comparative montre les deux modes côte à côte, avec l'écart.
- **EX-C03** Consolidation de gestion à 100 % en version 1 ; le pourcentage de détention est stocké, et des méthodes (intégration proportionnelle, mise en équivalence) sont prévues en version 2.

### 6.3 Flux internes
- **EX-C10** Repérage : par une colonne « Entité partenaire » dans le fichier importé, **ou** par une règle (par exemple : poste « Frais de gestion holding » d'une entité X = flux interne avec la Holding ; poste « Produits de prestations intragroupe » = flux interne avec l'entité indiquée).
- **EX-C11** **Tableau de réciprocité** : pour chaque couple d'entités, période et version, les montants déclarés par A envers B et par B envers A, l'écart, et son statut (rapproché, ou écart supérieur au seuil). Ce tableau est exportable.
- **EX-C12** Élimination : on élimine le montant rapproché ; l'écart de réciprocité reste visible sur une ligne « Écart de réciprocité intragroupe », jamais masquée.

### 6.4 BU incomplètes (charges seules ou produits seules)
- **EX-C20** **Indicateur de couverture** affiché à côté de toute marge : « Marge calculée sur 7 BU sur 10 ; 3 BU n'ont que des charges (X MAD) ».
- **EX-C21** La marge est calculée **uniquement sur le périmètre complet**. Les charges des BU qui n'ont que des charges apparaissent en « Coûts non affectés », et les produits des BU qui n'ont que des produits en « Produits non appariés ».
- **EX-C22** **Répartition des charges de structure**, activable vue par vue : les BU support (et la holding) sont réparties vers les BU productives selon les clés de §3.3, en cascade ordonnée. L'application affiche une marge avant répartition et une marge après répartition. Le détail de la répartition est consultable et exportable.

### 6.5 Temps et devises
- **EX-C30** Les faits sont stockés par **mois civil** (AAAA-MM). Une consolidation porte sur une **période d'analyse** : exercice d'une entité de référence, année civile, année académique (septembre à août) ou période libre. Les entités dont l'exercice diffère sont recalées mois par mois, sans retraitement.
- **EX-C31** Conversion vers la devise de consolidation : taux moyen du mois pour les flux. Le type de taux est paramétrable par version (par exemple un taux budgétaire pour le budget).

---

## 7. Suivi et analyse des écarts

- **EX-A01** Comparaisons disponibles : budget/réalisé, budget/atterrissage, réalisé/N-1, révisé/initial, scénario/base. Chacune en mensuel, en cumul depuis le début de l'exercice et en annuel.
- **EX-A02** Écart en valeur et en %, avec un sens favorable ou défavorable selon la nature du poste (un dépassement de charge est défavorable, un dépassement de produit est favorable).
- **EX-A03** Lorsque des inducteurs sont disponibles, l'écart est **décomposé en effet volume, effet prix ou taux, et effet mix**. Par exemple, l'écart de chiffre d'affaires de scolarité se décompose en effet effectifs × effet frais moyen.
- **EX-A04** **Commentaires** au niveau d'une cellule (poste × entité × période × version) : auteur, date, fil de réponses, statut (ouvert ou résolu). Le commentaire est obligatoire pour les écarts au-delà du seuil avant de faire passer le reporting au statut « validé ».
- **EX-A05** Les commentaires marqués « message clé » alimentent la page de synthèse pour la direction.

---

## 8. Tableaux de bord (au niveau des Big Four et de McKinsey)

Principes (détaillés dans DESIGN.md §6) : **un titre qui énonce le message** (« Les charges de personnel dépassent le budget de 4,2 M MAD, principalement à la Clinique A »), un graphe par message, une source et un périmètre indiqués sous chaque visuel, aucune décoration superflue.

**Barre de filtres commune** (EX-D00) : période (mois, cumul, année, période libre), version de référence et version comparée, périmètre (§6.1), mode (agrégation ou consolidation), répartition (avant ou après), devise d'affichage, unité (MAD, k MAD, M MAD).

| Page | Contenu obligatoire |
|---|---|
| **EX-D01 Synthèse pour la direction** | 4 à 6 cartes d'indicateurs clés (chiffre d'affaires, EBITDA ou marge, charges de personnel, résultat, et 2 KPI sectoriels au choix), chacune avec la valeur, l'écart en valeur et en %, et une mini-courbe sur 12 mois. Les 3 messages clés (tirés des commentaires). Un mini graphe en cascade. Un top 5 des écarts défavorables et favorables. |
| **EX-D02 Compte de résultat consolidé** | Présentation par soldes intermédiaires de gestion (chiffre d'affaires, valeur ajoutée, EBE ou EBITDA, résultat d'exploitation, résultat courant, résultat net). Colonnes : budget, réalisé, écart, écart %, N-1, atterrissage ; en mois, cumul et année. Lignes dépliables (rubrique, poste, sous-poste, entité, BU). Ligne de couverture. |
| **EX-D03 Analyse des écarts en cascade** | Graphe en cascade du budget au réalisé (ou à l'atterrissage), par poste puis par entité, à basculer. Décomposition volume, prix et mix lorsque c'est disponible. |
| **EX-D04 Carte de chaleur** | Matrice entités (ou BU) × postes, colorée selon les seuils, avec tri et un clic qui ouvre le détail. |
| **EX-D05 Tendances** | 12 ou 24 mois glissants, réalisé comparé au budget, atterrissage projeté avec une zone d'incertitude (minimum et maximum des méthodes). |
| **EX-D06 Axes transverses** | Comparaison des valeurs d'un axe (par exemple Formation santé, Soins…) : chiffre d'affaires, marge, couverture, KPI. Graphes en barres triés, et nuage de points marge × taille. |
| **EX-D07 KPI sectoriels** | Indicateurs de la bibliothèque (§11) adaptés au secteur de chaque entité, avec la valeur, la cible, la référence (si saisie) et la tendance. Fiche détaillée de chaque KPI : formule, interprétation, source. |
| **EX-D08 Budget pédagogique** | Volumes (heures par nature et par statut), valeur (permanents et vacataires), coût par étudiant, coût par heure, part des permanents comparée à la cible, comparaison de l'ancien et du nouveau descriptif, comparaison des scénarios. |
| **EX-D09 Contrôles et qualité** | Réciprocité des flux internes, couverture des BU, lignes « À classer », imports en anomalie, versions non validées, commentaires manquants, vérification de l'intégrité du journal. |

- **EX-D10 Remontée jusqu'à la source** : tout chiffre est cliquable. Un panneau latéral s'ouvre avec la décomposition (entités, BU, sous-postes, mois), puis les lignes importées (fichier, onglet, ligne, utilisateur, date), et les commentaires.
- **EX-D11 Constructeur de vues** : choix des lignes (dimensions), des colonnes (périodes, versions, mesures), du périmètre et des indicateurs, et du type de visuel (tableau, barres, courbes, cascade, carte de chaleur). Les vues sont enregistrées, nommées, partageables (§12) et exportables (§14).
- **EX-D12 Reporting par poste** : un poste (ou une rubrique) analysé en agrégé ou en détail, par entité, par BU, par axe et par période.
- **EX-D13 Mobile** : lecture des pages D01, D02 (version condensée), D03, D05 et D07, avec des cartes de KPI que l'on fait défiler. Pas de paramétrage sur mobile.

---

## 9. Hors paramétrage : à faire figurer dans l'interface

- **EX-U01** Palette de commandes (Ctrl+K ou Cmd+K) : naviguer, rechercher une entité, une BU ou un poste, lancer un import, changer de version, basculer le thème.
- **EX-U02** Fil d'Ariane de la remontée détaillée, avec retour en arrière.
- **EX-U03** Centre de notifications (imports terminés, sauvegardes, contrôles en échec).

---

## 10. Mode « Budget pédagogique »

> **Référence : `fixtures/pedagogique/`.** Le fichier `Budget_Pedagogique_PoleSante_ANONYMISE.xlsx` illustre la **méthode statistique** ; le fichier `Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx` illustre la **méthode nominative**. Leurs formules font foi. Les résultats de `expected_results.json` doivent être retrouvés à 1 MAD et 0,1 h près (CLAUDE.md, invariant 7).

### 10.1 Structure
- **EX-PE01** Hiérarchie : Entité ou Pôle → **Filière** (Médecine, Dentaire, Pharmacie, Architecture…) → **Promotion** (filière × niveau ; libellé, actif oui/non, effectif) → semestre → module → élément.
- **EX-PE02** **Niveau de détail par filière** : `STATISTIQUE` ou `NOMINATIF` (§10.4 et §10.5). On peut passer d'une filière du statistique au nominatif, avec une aide qui génère les lignes d'affectation à compléter.

### 10.2 Descriptifs de filière (maquettes) versionnés
- **EX-PE10** Un **descriptif** est un objet nommé et versionné (par exemple « Médecine — Nouveau 2026 », « Médecine — Ancien ») qui contient ses lignes : année, semestre du cursus, semestre budgétaire, code, module, élément, indicateur « module de stage », heures par **nature de séance** (CM, APP, TD, TP, Atelier, Stage, Évaluation… avec un catalogue paramétrable), et les crédits.
- **EX-PE11** Chaque **promotion** est rattachée à un descriptif (par exemple Médecine N1 à N3 sur le « Nouveau », N4 à N7 sur l'« Ancien »). C'est ce qui gère les promotions qui se chevauchent pendant une réforme.
- **EX-PE12** **Comparateur de descriptifs** : coût et volumes de l'ancien et du nouveau descriptif, à effectifs identiques.
- **EX-PE13** Le descriptif s'importe depuis l'onglet Excel prévu à cet effet (`03_Maquettes` ou `MAQUETTE` dans les fichiers de référence).

### 10.3 Paramètres communs
- **EX-PE20** **Natures de séance** : pour chacune, le mode de constitution des groupes (`PROMOTION_ENTIERE` | `PAR_TAILLE`), la taille maximale de groupe, le nombre d'enseignants par groupe (par filière, par exemple APP Dentaire = 2), le seuil d'ouverture d'un groupe supplémentaire, et la capacité d'amphithéâtre (0 = un seul groupe).
- **EX-PE21** **Stages** : valorisés en heures ou en **séances** (taux par séance et par groupe, séances par semaine, heures par semaine pour la conversion, clé S1/S2 des stages annuels, taille maximale des groupes de stage) ; stages d'initiation valorisés en séances ou en heures.
- **EX-PE22** **Surveillance des examens** : nombre d'étudiants par surveillant, taux horaire.
- **EX-PE23** **Retenue à la source** sur les honoraires : taux (30 % par défaut), méthode `MAJORATION` (retenue = net × taux, convention du fichier Santé) ou `BRUT` (coût = net ÷ (1 − taux), soit retenue = net × taux ÷ (1 − taux), convention du fichier Architecture), décision du propriétaire du 04/12/2026, application ou non aux stages, autres charges sur honoraires (%).
- **EX-PE24** **Calendrier d'enseignement** (EX-PE60).
- **EX-PE25** **Chiffre d'affaires** : frais de scolarité annuels par étudiant (par filière et par niveau, si besoin) × effectif ; marge = chiffre d'affaires − coût.
- **EX-PE26** **Enseignants permanents** : soit par filière (masse salariale annuelle chargée, part imputée à l'enseignement, nombre d'ETP, service statutaire, méthode « coût horaire »), soit nominativement (§10.5). Ajouter une option « inclure le coût des permanents dans le coût complet ».

### 10.4 Méthode statistique (modèle Santé)
- **EX-PE30** **Grille des taux horaires vacataires** : grade × rattachement × nature (CM, TD, TP…), avec la valeur « Non autorisé » possible, et un **poids par filière** pour calculer le taux retenu.
- **EX-PE31** Mode de taux par filière : `MOYENNE` (pondérée par les poids), `MAXIMUM`, `HAUT`/`BAS`, ou `PERSONNALISÉ`.
- **EX-PE32** Part des heures assurées par des vacataires (par exemple 40 %), avec un **plafond interne** et une alerte en cas de dépassement.
- **EX-PE33** Calcul : heures du descriptif par promotion et par semestre, × nombre de groupes par nature (selon l'effectif et les tailles), × enseignants par groupe → heures à dispenser ; ventilation entre permanents et vacataires ; valorisation des vacations au taux retenu ; stages, surveillance et retenue à la source ; coût variable total, coût par étudiant, coût moyen de l'heure, heures par étudiant (tous les indicateurs de l'onglet `06_Synthèse`).

### 10.5 Méthode nominative (modèle Architecture)
- **EX-PE40** **Référentiel des enseignants** : code (les noms sont masquables), statut (`PERMANENT`, `SEMI_PERMANENT`, `VACATAIRE`, `NON_IMPUTE`), mode de rémunération (`MENSUELLE` | `HORAIRE` | `NON_IMPUTEE`), salaire mensuel net, taux horaire net, jours par semaine, grade, date d'entrée en service.
- **EX-PE41** **Affectations** : une ligne par élément × intervenant × plage de groupes (groupe de début et groupe de fin, 99 = tous les groupes restants) ; un intervenant « À pourvoir » est valorisé au taux vacataire par défaut.
- **EX-PE42** **Permanents** : service contractuel = jours par semaine × heures par jour × semaines par mois × mois de service (au prorata de la date d'entrée) ; coût annuel = salaire × nombre de mois × (1 + taux de charges) ; coût horaire complet = coût annuel ÷ heures contractuelles ; **taux de charge** = heures budgétées ÷ heures contractuelles ; alertes de **sous-service** (sous le seuil, par exemple 90 %) et d'**heures complémentaires** (au-dessus de 100 %, valorisées au taux des heures complémentaires).
- **EX-PE43** Deux lectures du coût, comme dans le fichier de référence : **coût complet décaissé** (permanents au salaire annuel, avec la quote-part paramétrable) et **coût pédagogique valorisé** (permanents au coût horaire).
- **EX-PE44** Cible de part des permanents dans les heures (par exemple 60 %), avec l'écart à la cible.
- **EX-PE45** Synthèses par enseignant (permanents : contractuel, budgété, réalisé et écart ; vacataires : heures par promotion, montant, part du coût), comme dans les onglets `PERMANENTS` et `VACATAIRES`.

### 10.6 Scénarios
- **EX-PE50** Un scénario = une base + un ensemble de **surcharges d'hypothèses** : variation des effectifs (par filière ou par promotion), tailles de groupe, grille des taux, mode de taux, part de vacataires, remplacement de vacataires par des semi-permanents à un taux donné (300 ou 350 MAD de l'heure dans la référence), frais de scolarité, retenue à la source…
- **EX-PE51** Les scénarios s'affichent côte à côte (Bas, Central, Haut et personnalisés), avec les écarts à la base et un graphe en cascade des effets par hypothèse.

### 10.7 Calendrier mensuel
- **EX-PE60** Calendrier par entité (et surchargeable par filière) : mois de l'année universitaire (octobre à septembre par défaut, paramétrable), semaines effectives d'enseignement par mois, parité de semestre (impair : S1, S3… ; pair : S2, S4…), mois d'imputation des stages. Les heures et les coûts sont ventilés par mois selon les semaines effectives du semestre concerné. Une filière sans calendrier détaillé reçoit le calendrier par défaut de son entité.

### 10.8 Saisie, import et export
- **EX-PE70** Import des **onglets de saisie** uniquement. Pour le fichier Santé : `01_Paramètres`, `02_Hypothèses`, `03_Maquettes`, `04_Effectifs`. Pour le fichier Architecture : `PARAMETRES` (y compris le référentiel des enseignants et le calendrier) et `MAQUETTE`. L'application **recalcule** tout, puis effectue un **contrôle de concordance** avec les totaux calculés par Excel et présents dans le fichier (tolérance : 1 MAD et 0,1 h), et affiche le résultat.
- **EX-PE71** Après l'import, toutes les hypothèses se modifient dans l'application, avec un journal d'audit.
- **EX-PE72** **Export Excel** dans une structure proche des fichiers de référence (paramètres, descriptifs, effectifs, volumes, valeur, synthèse), avec des valeurs (pas de formules en version 1).

### 10.9 Passerelle vers le budget complet (option)
- **EX-PE80** Correspondance entre les catégories pédagogiques et les postes du budget complet (par exemple vacations → « Honoraires vacataires », retenue à la source → « Impôts et taxes » ou « Honoraires », selon le paramétrage, salaires des permanents → « Rémunérations du personnel enseignant », chiffre d'affaires de scolarité → « Frais de scolarité »).
- **EX-PE81** Publication : le budget pédagogique valorisé et mensualisé crée ou remplace un lot d'import dans la version cible du fichier `Budget complet` (entité et BU choisies). L'opération est tracée et réversible.

---

## 11. Bibliothèque de KPI et recherche des meilleures pratiques

- **EX-K01** Bibliothèque **intégrée et hors connexion** de KPI par secteur. Chaque fiche contient : code, libellé fr et en, secteur, famille, **formule** (dans un langage d'expressions sûr, défini dans ARCHITECTURE.md §5.4, portant sur les postes, les familles et les inducteurs), unité, sens favorable, interprétation, seuils indicatifs (facultatifs), **référence méthodologique** (source publique citée : normes de reporting, guides sectoriels, publications de cabinets ; jamais un texte recopié).
- **EX-K02** Contenu minimal de la version 1 (Claude Code rédige les définitions ; le propriétaire valide) :
  - **Transversaux** (tous les secteurs) : croissance du chiffre d'affaires, marge brute, EBITDA et marge d'EBITDA, résultat d'exploitation, charges de personnel / chiffre d'affaires, charges externes / chiffre d'affaires, frais de structure / chiffre d'affaires, taux de couverture des charges, point mort, écart budgétaire global, taux d'exécution budgétaire, précision des prévisions (écart d'atterrissage), délai de recouvrement (si les données existent).
  - **Enseignement supérieur** : chiffre d'affaires par étudiant, coût complet par étudiant, coût pédagogique par étudiant, coût par heure dispensée, heures par étudiant, ratio étudiants par enseignant (ETP), part des heures assurées par des permanents, part des vacations dans le coût pédagogique, taux de remplissage des promotions (effectif ÷ capacité), taux de rétention et de réussite (si un inducteur existe), marge par filière, taux de recouvrement des frais de scolarité.
  - **Santé et cliniques** : taux d'occupation des lits, durée moyenne de séjour, chiffre d'affaires par lit, chiffre d'affaires par journée, coût par journée d'hospitalisation, chiffre d'affaires par consultation et par acte, consommables médicaux / chiffre d'affaires, charges de personnel soignant / chiffre d'affaires, ETP par lit, taux de rotation des lits, part des tiers payants (si disponible).
  - **Services, commerce, industrie, immobilier** : au moins 6 KPI chacun.
- **EX-K03** On peut créer des KPI personnalisés (avec l'éditeur de formules, une validation de la syntaxe et un aperçu de la valeur), et ajouter des cibles et des références par entité.
- **EX-K04** **Recherche des meilleures pratiques (sur autorisation)** : un bouton « Rechercher les meilleures pratiques » affiche une fenêtre de consentement (« Votre navigateur va s'ouvrir sur des recherches web. Aucune donnée de Consolida n'est transmise. »), puis ouvre le **navigateur système** sur des recherches déjà préparées (secteur + « KPI » + « reporting » + « Big Four », en français et en anglais). L'utilisateur revient avec un **fichier de KPI** (format JSON documenté, téléchargeable vierge depuis l'application), que l'application importe après validation et contrôle des formules.
- **EX-K05** Prévoir (hors version 1) le branchement d'une IA locale gratuite (Ollama), désactivé par défaut.

---

## 12. Partage en lecture seule

- **EX-S01** Choix de ce qui est partagé : une page du tableau de bord, une vue enregistrée, une rubrique, ou un ensemble de pages ; et le périmètre (par exemple une seule entité).
- **EX-S02** **Trois canaux** :
  1. **Réseau local (Wi-Fi)** : le serveur embarqué démarre ; un QR code et une URL s'affichent ; le téléphone ou un autre PC du même réseau consulte.
  2. **À distance par tunnel gratuit** (désactivé par défaut ; il faut l'activer explicitement et accepter un avertissement) : un tunnel Cloudflare rapide expose **uniquement** le serveur de partage, avec une URL HTTPS publique et temporaire.
  3. **Export figé** : un fichier HTML autonome et chiffré (ouvrable hors ligne par n'importe quel navigateur, déchiffré avec le code) ou un PDF.
- **EX-S03** Quel que soit le canal : un **instantané figé** (pas d'accès à la base), **chiffré**, en **lecture seule** ; protection par un **code PIN** (6 chiffres ou plus) ; **expiration** (1 h, 24 h, 7 jours ou une date précise) ; **révocation** immédiate ; journal des accès (date, adresse IP, réussite ou échec du PIN) ; noms des enseignants remplacés par des codes par défaut.
- **EX-S04** Le visualiseur de partage est adapté au mobile (DESIGN.md §8) et applique la même charte.
- **EX-S05** Limites affichées à l'utilisateur : le tunnel rapide de Cloudflare est gratuit mais sans garantie de service ; le PC doit rester allumé avec l'application ouverte pour les canaux 1 et 2.

---

## 13. Sécurité, rôles et traçabilité

### 13.1 Matrice des rôles
| Action | Administrateur groupe | Contrôleur groupe | Contrôleur d'entité | Direction | Auditeur |
|---|---|---|---|---|---|
| Paramétrage de la structure, du plan de postes et des règles | ✅ | ✅ (sauf utilisateurs) | ❌ | ❌ | ❌ |
| Gestion des utilisateurs et des rôles | ✅ | ❌ | ❌ | ❌ | ❌ |
| Import et modification des données | ✅ | ✅ | ✅ sur son périmètre | ❌ | ❌ |
| Soumettre une version | ✅ | ✅ | ✅ sur son périmètre | ❌ | ❌ |
| Valider une version | ✅ | ✅ | ❌ | ❌ | ❌ |
| Verrouiller ou déverrouiller | ✅ | ❌ | ❌ | ❌ | ❌ |
| Voir les tableaux de bord | ✅ | ✅ | son périmètre | périmètre attribué | ✅ |
| Commenter | ✅ | ✅ | son périmètre | ✅ (lecture et réponse) | ❌ |
| Voir les salaires et les taux individuels | ✅ | ✅ | ❌ | ❌ | ❌ |
| Partager ou exporter | ✅ | ✅ | son périmètre | ❌ (option) | ❌ |
| Consulter le journal d'audit | ✅ | ✅ | ❌ | ❌ | ✅ |

- **EX-SEC01** Chaque utilisateur a un **périmètre** (entités et BU) en plus de son rôle.
- **EX-SEC02** Journal d'audit infalsifiable (chaîné par hachage) : connexions, imports, modifications (valeur avant et après), changements de statut, exports, partages, changements de paramétrage. Il est filtrable et exportable.
- **EX-SEC03** Verrouillage automatique après inactivité (10 minutes par défaut) ; changement de mot de passe ; réinitialisation du mot de passe d'un utilisateur par l'administrateur ; accès de secours par la clé de récupération.

### 13.2 Sauvegardes
- **EX-B01** Sauvegarde automatique chiffrée **toutes les 3 minutes, seulement s'il y a eu une modification**, et à la fermeture.
- **EX-B02** Rotation : toutes les sauvegardes de la dernière heure, 1 par heure sur 24 heures, 1 par jour sur 30 jours, 1 par mois sur 12 mois.
- **EX-B03** Sauvegardes manuelles **nommées** (par exemple « Avant présentation au COMEX »), jamais supprimées automatiquement.
- **EX-B04** Dossier de sauvegarde au choix (disque externe, clé USB…), avec une alerte s'il est indisponible. Restauration depuis l'interface, avec un aperçu de la date, de la taille et de l'auteur.

---

## 14. Exports

- **EX-E01** **PDF** : A4 paysage, style rapport de cabinet ; page de garde (logo, titre, périmètre, version, date), sommaire, pages de tableau de bord, notes et commentaires, mentions de source sous chaque visuel, pagination.
- **EX-E02** **PowerPoint (.pptx)** : une diapositive par page ou par vue, avec un **titre qui énonce le message**, des **graphes natifs et modifiables** et des tableaux natifs, aux couleurs du holding.
- **EX-E03** **Excel (.xlsx)** : données et tableaux structurés (un onglet par vue), formats de nombre, figeage des volets, filtres ; neutralisation des injections de formules.
- **EX-E04** Les exports respectent les droits (pas de salaires pour un rôle non autorisé) et le masquage des noms.

---

## 15. Exigences non fonctionnelles

- **EX-NF01** Plateformes : Windows 10 et 11 (x64), macOS 12 et plus (Intel et Apple Silicon), Linux (AppImage, .deb).
- **EX-NF02** Performances : jusqu'à **50 entités, 500 BU, 10 ans et 1 million de faits**. Affichage d'une page de tableau de bord en **moins de 2 secondes** ; import de 100 000 lignes en moins de 30 secondes ; démarrage en moins de 3 secondes.
- **EX-NF03** Langues : français et anglais en version 1 ; structure prête pour l'arabe (de droite à gauche, propriétés CSS logiques).
- **EX-NF04** Accessibilité : WCAG 2.1 AA.
- **EX-NF05** Hors ligne : 100 % des fonctions marchent sans Internet, sauf le tunnel et la recherche web.
- **EX-NF06** Gratuité : aucun coût d'usage, ni pour le développement, ni pour l'exécution.

## 16. Hors périmètre de la version 1 (prévu plus tard)
Import depuis un PDF ou par OCR · méthodes de consolidation proportionnelle et de mise en équivalence · IA locale (Ollama) · interface en arabe · mise à jour automatique (impossible avec un dépôt privé) · signature des binaires · édition collaborative simultanée.
