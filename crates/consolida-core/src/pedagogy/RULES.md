# Moteur pédagogique : règles retrouvées dans les fichiers Excel de référence

> Phase 5, étape 1 (v0.6.0). Ce document est la **rétro-analyse** des formules des deux fichiers de
> `fixtures/pedagogique/`. Il est rédigé **avant tout code du moteur**, comme l'exigent `docs/PLAN.md` et
> `docs/ARCHITECTURE.md` §5.5. Les formules Excel font foi (CLAUDE.md §3). Chaque règle porte sa cellule
> d'origine (`onglet!cellule`, ligne 40 = première ligne du bloc concerné) et un exemple chiffré, tiré des
> valeurs mises en cache dans le fichier.
>
> **Vérification.** Les deux classeurs ont été réimplémentés indépendamment à partir des **seuls onglets de
> saisie**. Le résultat a été comparé à `expected_results.json` et aux valeurs mises en cache :
> **0 écart** (à 10⁻⁶ près) sur les 48 valeurs « indicateurs × filières » de Santé, ses 15 promotions, les
> 36 valeurs du `DASHBOARD` Architecture et les 4 colonnes de `COÛT PÉDAGOGIQUE` (actuel à parts égales,
> actuel au prorata, scénarios 300 et 350 MAD/h). Les points à trancher par le propriétaire sont regroupés
> au §4.

Sommaire : 1. [Méthode statistique (Santé)](#1-méthode-statistique-fichier-santé) ·
2. [Méthode nominative (Architecture)](#2-méthode-nominative-fichier-architecture) ·
3. [Règles transverses pour le code](#3-règles-transverses-pour-le-code) ·
4. [Points tranchés](#4-points-tranchés-par-le-propriétaire-04122026)

---

## 1. Méthode statistique (fichier Santé)

Fichier : `Budget_Pedagogique_PoleSante_ANONYMISE.xlsx`. Onglets de saisie : `01_Paramètres`,
`02_Hypothèses`, `03_Maquettes`, `04_Effectifs`. Calcul : `05_Moteur` (bloc A = heures par promotion et
semestre, bloc B = un scénario × promotion × semestre), restitution : `06_Synthèse`, `07_Tableau_de_bord`,
`08_Coût_pédagogique`.

### 1.1 Paramètres utilisés (valeurs du scénario Central)

| Nom Excel | Cellule | Rôle | Valeur |
|---|---|---|---|
| `tTD`, `tTP`, `tAPP` | `02_Hypothèses` | taille maximale d'un groupe de TD, TP, APP | 60, 40, 40 |
| `eAPPMed`, `eAPPDen`, `eAPPPha` | `02_Hypothèses` | enseignants par groupe d'APP, par filière | 1, 2, 1 |
| `tSTG` | `02_Hypothèses` | taille d'un groupe de stage | 10 |
| `tSV` | `02_Hypothèses` | étudiants par surveillant | 20 |
| `pAmphi` | `02_Hypothèses` | capacité d'amphithéâtre (0 = un seul groupe de CM) | 0 |
| `pSeuil` | `02_Hypothèses` | reste d'étudiants qui ouvre un groupe supplémentaire | 1 |
| `pVac` (`csPV`) | `02_Hypothèses` | part des heures d'enseignement assurée par des vacataires | 40 % |
| `pTauxSeance` | `02_Hypothèses` | taux d'une séance de stage, par groupe | 1 000 MAD |
| `pJours` | `02_Hypothèses` | séances de stage par semaine | 5 |
| `HSem` | `02_Hypothèses` | heures par semaine (conversion stage heures ↔ semaines) | 20 |
| `pCleS1` | `02_Hypothèses` | part du semestre S1 pour les modules « S1+S2 » | 50 % |
| `pTauxSurv` | `02_Hypothèses` | taux horaire de surveillance | 0 |
| `pRAS` (`csRAS`), `pRASMeth`, `pRASStage` | `02_Hypothèses` | retenue à la source : taux, méthode, application aux stages | 30 %, « Majoration », Oui |
| `pCharges` | `02_Hypothèses` | autres charges sur honoraires | 0 |
| `pInitMode` | `01_Paramètres!C7` | stages d'initiation valorisés en « Séances » ou en « Heures » | Séances |
| `permInclus`, `permMeth` | `01_Paramètres!C20:C21` | coût des permanents inclus, méthode | Oui, « Coût horaire » |
| `permMasse`, `permPart`, `permTaux` | `01_Paramètres!C25:E27` | masse salariale, part, coût horaire par filière | 0, 100 %, 0 |
| `csEff`, `csMed`/`csDen`/`csPha`, `csTx`, `csMode`, `csStg`, `csTaille` | `02_Hypothèses!D66:L66` | surcharges du scénario | toutes à 0, mode « Moyenne » |

### 1.2 Grille des taux vacataires — `02_Hypothèses!C58:H60`

**R-S01 Taux moyen.** Pour une filière *f* et un type *t* ∈ {CM, TD, TP} :
`taux_moy(f,t) = Σ taux(g,t) × poids(g,f) ÷ Σ [taux(g,t) est un nombre] × poids(g,f)`, sur les grades
*g* des lignes 37 à 54. La valeur « Non autorisé » est du texte : elle est exclue du numérateur **et** du
dénominateur (`SUMPRODUCT(ISNUMBER(…))`).
*Exemple* : CM Médecine = (1000 + 500 + 700 + 500 + 700 + 400 + 600) ÷ 7 = **628,57 MAD/h** ; le grade
« Médecin généraliste » (Non autorisé en CM) ne compte pas.

**R-S02 Taux maximum.** `taux_max(f,t) = MAXIFS(taux(·,t), poids(·,f) > 0)`.
*Exemple* : TD Pharmacie = **600** (alors que le taux moyen est 443,75).

**R-S03 APP au taux TP.** L'APP n'a pas de colonne propre : il est payé au taux TP (`05_Moteur!AW40`).

**R-S04 Taux retenu.** `05_Moteur!AS40:AU40` = (`taux_max` si le mode du scénario est « Maximum », sinon
`taux_moy`) × (1 + `csTx`). Les modes « Haut » et « Personnalisé » de la liste ne sont **pas** câblés dans
la formule : tout ce qui n'est pas « Maximum » prend le taux moyen.

### 1.3 Heures du descriptif par promotion et semestre — bloc A, `05_Moteur!E6:L35`

**R-S05 Sélection.** Pour la promotion (filière, maquette, année) et le semestre budgétaire *s* ∈ {S1, S2} :
`h(nature) = Σ lignes du semestre s + clé(s) × Σ lignes « S1+S2 »`, avec `clé(S1) = pCleS1` et
`clé(S2) = 1 − pCleS1`. Natures : CM, APP, TD, TP, Éval (colonnes J, K, L, M, O de `03_Maquettes`).

**R-S06 Stages.** Mêmes sommes, filtrées sur la nature du stage (`03_Maquettes!R`) :
heures de stage = colonne N si la nature est « Heures » (`J6`) ; semaines « Programme » (`K6`) et semaines
« Initiation » (`L6`) = colonne Q. Dans `03_Maquettes`, `N = Q × HSem` pour les stages exprimés en semaines,
mais seul le cas « Heures » est lu en heures par le moteur.
*Exemple* : Dentaire N4 (ancienne maquette) = 150 h de stage « Heures » par semestre.

**R-S07 Heures fractionnaires.** Les modules M79 et M80 (Médecine, Ancien) ont des heures non entières
(CM 53,7082066869301 h, TD 3,62462006079027 h…). Elles expliquent les 14 553,319 h de Médecine. Voir §4.3.

### 1.4 Effectif et groupes — bloc B, `05_Moteur!L40:AF40`

**R-S07b Effectif.** `L = MAX(0, ARRONDI(effectif_base × (1 + csEff) × (1 + curseur_filière); 0))`
(`csMed`, `csDen` ou `csPha` selon la filière). Arrondi Excel = demi vers le haut, loin de zéro.

**R-S08 Groupes de CM** (`AA40`) : 0 si `L = 0` ; 1 si `pAmphi = 0` ; sinon `⌈L ÷ pAmphi⌉`.

**R-S09 Groupes par taille** (`AB40:AE40` pour APP, TD, TP, stage) :
`taille = MAX(1, ARRONDI(t × (1 + csTaille); 0))` puis
`groupes = 0 si L = 0, sinon MAX(1, ENT(L ÷ taille) + [MOD(L; taille) ≥ pSeuil])`.
*Exemple* : 200 étudiants → APP 5, TD 4, TP 5, stage 20.

**R-S10 Groupes de surveillance** (`AF40`) : même formule avec `tSV`, **sans** la surcharge `csTaille`.
*Exemple* : 200 ÷ 20 = **10**.

### 1.5 Heures à dispenser — `05_Moteur!AG40:AR40`

| Règle | Cellule | Formule | Exemple Médecine N1, S1 |
|---|---|---|---|
| R-S11 CM | `AG` | h_CM × groupes CM | 228 × 1 = 228 |
| R-S12 APP | `AH` | h_APP × groupes APP × enseignants APP de la filière | 19 × 5 × 1 = 95 |
| R-S13 TD, TP | `AI`, `AJ` | h × groupes | 14 × 4 = 56 ; 10 × 5 = 50 |
| R-S14 Enseignement | `AK` | AG + AH + AI + AJ | **429 h** |
| R-S15 Surveillance | `AL` | h_Éval × groupes de surveillance | 7 × 10 = **70 h** |
| R-S16 Stage en heures | `AM` | h_stage × groupes de stage | (Dentaire N4 : 150 × 20 = 3 000 h) |
| R-S17 Séances programme | `AN` | semaines programme × pJours × groupes de stage | (Médecine N3 : 11 × 5 × 20 = 1 100) |
| R-S18 Séances initiation | `AO` | semaines initiation × pJours × groupes de stage | (Dentaire N1 S2 : 1 × 5 × 20 = 100) |
| R-S19 Stage heures → séances | `AP` | AM ÷ HSem × pJours | (Dentaire N4 : 3 000 ÷ 20 × 5 = 750) |
| R-S20 Vacataires | `AQ` | AK × part vacataires | 429 × 40 % = **171,6 h** |
| R-S21 Permanents | `AR` | AK − AQ | **257,4 h** |

La surveillance n'entre **pas** dans les heures d'enseignement ni dans la répartition vacataires / permanents.

### 1.6 Coûts — `05_Moteur!AV40:BK40`

| Règle | Cellule | Formule | Exemple Médecine N1, S1 |
|---|---|---|---|
| R-S22 Vacations | `AV:AY` | heures × part vacataires × taux (CM, APP au taux TP, TD, TP) | 57 325,71 + 18 762,50 + 11 060,00 + 9 875,00 |
| R-S23 Total vacations | `AZ` | AV + AW + AX + AY | **97 023,21** |
| R-S24 Stages en heures | `BA` | AP × pTauxSeance × (1 + csStg) | 0 |
| R-S25 Stages programme | `BB` | AN × pTauxSeance × (1 + csStg) | 0 |
| R-S26 Stages d'initiation | `BC` | (si `pInitMode` = « Heures » : sem. initiation × HSem × groupes × pTauxSeance ; sinon AO × pTauxSeance) × (1 + csStg) | 0 |
| R-S27 Total stages | `BD` | BA + BB + BC | 0 |
| R-S28 Surveillance | `BE` | AL × pTauxSurv | 0 |
| R-S29 Coût hors retenue | `BF` | AZ + BD + BE | 97 023,21 |
| R-S30 Retenue à la source | `BG` | (AZ + BE + [pRASStage = Oui] × BD) × facteur | 97 023,21 × 0,30 = **29 106,96** |
| R-S31 Facteur de retenue | `R40` | « Brut » → taux ÷ (1 − taux) ; sinon (« Majoration ») → taux | 0,30 |
| R-S32 Autres charges | `BH` | BF × pCharges | 0 |
| R-S33 Coût variable | `BI` | BF + BG + BH | **126 130,18** ✔ (`expected_results.json`) |
| R-S34 Permanents | `BJ` | si inclus : « Masse salariale » → masse × part × AR ÷ Σ AR de la filière ; sinon AR × coût horaire de la filière ; sinon 0 | 0 |
| R-S35 Coût complet | `BK` | BI + BJ | 126 130,18 |

La retenue s'applique aux vacations, à la surveillance et (option) aux stages, **jamais** aux autres charges.

### 1.7 Synthèse — `06_Synthèse`, `08_Coût_pédagogique`

**R-S36 Agrégats.** Chaque indicateur est un `SUMIFS` du bloc B sur le scénario actif, la filière (ou « * »)
et, pour l'effectif, le seul semestre S1 (pour ne pas compter deux fois les étudiants).

**R-S37 Ratios** (`06_Synthèse!D24:G30`) :
- coût variable par étudiant = coût variable ÷ effectif ;
- coût moyen de l'heure = coût des vacations ÷ heures d'enseignement (permanents compris) ;
- heures par étudiant = heures d'enseignement ÷ effectif ;
- part des vacataires = heures vacataires ÷ heures d'enseignement ;
- poids des stages = coût des stages ÷ coût hors retenue ;
- poids de la retenue = retenue ÷ coût variable total.

*Exemple Pôle Santé* : 30 677 365,35 ÷ 3 000 = **10 225,79 MAD** par étudiant ; 4 897 973,35 ÷ 23 468,32 =
**208,71 MAD/h**.

**R-S38 Décompositions.**
- Par nature (`06_Synthèse!B34:F44`) : volumes = Σ AG, AH, AI, AJ, AN, AO, AP, AL ; coûts = Σ AV, AW, AX, AY,
  BB, BC, BA, BE.
- Par promotion (`B48:L63`) : coût S1, coût S2, année et retenue.
- Par maquette (`B67:G68`) et par niveau (`08_Coût_pédagogique!B33:K40`).

*Exemple* : APP = 14 180 h et 2 791 750 MAD ; Médecine N1 = 126 130,18 (S1) + 523 598,68 (S2) = 649 728,86.

**Totaux de contrôle (Pôle Santé, Central).**
- Effectif 3 000 ; heures d'enseignement 23 468,32 h ; surveillance 2 955,53 h.
- Séances de stage 18 700, dont programme 15 400, initiation 1 800 et heures converties 1 500.
- Vacations 4 897 973,35 ; stages 18 700 000 ; retenue 7 079 392,00.
- **Coût variable total 30 677 365,35 MAD.**

---

## 2. Méthode nominative (fichier Architecture)

Fichier : `Budget_Pedagogique_PoleArchitecture_ANONYMISE.xlsx`. Saisie : `PARAMETRES`, `MAQUETTE`.
Calcul : `GROUPES`, `VOLUME` (une ligne par ligne de maquette), `VALEUR`, `PERMANENTS`, `VACATAIRES`.
Restitution : `DASHBOARD`, `COÛT PÉDAGOGIQUE`.

### 2.1 Paramètres utilisés

| Nom Excel | Cellule | Rôle | Valeur |
|---|---|---|---|
| `Nb_Mois_Remu` | `PARAMETRES!C7` | mois de salaire des permanents | 12 |
| `Taux_Charges` | `C8` | charges patronales | 0 |
| `Heures_par_Jour`, `Semaines_par_Mois` | `C9`, `C10` | service contractuel | 8 h, 4 semaines |
| `Jours_Temps_Plein` | `C11` | jours d'un ETP | 5 |
| `Nb_Mois_Service` | `C12` | mois de service à partir d'octobre | 11 |
| `Taux_Vac_Defaut` | `C13` | taux vacataire par défaut (À POURVOIR, inconnu) | 250 MAD/h net |
| `Taux_HC` | `C14` | heures complémentaires | 250 MAD/h net |
| `Seuil_Sous_Service`, `Seuil_HC` | `C15`, `C16` | seuils du taux de charge | 90 %, 100 % |
| `Cible_Part_Perm` | `C17` | cible de part des permanents (heures) | 60 % |
| `Semestres_par_an` | `C18` | semestres par année d'études | 2 |
| `NI_Comme_Permanent` | `C19` | heures « Non imputé » comptées comme permanents | Oui |
| Promotions | `B22:E26` | année, libellé, active, effectif | 1re et 2e année actives, 30 + 30 |
| Natures | `B31:D34` | mode de groupe, taille | CM et Stage : promotion entière ; TD et Atelier : par taille 30 |
| `Part_Sal_Impair` | `C36` | quote-part des salaires du semestre impair | 50 % |
| Calendrier | `C41:N45` | semaines par mois, parité, poids des stages | 4-4-4-3 (impair), 3-4-4-4 (pair), stages en mai |
| Référentiel | `B51:M80` | enseignant, statut, mode, salaire, taux, jours, début | 4 permanents à 16 000 MAD, 7 vacataires à 300 MAD/h… |
| `Taux_RAS` | `C101` | retenue à la source supportée | 30 % |
| `Frais_Scolarite` | `C102` | frais annuels par étudiant | 80 000 MAD |
| `Taux_Scen1`, `Taux_Scen2` | `C103`, `C104` | scénarios « semi-permanents passés vacataires » | 300 et 350 MAD/h net |
| `RAS_Facteur` | `C105` | 1 ÷ (1 − Taux_RAS) | 1,428571 |

### 2.2 Calendrier — `PARAMETRES!C43:N45`

**R-N01 Clés mensuelles.** Pour la parité *p* ∈ {Impair, Pair} :
`clé(p, mois) = semaines(mois) ÷ Σ semaines des mois de parité p` si le mois est de parité *p*, sinon 0.
La ligne « Stage » est saisie directement (100 % en mai). *Exemple* : octobre = 4 ÷ 15 = **26,67 %** du
semestre impair ; janvier = 3 ÷ 15 = 20 %.

**R-N02 Mois.** Le premier mois est octobre de l'année de `Annee_Univ` (`C47 = DATE(an; 9 + index; 1)`).

### 2.3 Groupes — `GROUPES!F7:I11`

**R-N03** `groupes(année, nature) = 0` si la promotion est inactive ; 1 en « Promotion entière » ;
sinon `⌈effectif ÷ taille⌉`. Pas de seuil d'ouverture dans ce fichier (contrairement à Santé, R-S09).
*Exemple* : 30 étudiants, TD de 30 → **1 groupe**.

### 2.4 Volume — `VOLUME!A7:AL206` (une ligne par ligne de `MAQUETTE`)

| Règle | Cellule | Formule | Exemple L001 (M1 Atelier, 1re année, ENS-012, groupes 1 à 1, 96 h) |
|---|---|---|---|
| R-N04 Promotion active | `I` | 1 si l'année est active | 1 |
| R-N05 Groupes de la nature | `J` | `GROUPES` (année, nature) | 1 |
| R-N06 Groupes assurés | `K` | MAX(0, MIN(groupe fin; J) − groupe début + 1) ; 99 = jusqu'au dernier | 1 |
| R-N07 Heures à dispenser | `M` | heures maquette × K | **96 h** |
| R-N08 Heures permanents | `N` | M si statut = Permanent, ou Non imputé et `NI_Comme_Permanent` = Oui | 96 h |
| R-N09 Heures vacataires | `O` | M si statut = Vacataire | 0 |
| R-N10 Non imputé hors permanents | `P` | M si Non imputé et `NI_Comme_Permanent` ≠ Oui | 0 |
| R-N11 Clé de ventilation | `Q` | Stage si nature = Stage ; sinon Impair ou Pair selon le numéro du semestre | Impair |
| R-N12 Mois | `R:AC` | M × clé(Q, mois) | 25,6 / 25,6 / 25,6 / 19,2 |
| R-N13 Contrôle de couverture | `AD`, `AI` | sur la 1re ligne d'un élément : Σ K de l'élément − J | 0 |
| R-N14 Statut incohérent | `AJ` | statut maquette Permanent, mais référentiel ≠ Permanent (ou absent) | **1** |
| R-N15 Intervenant inconnu | `AK` | intervenant absent du référentiel | **1** |
| R-N16 Filtre du tableau de bord | `AL` | (promotion = filtre ou « Tous ») et (semestre = filtre ou « Tous ») | 1 |

*Exemple* : L004 (« À POURVOIR », groupes 4 à 99) n'assure **aucun** groupe, car il n'y a qu'un groupe
d'atelier → 0 h.

*Totaux* : 1 656 h à dispenser, dont 888 h permanents (directrice comprise) et 768 h vacataires ;
**55 lignes « intervenant inconnu »** et **31 « statut incohérent »** (voir §4.4).

### 2.5 Valeur — `VALEUR!J7:AA206`

**R-N17 Taux de valorisation** (`J7`), retenue incluse.
- Vacataire : (taux du référentiel s'il est > 0, sinon `Taux_Vac_Defaut`) × `RAS_Facteur`. Un intervenant
  inconnu du référentiel prend donc le taux par défaut.
- Permanent : coût horaire complet du `PERMANENTS` (R-N22), recherché par **nom** ; 0 si le nom n'y est
  pas.
- Non imputé : 0.

**R-N18 Coûts** : coût vacataires `K = I × J` si Vacataire ; coût permanents valorisé `L = I × J` si
Permanent ; total `M = K + L`. Les mois `O:Z` = heures du mois × J.

*Exemple* : L008 (CM 48 h, ENS-023, inconnu) → 48 × 250 ÷ 0,7 = **17 142,86 MAD**. Total vacataires :
768 h × 357,14 = **274 285,71 MAD**. Coût permanents valorisé : **0**, car aucun permanent de la maquette
(ENS-001, -002, -004, -012) ne figure au référentiel (ENS-006, -010, -018, -019).

### 2.6 Permanents — `PERMANENTS`

**R-N19 Liste.** Les permanents sont les lignes du référentiel au statut « Permanent », dans leur ordre
(`Ens_Rang`). Le « Non imputé » (directrice) n'y figure pas.

**R-N20 Coût annuel** (`G7`) : salaire mensuel × `Nb_Mois_Remu` × (1 + `Taux_Charges`) × `RAS_Facteur`.
*Exemple* : 16 000 × 12 ÷ 0,7 = **274 285,71 MAD**.

**R-N21 Heures contractuelles** (`C27:N27`), pour chaque mois d'index ≤ `Nb_Mois_Service` :
jours par semaine × `Heures_par_Jour` × `Semaines_par_Mois` × prorata ; prorata = part des jours du mois
postérieurs au début de service, bornée à [0 ; 1] ; début vide = 1er octobre.
*Exemple* : 2,5 × 8 × 4 = 80 h par mois × 11 = **880 h**.

**R-N22 Coût horaire complet** (`I7`) : coût annuel ÷ heures contractuelles. *Exemple* : 274 285,71 ÷ 880 =
**311,69 MAD/h**.

**R-N23 Heures d'enseignement budgétées** (`C48:N48`, `J7`) = Σ des heures mensuelles du `VOLUME` pour cet
intervenant au statut Permanent (0 ici, voir R-N18).

**R-N24 Indicateurs de service** (`K7:X7`).
- Heures hors enseignement = contractuel − budgété ; part de l'enseignement = budgété ÷ contractuel.
- Réalisé (blocs E et F, saisis chaque mois) ; contractuel des mois saisis ; taux de charge = réalisé ÷
  contractuel des mois saisis.
- Statut : « Non saisi » | « Sous-service » (< 90 %) | « Heures complémentaires » (> 100 %) | « Conforme ».
- Valeur des heures hors enseignement : `U = MAX(0; K) × I`.
- Heures complémentaires budgétées : `V = MAX(0; J − H) × Taux_HC × RAS_Facteur`.
- Côté réalisé : `W = MAX(0; Q) × I` et `X = MAX(0; O − P) × Taux_HC × RAS_Facteur`.

*Total* : 4 permanents, 3 168 h contractuelles, U = **1 097 142,86 MAD** (= les salaires, puisque rien
n'est affecté), V = 0.

### 2.7 Vacataires — `VACATAIRES`

**R-N25** Une ligne par vacataire du référentiel (`Ens_RangVac`) : taux net (référentiel ou défaut), heures
par promotion (`VOLUME`, statut Vacataire), montant = Σ coût vacataires de l'intervenant, part du coût,
part des heures, retenue = montant × `Taux_RAS`. Les intervenants inconnus du référentiel n'y figurent
pas : le total de cet onglet peut donc être inférieur au coût vacataires du `DASHBOARD`.

### 2.8 Tableau de bord — `DASHBOARD` (filtres « Tous / Tous »)

**R-N26 Coût complet décaissé** (`G12:G31`).
- Heures, heures permanents, vacataires et directrice : `SUMIFS` du `VOLUME` filtré.
- Quote-part des salaires `G17` : 1 sans filtre. Avec un filtre de promotion seul : 1 ÷ nombre de
  promotions actives. Avec un filtre de semestre : `Part_Sal_Impair` (impair) ou `1 − Part_Sal_Impair`
  (pair), divisé par le nombre de promotions actives, et 0 si le semestre n'appartient pas à la promotion
  filtrée.
- Salaires quote-part `G18 = (Σ coûts annuels + heures complémentaires budgétées) × quote-part`.
- Coût complet décaissé `G19 = coût vacataires + salaires quote-part`.
- Étudiants `G20` : effectif actif, celui de la promotion filtrée, ou celui de l'année du semestre filtré.
- Chiffre d'affaires `G28 = étudiants × frais` (÷ `Semestres_par_an` avec un filtre de semestre).
- Marge `G29 = CA − coût` ; taux de marge ; retenue incluse `G31 = coût × Taux_RAS`.

**R-N27 Coût pédagogique valorisé** (`N12:N31`) : coût vacataires + coût permanents valorisé (heures ×
coût horaire). Coût horaire moyen des permanents = coût permanents valorisé ÷ heures au statut Permanent.

**R-N28 Service** (`G53:G60`) : ETP = Σ jours ÷ `Jours_Temps_Plein` (9 ÷ 5 = 1,8) ; encadrement = effectif ÷
ETP (60 ÷ 1,8 = 33,3).

| Indicateur (Tous / Tous) | Décaissé | Valorisé |
|---|---|---|
| Heures à dispenser | 1 656 | 1 656 |
| Heures permanents / vacataires / directrice | 888 / 768 / 220 | idem |
| Coût vacataires | 274 285,71 | 274 285,71 |
| Salaires quote-part / permanents valorisés | 1 097 142,86 | 0 |
| **Coût** | **1 371 428,57** | **274 285,71** |
| Par étudiant / par heure | 22 857,14 / 828,16 | 4 571,43 / 165,63 |
| Part des permanents : heures / valeur | 53,6 % / 80 % | 53,6 % / 0 % |
| Écart à la cible (60 %) | −6,4 points | −6,4 points |
| Chiffre d'affaires / marge | 4 800 000 / 3 428 571,43 | 4 800 000 / 4 525 714,29 |

### 2.9 Coût par promotion et scénarios — `COÛT PÉDAGOGIQUE`

**R-N29 Coût net des semi-permanents** (`C18`) = Σ salaires × `Nb_Mois_Remu` × (1 + charges) + heures
complémentaires budgétées × (1 − `Taux_RAS`), soit 768 000 MAD **nets**. Deux répartitions entre promotions
actives :
- **à parts égales** (`C18:D18`) : 384 000 + 384 000 ;
- **au prorata des heures au statut Permanent de la maquette** (`F18:G18`) : 416 h et 252 h →
  478 275,45 + 289 724,55.

**R-N30 Scénarios** (`I18:N18`) : coût net des semi-permanents = heures au statut Permanent de la promotion
× taux du scénario. *Exemple* (scénario 1) : (416 + 252) × 300 = **200 400 MAD nets**.

**R-N31 Chaîne commune** à chaque colonne :
- coût net = semi-permanents + vacataires actuels nets (coût vacataires × (1 − `Taux_RAS`)) ;
- retenue = coût net × (`RAS_Facteur` − 1) ; coût complet = coût net + retenue ;
- puis marge = CA − coût, taux de marge et écarts.

| Colonne | Coût complet | Marge | Écart vs actuel au prorata |
|---|---|---|---|
| Actuel, parts égales | 1 371 428,57 (651 428,57 + 720 000) | 3 428 571,43 | — |
| Actuel, prorata | 1 371 428,57 (786 107,78 + 585 320,79) | 3 428 571,43 | — |
| **Scénario 300 MAD/h** | **560 571,43** (281 142,86 + 279 428,57) | 4 239 428,57 | −810 857,14 |
| Scénario 350 MAD/h | 608 285,71 (310 857,14 + 297 428,57) | 4 191 714,29 | −763 142,86 |

C'est le critère d'acceptation « vacataires remplacés par semi-permanents à 300 MAD/h » de la phase 5. Le
libellé du PLAN est inversé : le fichier fait passer les **semi-permanents** en **vacataires** à
300 MAD/h, ce que confirment l'onglet et l'hypothèse H12.

---

## 3. Règles transverses pour le code

1. **Arrondis Excel.** `ARRONDI` arrondit le demi loin de zéro (≠ arrondi bancaire) ; `ENT` = partie
   entière vers −∞ ; `ARRONDI.SUP` = plafond. Le moteur reproduit exactement ces trois fonctions.
2. **Calculs intermédiaires en `rust_decimal`.** Heures, taux et coûts sont calculés en décimal, sans
   arrondi intermédiaire. Seuls les montants finaux sont convertis en centimes, par la règle du plus grand
   reste quand une somme de parties doit égaler un total (mensualisation, répartition par promotion).
3. **Agrégation.** Les totaux par filière, nature, promotion et mois sont des sommes des lignes du moteur ;
   aucun total n'est recalculé par une autre formule. Cela garantit l'invariant 4 (Σ parts = total).
4. **Traçabilité (invariant 8).** Chaque ligne du moteur garde l'identifiant de la ligne de descriptif (et
   d'affectation en nominatif) et le numéro de ligne de l'onglet importé.
5. **Avertissements, jamais de silence.** Intervenant inconnu du référentiel, statut incohérent, groupes
   non couverts (R-N13), effectif nul, taux « Non autorisé » partout pour une nature : chacun produit un
   `EngineWarning`, sans changer le calcul (le comportement d'Excel est reproduit).
6. **Effectif compté une fois.** Dans les synthèses statistiques, l'effectif se lit sur S1 (R-S36).

---

## 4. Points tranchés par le propriétaire (04/12/2026)

| Point | Décision |
|---|---|
| 4.1 Étiquettes de `expected_results.json` | **Corrigées**, valeurs inchangées : la section Santé contient désormais `indicateurs`, `par_nature`, `par_promotion` et `par_maquette`. Le test vérifie les quatre. |
| 4.2 Retenue à la source | **Conventions des fichiers** : `MAJORATION` → retenue = net × taux ; `BRUT` → retenue = net × taux ÷ (1 − taux). L'interface affiche « net × taux » et « net ÷ (1 − taux) ». PRD EX-PE23 et ARCHITECTURE §5.5 corrigés. Le nominatif applique toujours `BRUT` (H11). |
| 4.3 Précision des heures | **Dix-millièmes d'heure (i64)** dans le module pédagogique ; exception à C5 inscrite dans CLAUDE.md. Montants en centimes, calculs intermédiaires en `rust_decimal`. |
| 4.4 Codes d'intervenants | **Confirmé** : reproduire Excel, signaler chaque intervenant inconnu ou incohérent par un avertissement à l'import, et proposer de le relier. |

Le détail de l'analyse qui a conduit à ces décisions suit.

### Analyse

### 4.1 `expected_results.json` : trois tableaux mal étiquetés

Les 25 indicateurs du tableau 1 de `06_Synthèse` sont justes. En revanche, les entrées « CM » à « Ancienne
maquette » proviennent des tableaux 2, 3 et 4 (par nature, par promotion, par maquette). Elles ont été
lues avec les en-têtes du tableau 1 (Médecine, Dentaire, Pharmacie, Pôle Santé).

*Exemples* :
- « CM » → `Dentaire = 1 457 887,56` est en réalité le **coût** du CM ; `Pharmacie = 0,0475` est sa part.
- « Médecine N1 » → `Dentaire = 889` correspond aux **heures** ; `Pharmacie = 300` aux séances de stage ;
  `Pôle Santé = 126 130,18` au **coût S1**, et non à l'année.

Les **valeurs** sont exactes (vérifiées) ; seuls les noms des colonnes sont faux.

### 4.2 Retenue à la source : la « Majoration » n'a pas le même sens dans le fichier et dans le PRD

- PRD EX-PE23 et ARCHITECTURE §5.5 : « `MAJORATION` → coût = net ÷ (1 − taux) ».
- Fichier Santé (`05_Moteur!R40`) : « Majoration » → retenue = net × taux (30 %, soit 23,1 % du coût
  total) ; « Brut » → retenue = net × taux ÷ (1 − taux).
- Fichier Architecture : toujours net ÷ (1 − taux) (`RAS_Facteur`), donc l'équivalent du « Brut » de Santé.

Avec la définition du PRD, le total Santé passerait de 30,68 à **33,71 M MAD** et ne concorderait plus.

### 4.3 Précision des heures : la règle C5 (centièmes d'heure) ne permet pas la concordance

Les heures fractionnaires de M79 et M80 (R-S07) changent le résultat selon la précision de stockage :

| Heures stockées en | Écart sur le coût variable Santé | Tolérance (1 MAD) |
|---|---|---|
| centièmes (règle C5) | −9,80 MAD | ✗ |
| millièmes | +1,73 MAD | ✗ |
| dix-millièmes | +0,01 MAD | ✔ |
| décimal exact | 0 | ✔ |

### 4.4 Codes d'intervenants différents entre `MAQUETTE` et le référentiel (déjà connu)

Comme l'indique `fixtures/README.md`, le moteur reproduit Excel. Conséquences : coût permanents valorisé =
0, et les 55 lignes « inconnues » sont valorisées comme si les permanents n'enseignaient pas. À l'import,
l'application affichera **55 avertissements** et proposera de relier chaque code. Aucune décision n'est
nécessaire ; à confirmer seulement.

### 4.5 Détails sans impact sur la concordance (pour information)

- L'hypothèse H1 (`PARAMETRES!B85`) parle de 50 et 20 étudiants, mais les paramètres saisis sont 30 et 30
  (effet de l'anonymisation). Le moteur suit les paramètres.
- Les modes de taux « Haut » et « Personnalisé » (Santé) existent dans les listes, mais aucune formule ne
  les utilise (R-S04). Ils seront implémentés selon le PRD (EX-PE31), sans effet sur le scénario Central.
- Le seuil d'ouverture d'un groupe existe en statistique (R-S09) mais pas en nominatif (R-N03). Il sera
  paramétrable par nature, à 1 par défaut, ce qui redonne exactement le `⌈effectif ÷ taille⌉` d'Architecture.
