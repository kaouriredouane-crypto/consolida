# Journal des modifications

Toutes les évolutions notables de Consolida. Format inspiré de « Keep a Changelog » ; versions selon `docs/PLAN.md`.

## [2.4.0] — Facturation clients (module Clients, partie 1/3)

### Ajouté
- **Facturation clients** (Métiers) : suivi des factures et avoirs émis par le logiciel comptable, fiche client
  (particulier ou entreprise, ICE, IF, RC, délai de paiement, TVA par défaut), encaissements affectés aux factures
  (automatiquement ou à la main), avances clients.
- **Numéro du logiciel comptable** gardé tel quel, unique par entité ; à défaut, numéro interne par entité, nature
  et exercice (`FA-2027-00001`, `AV-…`), sans trou. Une pièce validée est figée et s'annule par un avoir.
- **Règles marocaines** : TVA 20 %, 10 % ou exonérée (avec mention), délai de paiement d'une entreprise limité à
  120 jours (loi 69-21), 60 jours par défaut.
- **Écritures CGNC de contrôle** pour chaque pièce et chaque encaissement (3421, 712x, 4455, 5141, 5161, 3425,
  4421), jamais passées en comptabilité.

### Modifié
- **Comptes clients** : la balance âgée, le DSO, les provisions et les relances prennent en compte les factures
  validées et les encaissements de la facturation, en plus des grands livres importés.

## [2.3.3] — Le diagramme de flux dans les exports de la synthèse

### Ajouté
- **Fig. 3 « Du chiffre d'affaires au résultat net : où va chaque dirham »** dans les exports de la Synthèse pour la
  direction (retour du propriétaire du 16/12/2026 : la Fig. 3 exportée ne ressemblait pas à celle de l'écran) :
  - **PowerPoint** : diagramme dessiné en formes (PowerPoint n'a pas de type de graphe « flux »), colonnes, couleurs
    et étiquettes comme à l'écran (soldes de gestion dans la couleur du holding, charges en encre claire) ;
  - **PDF** : même diagramme en dessin vectoriel, étiquettes sur fond papier ;
  - **Excel** : onglet « Flux du résultat » (de, vers, montant).
- Mise en page du diagramme partagée par le PowerPoint et le PDF (`flow-layout.ts`) : colonnes par profondeur depuis
  les produits, une seule échelle, bandes empilées sur leurs nœuds. Présentation seulement : les flux viennent de
  `consolida-core`.

### Modifié
- **Numérotation des figures** alignée sur l'écran : la cascade par entité est la « Fig. 2 (suite) » (à l'écran, les
  deux cascades sont une même figure avec une bascule), le flux est la Fig. 3, les écarts défavorables et favorables
  les Fig. 4 et 5.
- Le partage par lien montre le flux sous forme de tableau (le visualiseur n'a pas de diagramme de flux).

### Tests
- `flow-export.test.ts` : mise en page (colonnes, échelle, empilement), formes PowerPoint, numérotation des figures,
  un seul `<a:pPr>` par paragraphe.

## [2.3.2] — Présentations PowerPoint de nouveau lisibles

### Corrigé
- **PowerPoint** (essais du propriétaire du 16/12/2026, par fichiers de test isolant chaque retouche) : la retouche
  de `ppt/presentation.xml` ajoutée en v2.2.2 (liste du masque des commentaires placée avant la liste des
  diapositives, ordre du schéma) faisait réparer ou refuser **toutes** les présentations par PowerPoint. Elle est
  retirée : la partie est laissée telle que pptxgenjs l'écrit, ordre que PowerPoint accepte. Les autres retouches
  (graphes, caractères interdits, recompression) sont conservées, chacune vérifiée par un fichier de test ouvert
  dans PowerPoint.
- Sous-titre de la cascade par entité (Fig. 3 de la synthèse, PowerPoint et PDF) : « effet de chaque entité » au lieu
  de « effet de chaque ligne », pour la distinguer de la cascade par ligne (Fig. 2).

### Tests
- `export-robustness.test.ts` : la partie présentation garde l'ordre de pptxgenjs (régression du 16/12/2026).

## [2.3.1] — Cascades PowerPoint et PDF justes sur les données réelles

### Corrigé
- **Cascades PowerPoint** (retour du cas réel du 16/12/2026, « Synthèse pour la direction ») : les valeurs des barres
  empilées étaient arrondies au dixième de million une à une ; sur un résultat de 424 M MAD, les effets de quelques
  centaines de milliers de dirhams disparaissaient ou se plaçaient au mauvais niveau, et l'axe était resserré sur
  quelques dixièmes. Les valeurs sont désormais écrites sans arrondi (seules les étiquettes arrondissent), et les
  bornes de l'axe sont arrondies vers l'extérieur pour contenir toutes les barres.
- **Unité des cascades** (PowerPoint et PDF) : milliers de MAD quand tous les effets sont inférieurs à 1 M MAD ; le
  PDF affichait toujours les cascades en millions.
- Format des baisses entre parenthèses adapté à l'unité (plus de décimale en trop en milliers).

### Tests
- `pptx/cascade-precision.test.ts` : résultat de 424 M MAD avec de petits effets ; chaque effet part du niveau
  courant, toutes les barres sont dans l'axe, unité en milliers, bornes arrondies vers l'extérieur.

## [2.3.0] — Livrables Excel dynamiques, PDF et PowerPoint au design de l'application

### Ajouté
- **Excel dynamique** (décision du propriétaire du 15/12/2026, qui remplace la règle « valeurs seules » pour les
  livrables des tableaux de bord) : totaux, écarts, pourcentages et soldes sont des **formules** ; un onglet
  **« Hypothèses »** regroupe les montants saisis, et les modifier recalcule tout le classeur ; plages nommées
  (`Vue01_…`, `Hypotheses_Montants`) ; écarts favorables en vert et défavorables en rouge (mise en forme
  conditionnelle). Une formule n'est écrite que si elle redonne exactement la valeur calculée par l'application,
  qui reste enregistrée comme résultat.
- **PDF au style de l'application** (« Éditorial de cabinet ») : fond papier, surtitres en petites capitales
  lie-de-vin, « Fig. n », titres-messages en **Source Serif 4** sur un filet d'encre, texte en Inter, tableaux comme
  à l'écran (totaux sur fond foncé, écarts verts ou rouges), cascade début et fin à l'encre, couverture et sommaire
  au même style.
- **PowerPoint au style de l'application** : mêmes couleurs, fond papier, surtitres, « Fig. n », filet d'encre,
  tableaux et cascade ; polices Georgia et Arial, présentes sur tous les ordinateurs.

### Modifié
- La couverture et les intercalaires PowerPoint ne sont plus en aplat de la couleur du holding ; celle-ci reste
  la couleur de la première série des graphes.

### Dépendances
- `@fontsource/source-serif-4` 5.2.9 (OFL-1.1, police autorisée) : version statique de la police de titres,
  embarquée dans les PDF.

### Tests
- `xlsx/formulas.test.ts` (formules, garde d'exactitude, recalcul depuis « Hypothèses », noms, couleurs) ;
  l'e2e vérifie que chaque formule des 19 classeurs de démonstration redonne la valeur de l'application.

## [2.2.4] — Graphes PowerPoint sans réparation

### Corrigé
- **Export PowerPoint** : PowerPoint proposait de « réparer » la « Synthèse pour la direction » exportée avec des
  données réelles. Les bornes de l'axe de la cascade, arrondies au dixième de million, pouvaient devenir égales
  (cascade plate, nulle ou à petits montants) ou non numériques (cascade sans étape). L'unité suit désormais l'ordre
  de grandeur des montants, et les bornes ne sont écrites que si elles sont valides ; sinon PowerPoint les calcule.
- **PowerPoint et PDF** : un graphe sans donnée n'est plus dessiné.

### Tests
- `pptx/chart-bounds.test.ts` : cascades vide, nulle, plate, à petits montants et négative.

## [2.2.3] — Textes des classeurs Excel au format standard

### Corrigé
- **Export Excel** : le message « Nous avons trouvé un problème dans le contenu » persistait sur la « Synthèse pour
  la direction » exportée avec des données réelles. Les textes des cellules étaient enregistrés avec le type réservé
  au résultat d'une formule, qu'Excel tolère pour un texte court mais peut refuser pour un texte long (périmètre de
  plusieurs entités, liste de lots, titre-message développé). Ils sont désormais enregistrés dans la table de textes
  partagés, comme le fait Excel lui-même. Concerne tous les exports Excel, l'export pédagogique et les modèles d'import.

### Tests
- Le test de robustesse vérifie qu'aucune cellule de texte n'utilise plus ce type.

## [2.2.2] — Audit complet des exports

### Corrigé
- **Export PowerPoint** : PowerPoint pouvait proposer de « réparer » les présentations. Le fichier de présentation et
  les graphes ne suivaient pas l'ordre imposé par la norme (page de notes mal placée, trois axes au lieu de deux,
  éléments des séries dans le désordre, regroupement absent des courbes). Ils sont remis en conformité à l'écriture.
- **Export Excel** : un libellé importé contenant un caractère invisible (tabulation verticale, caractère de
  contrôle), un texte de plus de 32 767 caractères, un nombre hors limites ou un très long titre empêchait
  l'ouverture du classeur. Ces cas sont nettoyés ou tronqués à l'écriture ; le pied de page est raccourci si besoin.
- **Export PDF** : un mot très long (plusieurs milliers de caractères sans espace) bloquait l'export pendant
  plusieurs minutes ; il est désormais coupé instantanément.
- Une vue sans colonne ne produit plus de tableau vide invalide dans PowerPoint.

### Modifié
- **Export Excel du budget pédagogique** et **modèles d'import** : même mise en forme que les livrables (en-tête à la
  couleur du groupe, filets, formats de nombres maison, volets figés, filtres, impression paysage avec pied de page
  confidentiel). Les montants d'exemple des modèles sont de vrais nombres.

### Tests
- Audit des 21 rubriques exportables en Excel, PowerPoint et PDF (63 fichiers), des 12 modèles d'import et de
  l'export pédagogique : 0 erreur au validateur officiel Open XML de Microsoft, PDF sans erreur de structure.
- Nouveau test permanent : données hostiles (caractères de contrôle, textes géants, nombres infinis, vue vide,
  « & » et guillemets dans le nom du groupe) dans les trois formats et les classeurs de données.

## [2.2.1] — Classeurs Excel réparés

### Corrigé
- **Export Excel** : Excel signalait « un problème dans le contenu » à l'ouverture des classeurs de la v2.2.0.
  La mise en page (marges, impression, pied de page) était écrite après un bloc que la norme place en dernier ;
  elle est désormais à sa place. Un test vérifie l'ordre de tous les éléments de chaque feuille.
- Un « & » dans le nom du groupe s'affiche correctement dans le pied de page.

## [2.2.0] — Livrables au format cabinet

### Modifié
- **Export Excel** : onglet « Sommaire » (titre, informations, liste des onglets avec liens et message clé),
  puis un onglet par vue avec bandeau, titre-message, sous-titre, unité, en-têtes à la couleur du groupe,
  totaux grisés et en gras, négatifs entre parenthèses, zéros en tiret, source sous le tableau, lien « ← Sommaire ».
  Quadrillage masqué, volets figés, filtres, impression paysage ajustée à la largeur avec l'en-tête du tableau
  répété et un pied de page « Strictement confidentiel · Page x sur y ».
- **Export PowerPoint** : couverture à la couleur du groupe, diapositive « Les messages clés » (les titres-messages
  de toutes les diapositives avec leur page), intercalaires quand plusieurs pages sont exportées, bandeau de
  rubrique, titres en Georgia dimensionnés selon leur longueur, tableaux sans grille (filet sous l'en-tête,
  totaux grisés), totaux des cascades à la couleur du groupe, pied de page confidentiel.
- Les exemples joints à la Release comprennent désormais les classeurs Excel et le compte de résultat.

### Corrigé
- **Taux de marge brute supérieur à 100 %** : la marge brute ajoutait les autres produits d'exploitation
  (subventions, reprises, production immobilisée) au chiffre d'affaires. Elle vaut maintenant chiffre
  d'affaires − achats consommés, comme l'indique sa fiche.

## [2.1.3] — Comparaison de deux exercices

### Ajouté
- **Choix « Mois de la référence »** dans les filtres, quand les deux versions comparées n'ont pas le même
  exercice : « Son propre exercice » (par défaut) ou « Mêmes mois ». Le bandeau des versions indique les mois
  lus pour la référence.

### Corrigé
- **Budget d'un autre exercice affiché à 0** : la synthèse, le compte de résultat, la cascade, la carte de
  chaleur, les tendances, les KPI, le reporting par poste, les axes, l'analyse des écarts et le détail des
  lignes sources lisent maintenant chaque version sur son propre exercice (par exemple Budget 2026-2027
  face au Réalisé 2025-2026, mois par mois).

## [2.1.2] — Liaison des comptes à l'import

### Ajouté
- **Modèle « CGNC complet »** : les comptes de produits et de charges du CGNC (classes 6 et 7) jusqu'à 4 chiffres,
  proposé à la création de tout projet.
- **Étape 6 de l'import** : bouton « Créer … dans le plan du groupe et relier » quand le compte CGNC manque au plan.

### Modifié
- **Suggestions de l'étape 6** : classées par numéro CGNC commun et limitées à la classe du compte (6 ou 7).
- **Reconnaissance des comptes** : un poste dont le numéro ne suit pas sa référence CGNC n'est plus choisi par
  préfixe (61311000 → 6131 « Locations et charges locatives », et non plus « Honoraires vacataires »).
- Mises à jour de sécurité de l'outillage (`cross-spawn`, `minimatch`).

## [2.1.1] — Revue des décisions (2/2)

### Modifié
- **Filiale entrée en cours d'exercice** : seul le résultat gagné depuis le mois de l'acquisition est consolidé.
  Les mois précédents rejoignent les capitaux propres acquis (nouvelle étape du journal).
- **Écart de conversion** : les minoritaires en portent leur part (nouvelle étape du journal) ; en IFRS, l'écart
  de la période figure dans les autres éléments du résultat global (IAS 21 §39).
- **Dettes locatives IFRS 16** : séparées entre la part à moins d'un an (passif courant) et le reste (IAS 1 §69).

### Ajouté
- **N-1** du tableau des flux de trésorerie et du tableau de variation des capitaux propres (IAS 1 §38), à
  l'écran et dans l'export Excel, dès que la clôture de l'exercice précédant N-1 est disponible.

## [2.1.0] — Revue des décisions (1/2)

### Modifié
- **Comptes clients en devise** : chaque montant d'une entité tenue dans une autre devise est converti au cours de
  clôture (auparavant additionné sans conversion). Sans cours de clôture, l'entité est écartée avec un message.
- **IAS 36** : une dépréciation de l'écart d'acquisition validée est reportée sur les arrêtés suivants et n'est
  jamais reprise (§124). La part des exercices précédents passe en report à nouveau.

### Ajouté
- Export Excel des comptes clients : feuille « Principaux débiteurs » (détail par client, codes seuls).

### Documentation
- Les 75 autres règles prises par défaut sont confirmées par le propriétaire (11/12/2026).

## [2.0.2] — Finition vérifiée écran par écran

### Ajouté
- **Comparaison visuelle automatique** : les 45 écrans sont comparés à des captures de référence validées par le
  propriétaire (PC 1440 clair et sombre, PC 1280, mobile 390). L'intégration continue échoue au-delà de 1 % de
  pixels différents. Les références de la maquette v0.1.0 sont archivées.
- Test d'un **projet vide** : chaque écran s'ouvre sans erreur et propose une action.
- Rapport `docs/DESIGN_AUDIT.md` : checklist de finition (DESIGN §9) vérifiée écran par écran.

### Modifié
- Les états vides de 15 écrans (consolidation, balance, états CGNC et IFRS, trésorerie, immobilisations, comptes
  clients, budgets…) proposent maintenant un bouton : « Créer une version », « Importer des données » ou
  « Ajouter une entité ».
- Numéros de figure (« Fig. 1 », « Fig. 2 »…) sur les graphes de la cascade, des tendances, des axes, du reporting
  par poste, du constructeur de vues et du budget pédagogique.

## [2.0.1] — Indicateur de sauvegarde

### Ajouté
- **Indicateur de sauvegarde** dans la barre du haut (application de bureau) : âge de la dernière copie chiffrée
  (« Sauvegardé il y a 2 min »), date exacte au survol, pastille verte (à jour), bleue (copie dans moins de
  3 minutes) ou orange (dossier de sauvegarde indisponible). La lecture de l'état ne compte pas comme une
  activité : le verrouillage automatique reste inchangé.

### Corrigé
- Barre du haut à 1280 px : la puce « Périmètre » se tronque au lieu de chevaucher le bouton « Tous les filtres ».

## [2.0.0] — Version officielle 2.0

### Ajouté
- **Exporter** (Excel, PowerPoint, PDF) sur six écrans de pilotage de plus : balance consolidée, états CGNC,
  tableau de bord consolidé, trésorerie, plan de trésorerie et immobilisations.
- Tests : performance des modules financiers sur de gros volumes ; refus de tous les écrans financiers sur un
  projet verrouillé ; aucun salaire individuel dans les exports d'un contrôleur d'entité.

### Modifié
- Ligne « Source » homogène en tête de chaque onglet exporté (consolidation statutaire et IFRS compris).
- Rapports d'audit de performance et de sécurité complétés pour les modules v1.1 à v1.9 ; guide mis à jour.

## [1.9.4] — Test de dépréciation de l'écart d'acquisition (IAS 36)

### Ajouté
- **Test de dépréciation IAS 36** par filiale (Retraitements IFRS › Dépréciation) : une filiale intégrée = une unité
  génératrice de trésorerie ; **DCF simplifié** sur 5 ans (flux saisis ou préremplis à partir du résultat
  annualisé), taux d'actualisation et croissance à l'infini ; valeur d'utilité comparée à la valeur comptable
  (actif net + écart d'acquisition majoré à 100 %, §C4).
- **Proposition IAS 36** (§30, §33, §90, §104, §C4, §124), écriture 6194 / 2900 pour la part du groupe, validée ou
  rejetée comme les autres retraitements ; base « Plan d'affaires saisi » ou « Estimation » si les flux sont
  préremplis (signalé).
- **États IFRS** : étape « Dépréciation de l'écart d'acquisition (IAS 36) » dans le passage CGNC → IFRS ; la
  dépréciation réduit l'écart d'acquisition du bilan et le résultat part du groupe.
- **Export** Excel : une feuille « Dépréciation IAS 36 ».

### Modifié
- Compte de résultat IFRS : la ligne « Amortissement de l'écart d'acquisition » devient « Dépréciation de l'écart
  d'acquisition » (il n'est plus amorti en IFRS).
- Démonstration : plan d'affaires de la clinique (CC), d'où une 14ᵉ proposition.

## [1.9.3] — Variation des capitaux propres et flux de trésorerie IFRS

### Ajouté
- **Tableau de variation des capitaux propres** (États IFRS › Capitaux propres, IAS 1 §106) : de la clôture de la
  version comparée à la clôture de la période, en six colonnes (capital et primes, réserves et résultat, écarts de
  conversion, part du groupe, minoritaires, total) ; résultat net, autres éléments du résultat global, résultat
  global, écarts de conversion, variation du capital, dividendes et autres mouvements.
- **Dividendes votés par entité** (facultatif, saisie réservée au contrôle groupe, journalisée) : sans saisie, les
  dividendes sont déduits de la variation des réserves ; avec saisie, ils ont leur ligne et le reste va en
  « Autres mouvements », jamais absorbé en silence. Le dividende d'une filiale ne sort du groupe que pour la part
  des minoritaires.
- **Tableau des flux de trésorerie IAS 7** (États IFRS › Flux de trésorerie), **méthode indirecte** : activité
  (résultat net, éléments sans effet de trésorerie, variation du BFR), investissement, financement (intérêts versés
  classés en financement, remboursement des dettes locatives IFRS 16), incidence des devises ; rapproché au
  centime de la variation de la trésorerie nette du bilan, avec une ligne « Écart non expliqué » sinon.
- **Export** Excel : deux feuilles de plus (capitaux propres, flux).

## [1.9.2] — États IFRS et passage CGNC → IFRS

### Ajouté
- **États IFRS** (Pilotage › États IFRS), réservés aux rôles groupe, présentés selon **IAS 1** (charges par
  nature), N et N-1 :
  - **état de la situation financière** : courant / non courant, lignes dédiées aux droits d'utilisation, dettes
    locatives, avantages du personnel et impôts différés ; capitaux propres part du groupe et minoritaires ;
  - **compte de résultat** et **état du résultat global** (écarts actuariels IAS 19), part du groupe et
    minoritaires ;
  - **passage des capitaux propres CGNC aux IFRS**, une ligne par norme avec ses paragraphes (IFRS 16, IAS 19,
    IAS 38, IAS 12, IFRS 3), effet sur l'ouverture, le résultat, le résultat global et les minoritaires.
- **Retraitements validés** par défaut, ou **simulation** avec les propositions en attente (clairement signalée).
- **IFRS 3** : arrêt de l'amortissement de l'écart d'acquisition, repris depuis l'ouverture de l'exercice
  comparatif ; écart d'acquisition négatif porté en réserves.
- Minoritaires : quote-part de chaque retraitement au pourcentage d'intérêt (IFRS 10 §B94).
- **Export** Excel, PowerPoint et PDF de la page.

## [1.9.1] — Retraitements IFRS

### Ajouté
- **Retraitements IFRS** (Pilotage › Retraitements IFRS) : propositions calculées depuis les comptes CGNC, chacune
  citant sa norme et ses paragraphes, avec ses écritures et ses chiffres justificatifs :
  - **IFRS 16** : droit d'utilisation et dette locative contrat par contrat (registre des contrats, saisie et
    import Excel avec modèle) ; estimation depuis le compte 6131 pour une entité sans contrat, signalée.
  - **IAS 19** : indemnités de fin de carrière par la méthode des unités de crédit projetées, sur le recensement
    du personnel (import réservé aux rôles groupe) ; hypothèses et barème de l'indemnité par entité, prérempli
    avec l'article 53 du Code du travail.
  - **IAS 38** : non-valeurs (211, 212) passées en charges.
  - **IAS 12** : impôts différés sur les retraitements, taux du groupe ou de l'entité.
- **Validation** par l'Administrateur groupe et le Contrôleur groupe (motif obligatoire au rejet), journalisée ;
  une proposition dont les chiffres changent repasse en attente.
- **Export** Excel, PowerPoint et PDF de la page, sans salaire ni date de naissance.
- Données de démonstration : trois contrats de location, douze salariés fictifs, des non-valeurs chez UB.

## [1.9.0] — Consolidation statutaire CGNC

### Ajouté
- **Consolidation statutaire** (Pilotage › Consolidation statutaire), réservée aux rôles groupe :
  - **Registre des participations** : société détentrice, filiale, % d'intérêt et de contrôle, contrôle conjoint,
    date d'acquisition, coût des titres, capitaux propres à l'acquisition, durée d'amortissement de l'écart ;
    saisie, modification et suppression journalisées ; import depuis Excel avec modèle.
  - **Périmètre** : % d'intérêt direct et indirect, % de contrôle et méthode de chaque entité (intégration
    globale, intégration proportionnelle, mise en équivalence, hors périmètre).
  - **Élimination des titres** contre les capitaux propres, **écart d'acquisition** et son amortissement,
    **réserves consolidées**, **intérêts minoritaires** au bilan et au résultat, mise en équivalence, dividendes
    intragroupe.
  - **Bilan et CPC consolidés statutaires**, N et N-1, et **journal de consolidation** par filiale.
  - **Rapprochement** du coût des titres du registre avec les comptes 251 des sociétés détentrices.
  - **Export** Excel, PowerPoint et PDF : périmètre, bilan, CPC, journal et registre.
- Données de démonstration : HO détient UA (100 %), UB (85 %) et CC (100 %).

## [1.8.1] — Provisions et relances

### Ajouté
- **Comptes clients › Provisions** :
  - **Grille de provisionnement** par tranche d'antériorité (par défaut 0 % jusqu'à 90 jours, 25 %, 50 %, puis
    100 % au-delà de 360 jours), modifiable par l'Administrateur groupe et le Contrôleur groupe.
  - Provisions proposées sur la **base hors taxes** (taux de TVA de l'entité), comparées au compte **3942** :
    écart à passer en **dotation 6196** ou en **reprise 7196**, par entité (rien n'est comptabilisé).
  - **Exceptions par client** : exclu ou taux forcé, avec un motif obligatoire ; journalisées.
- **Comptes clients › Relances** : clients en retard avec le niveau proposé (amiable, 2e relance, mise en
  demeure), dernière relance enregistrée (date, niveau, commentaire), alerte « relance en retard » ; saisie et
  effacement journalisés.
- **Export** de la page Comptes clients (Excel, PowerPoint, PDF) : balance âgée, provisions et relances, avec les
  **codes clients seulement**.
- Données de démonstration : une exclusion, un taux forcé et trois relances.

## [1.8.0] — Comptes clients

### Ajouté
- **Comptes clients** (Pilotage › Comptes clients), par version réalisée, mois d'arrêté et périmètre :
  - Bandeau : encours, échu, échu depuis plus de 90 jours, DSO, poids des 10 premiers débiteurs, écart avec la
    balance.
  - **Balance âgée** par tranche (non échu à plus de 360 jours), par entité, avec les crédits non affectés.
  - **Principaux débiteurs** (100 premiers), part et DSO de chacun ; noms masqués sauf pour les rôles
    Administrateur groupe et Contrôleur groupe (loi 09-08).
  - Évolution de l'encours, de l'échu et du DSO sur 12 fins de mois.
  - **Rapprochement** avec la balance (3421 à 3425 et 4421).
  - Liste des fichiers clients importés, avec suppression journalisée.
- **Import › Grand livre clients** (factures, avoirs, règlements, lettrage) et **Import › Balance âgée clients**,
  au choix pour chaque entité, avec modèles Excel.
- Données de démonstration : grands livres pour UA et UB, balances âgées mensuelles pour CC.

## [1.7.1] — Budget d'investissements

### Ajouté
- **Budget d'investissements** (Métiers › Investissements), par version budgétaire et par entité :
  - Projets d'investissement : compte, mise en service, montant HT, durée, mode, taux de TVA (celui de l'entité
    par défaut, modifiable, 0 % possible) et **échéancier de paiement** (100 % le mois de mise en service par
    défaut).
  - Dotations mensuelles de l'exercice : registre des biens + projets, par compte de dotation, comparées aux
    montants déjà présents dans le budget.
  - **Publication** des dotations dans le budget, sur la BU « Non réparti » ; une nouvelle publication remplace
    la précédente ; journalisée.
- **Plan de trésorerie** : nouvelle ligne « Investissements budgétés » (HT + TVA selon l'échéancier, TVA
  récupérée le mois suivant).
- **Import › Investissements** : import des projets depuis Excel ou CSV, avec un modèle à télécharger.
- Données de démonstration : deux projets par entité en B2027.

## [1.7.0] — Immobilisations

### Ajouté
- **Immobilisations** (Pilotage › Immobilisations), pour le groupe ou une entité :
  - Tableau des immobilisations par rubrique : brut, acquisitions, cessions, amortissements, dotations, reprises
    et VNC de l'exercice.
  - Plans d'amortissement **linéaire au jour près** et **dégressif** (coefficients marocains 1,5 / 2 / 3), avec
    passage au linéaire ; terrains et immobilisations financières non amortis.
  - **Registre des biens** : saisie, modification, cession (résultat de cession), suppression ; journalisés.
  - **Rapprochement avec la balance** : brut (comptes 2), amortissements (comptes 28) et dotations (6191 à
    6193) ; écarts signalés.
  - Plan d'amortissement d'un bien, exercice par exercice.
- **Import › Immobilisations** : import du registre depuis Excel ou CSV, avec un modèle à télécharger.
- Données de démonstration : un registre par entité, cohérent avec le bilan de R2027.

## [1.6.1] — Plan de trésorerie

### Ajouté
- **Plan de trésorerie** (Pilotage › Plan de trésorerie) : encaissements et décaissements prévus pour le groupe
  ou une entité.
  - Départ : trésorerie nette de clôture de la version réalisée ; prévision lue dans l'atterrissage, sinon le
    budget révisé, sinon le budget initial (modifiable).
  - Horizons : 12 mois glissants, jusqu'à la fin de l'exercice, 13 semaines.
  - Ventes et achats TTC décalés par les délais clients et fournisseurs de chaque entité (réels ou saisis) ;
    créances et dettes de clôture dénouées sur le délai ; TVA nette payée le mois suivant.
  - Flux saisis par entité et par mois : investissements, cessions, emprunts, dividendes, apports, comptes
    courants, impôt sur les sociétés, régularisation de TVA ; journalisés.
  - Point bas, trésorerie finale, périodes en négatif et trajectoire.

## [1.6.0] — Trésorerie

### Ajouté
- **Trésorerie** (Pilotage › Trésorerie) : indicateurs calculés sur les balances déjà importées, pour le groupe et
  par entité.
  - **Délai clients (DSO)**, **délai fournisseurs (DPO)**, **rotation des stocks (DIO)**, **cycle de conversion**,
    **BFR en jours de chiffre d'affaires** et **trésorerie nette**, avec leur variation sur le mois précédent.
  - Flux pris **TTC**, au **taux de TVA de chaque entité** (20 % par défaut), modifiable par un administrateur et
    journalisé.
  - Jours réels depuis le début de l'exercice de chaque entité, jusqu'à la fin du mois d'arrêté.
  - Courbes mensuelles des délais et de la trésorerie nette (mois ayant un bilan importé).
  - Clic sur un montant : ses lignes sources.

### Modifié
- Données de démonstration : un bilan à la fin de chaque mois de l'exercice en cours (le bilan de mars est
  inchangé).

## [1.5.2] — Tableau de bord consolidé

### Ajouté
- **Tableau de bord consolidé** (Pilotage › Tableau de bord consolidé) : les indicateurs clés du groupe après
  éliminations intragroupe, comparés à N-1.
  - **Indicateurs** N, variation et N-1 : chiffre d'affaires, valeur ajoutée, EBE, résultat net, capacité
    d'autofinancement ; fonds de roulement, BFR, trésorerie nette, autonomie financière, endettement financier,
    liquidité générale ; rentabilité des capitaux propres, taux d'EBE, taux de marge nette.
  - **Cascade** du chiffre d'affaires au résultat net (soldes intermédiaires de gestion).
  - **Structure du bilan** par grandes masses, N et N-1.
  - **Contribution des entités** après éliminations : la somme des contributions égale le total du groupe.
  - **État des soldes de gestion** : tableau de formation des résultats (I à X) et capacité d'autofinancement
    (méthode additive du CGNC) ; clic sur une ligne du TFR pour voir ses lignes sources.

## [1.5.1] — États CGNC consolidés

### Ajouté
- **États CGNC consolidés** (Pilotage › États CGNC) : bilan et compte de produits et charges du groupe au **modèle
  normal du CGNC**, après éliminations intragroupe, comparés à N-1.
  - **Actif** : brut, amortissements et provisions (comptes 28, 29, 39, 59 en déduction), net N, net N-1 ;
    **passif** : capitaux propres (le résultat net de l'exercice reprend le résultat de la période), financement
    permanent, passif circulant, trésorerie ; **CPC** de I à XIII.
  - **Comparatif** : bilan à la fin de l'exercice précédent, CPC à la même date un an plus tôt ; version N-1
    proposée d'office (réalisé de l'exercice précédent), modifiable ou désactivable.
  - Écarts de réciprocité, écart de conversion et comptes sans rubrique CGNC sur des **lignes dédiées**, jamais
    absorbés ; contrôle « Total actif = total passif ».
  - Clic sur un montant : ses lignes sources, avant éliminations.

## [1.5.0] — Balance consolidée

### Ajouté
- **Balance consolidée** (Pilotage › Balance consolidée) : la balance du groupe, du bilan (classes 1 à 5) au compte
  de résultat (classes 6 et 7), avec **une colonne par entité**, l'**agrégé**, les **éliminations** et le
  **consolidé**.
  - Mois d'arrêté au choix : chaque entité prend son dernier bilan à cette date ; le résultat est cumulé jusqu'à ce
    mois.
  - Niveau de détail : classe, rubrique (2 chiffres), poste (3 chiffres) ou compte (4 chiffres), avec les libellés
    du CGNC ; sous-total par classe et total d'équilibre (nul pour une balance équilibrée).
  - **Éliminations intragroupe par paire d'entités**, au bilan (créances et dettes réciproques) comme au résultat :
    la part réciproque est éliminée, le reste est isolé sur les lignes « Écart de réciprocité — bilan » et
    « — résultat », jamais absorbé. Tableau de réciprocité par paire (soldes, éliminé, écart à justifier).
  - Conversion des entités en devise : taux de clôture pour le bilan, taux de la version pour le résultat, écart sur
    la ligne « Écart de conversion ». Un taux manquant est signalé.
  - Clic sur un montant : ses lignes sources (lot, ligne du fichier, montant d'origine).
  - Périmètre de l'utilisateur respecté (un contrôleur d'entité ne voit que son entité).
- Démonstration : bilans fictifs des quatre entités pour les réalisés 2026 et 2027, équilibrés avec leur résultat,
  avec des comptes intragroupe envers le holding et un écart de 5 000 MAD à justifier.

### Modifié
- **Import d'une balance** : les comptes de bilan (classes 1 à 5) ne sont plus écartés ; ils sont conservés au solde
  débit − crédit, au dernier mois de la balance, dans un lot « Bilan » lié au lot du résultat. Annuler l'un annule
  l'autre ; une balance qui ne contient que des comptes de bilan s'importe aussi. La copie d'une version copie
  aussi son bilan.

## [1.4.0] — Répartition analytique

### Ajouté
- **Répartition analytique** (Métiers › Répartition analytique) : les montants de la BU « Non réparti » d'une
  entité (budget global saisi, balance importée sans BU) sont ventilés vers ses BU, pour le budget comme pour le
  réalisé, pour les produits comme pour les charges.
  - Règles par entité, valables pour toutes les versions : par **sous-compte** de l'entité (début du numéro), par
    **poste** du plan du groupe (avec ses sous-postes) ou par **nature** (produits, charges, tout).
  - Deux méthodes : **pourcentages par BU** (le total peut rester sous 100 % : le reste demeure non réparti) ou
    **clé de répartition** des paramètres (parts fixes, inducteur sur les mois de la version, chiffre d'affaires
    des BU après répartition des produits), limitée aux BU de l'entité.
  - **La règle la plus précise l'emporte** : sous-compte (le plus long d'abord), puis poste (le poste lui-même
    avant ses parents), puis nature.
  - Tableau par compte et sous-compte : montant à répartir, règle retenue, part de chaque BU, part **non répartie**,
    totaux des produits et des charges. Une clé sans poids dans la version est signalée.
  - **Appliquer la répartition** écrit un lot « Répartition analytique » qui remplace le précédent : pour chaque
    montant d'origine, les parts sur les BU et l'opposé sur « Non réparti » (aucun centime créé ni perdu, règle du
    plus grand reste). Les montants d'origine restent intacts et traçables. État « À recalculer » quand le budget
    ou les règles ont changé depuis. Journalisé (`ANALYTIC_RULES_SAVED`, `ANALYTIC_APPLIED`) ; version verrouillée
    refusée.

### Modifié
- Budget global : le numéro de compte sert désormais de sous-compte d'origine des montants saisis (la répartition
  mensuelle reste indiquée dans le libellé d'origine).
- Les fenêtres de saisie défilent quand elles dépassent la hauteur de l'écran.

## [1.3.0] — Budget global par entité

### Ajouté
- **Budget global** (Métiers › Budget global) : balance budgétaire des classes 6 et 7, compte par compte, pour une
  entité et une version budgétaire (initiale, révisée ou scénario).
  - Comptes affichés : ceux que l'entité utilise déjà (balances importées, toutes versions), ceux alimentés par le
    budget pédagogique, et ceux ajoutés avec « Ajouter un compte ».
  - **Trois répartitions mensuelles au choix, compte par compte** : 12 parts égales, profil de la référence, ou
    12 mois saisis ; modifier un mois fait passer le compte en « 12 mois saisis ». La somme des mois est toujours
    égale à l'annuel, au centime près (règle du plus grand reste).
  - **Référence au choix** : réalisé N-1 (par défaut), budget N-1, toute autre version, ou aucune ; bouton
    « Référence + % » pour reprendre la référence majorée d'un pourcentage.
  - Les montants **publiés par le budget pédagogique** et ceux des **autres imports** de la version sont affichés
    verrouillés (modifiables à leur source) : on ne saisit que le complément, sans double compte.
  - Sous-totaux produits, charges et résultat.
  - L'enregistrement verse la saisie dans la version, sur la BU « Non réparti » de l'entité (créée au besoin), en un
    lot qui remplace la saisie précédente (visible et annulable dans Import) ; journalisé (`GLOBAL_BUDGET_SAVED`).
  - Lecture seule pour les rôles sans droit de saisie et pour une version verrouillée.

## [1.2.0] — Budget pédagogique saisi dans l'application

### Ajouté
- **Créer un budget pédagogique sans classeur Excel** (méthode statistique) : bouton « Créer un budget », nom du
  budget, puis saisie complète dans l'onglet Hypothèses. Création journalisée (`PEDAGOGY_CREATED`) ; un budget
  statistique existant n'est jamais remplacé.
- Onglet **Filières** : ajout, renommage (le code est repris partout : descriptifs, promotions, grille des taux,
  scénarios), suppression d'une filière inutilisée ; enseignants par groupe APP ; coûts des permanents (coût
  horaire, masse salariale, quote-part).
- **Nouveau descriptif** : création d'une maquette à partir de rien.
- **Effectifs** : ajout et suppression de promotions (nom, année, maquette suivie, effectif).

### Modifié
- Un nouveau grade de la grille des taux est autorisé par défaut en CM, TD et TP (au lieu de « Non autorisé »).
- Le premier onglet des hypothèses statistiques est « Filières » ; la ligne de source indique « ajouté le » (import
  ou création).

## [1.1.1] — Balances d'entité : CGNC et BU facultative

### Ajouté
- **Reconnaissance des comptes CGNC** à l'import : après les règles de l'entité et le code identique, un compte est
  relié au poste du groupe le plus long dont le numéro le commence (postes de saisie seulement), puis au seul poste
  qui porte sa référence CGNC ; une référence partagée par plusieurs postes n'est pas devinée (choix à l'étape 6).
- **BU facultative** : option « Non réparti (pas encore de BU) » à l'étape 5, proposée d'office pour une balance.
  Les montants vont dans la BU « Non réparti » de l'entité (`<entité>-NR`, type mixte, rôle support), créée
  automatiquement à la validation et tracée dans le journal d'audit.

### Modifié
- Balance : les lignes sans numéro de compte (« RESULTAT », sous-totaux) sont écartées et comptées dans les
  contrôles.

## [1.1.0] — Budget pédagogique : pilotage

### Ajouté
- **Pilotage du budget pédagogique** (nouvel affichage, ouvert à tous les lecteurs, agrégats seulement) :
  - **centre d'alertes** : marge négative (filière ou promotion), part des vacataires au-dessus du plafond
    interne, part des permanents sous la cible, permanents en sous-service ou en heures complémentaires (détail
    par code réservé aux rôles qui voient les salaires), avertissements des moteurs, frais de scolarité non
    saisis ; classement par gravité et bouton vers l'endroit où l'on corrige ;
  - **rentabilité par filière et par promotion** : chiffre d'affaires de scolarité, coût complet, marge, taux,
    **seuil d'effectif** et écart au seuil ; par défaut, le moteur **recalcule les groupes pour chaque effectif**
    (tailles de groupe et seuils d'ouverture des hypothèses) et cherche le plus petit effectif qui couvre le coût,
    avec la mention « hors d'atteinte » quand aucun ne le couvre ; le seuil à groupes actuels (⌈coût ÷ frais⌉)
    reste consultable ; aucune marge sans produits et charges (invariant 6) ;
  - **mode comité**, **exports PowerPoint, PDF et Excel** et **partage** de cet affichage.
- Démonstration : frais de scolarité fictifs (Médecine 4 000 MAD, Pharmacie 3 400 MAD).

## [1.0.2] — Import des balances comptables

### Ajouté
- **Balances comptables** : l'import reconnaît les colonnes « Débit » et « Crédit » (aussi « Solde débiteur »,
  « Mouvements crédit »…). Le montant vaut débit − crédit pour un poste de charge et crédit − débit pour un poste de
  produit, d'après la nature du poste du groupe (classe du compte tant qu'il n'est pas relié : 7 = produit). Les
  comptes de bilan (classes 1 à 5) sont écartés et comptés dans les contrôles ; débit et crédit d'une même ligne
  donnent un seul montant net.
- Sans colonne « Période », une balance porte sur l'exercice entier ; un en-tête « 2025-2026 » est lu comme
  l'exercice.
- Champ « Exercice » des versions : aide « année de clôture » (juillet 2025 – juin 2026 = 2026).

### Corrigé
- **Modifier une entité** : le formulaire s'ouvrait vide (code vide, début d'exercice par défaut) et
  l'enregistrement échouait (« Code invalide ») ; il reprend désormais les valeurs enregistrées. Même correction
  pour la modification d'un utilisateur.

## [1.0.1] — Identifiant administrateur oublié

### Ajouté
- **Identifiant oublié** : sur l'écran « Mot de passe ou identifiant perdu ? », la clé de récupération affiche la
  liste des administrateurs du projet (identifiant et nom) ; on choisit son compte et un nouveau mot de passe.
  Chaque consultation est inscrite au journal d'audit ; une clé erronée impose le même délai qu'un mauvais mot
  de passe.

### Corrigé
- Accès de secours avec un identifiant inconnu : le projet reste verrouillé.

## [1.0.0] — Phase 9 : version officielle

### Ajouté
- **Version officielle** pour Windows, macOS (application universelle Apple Silicon et Intel) et Linux (AppImage
  et .deb), produite par le workflow « Version officielle ».
- Guide utilisateur : premier lancement sous **Linux** et étape d'installation macOS (glisser dans Applications).

### Sécurité
- `serde_json` mis à jour en 1.0.157 (avis RUSTSEC-2026-0649 et RUSTSEC-2026-0650, publiés après la v0.9.5).

## [0.9.5] — Phase 9 (partie 3) : guide utilisateur illustré

### Ajouté
- **Guide utilisateur** en français (`docs/GUIDE_UTILISATEUR.md`), illustré de 25 captures : installation, création
  du projet, clé de récupération, import, consolidation, tableaux de bord, pédagogie, exports, partage,
  utilisateurs, sauvegardes et restauration, questions fréquentes. Les captures montrent la charte « Éditorial
  de cabinet » ; le guide explique aussi le choix du style d'affichage et le mode « Présenter en comité ».
- Le guide est joint à chaque Release en **PDF** (`Guide_utilisateur_Consolida.pdf`, environ 29 pages, aux
  couleurs et polices de la charte).

## [0.9.4] — Phase 9 (partie 2) : langues

### Ajouté
- Test automatique des **32 écrans en anglais**, sur PC et téléphone : pas de défilement horizontal, pas de
  libellé coupé.
- **Préparation de l'arabe** (écriture de droite à gauche) : mise en page miroir vérifiée sur la Synthèse et le
  Compte de résultat, avec captures.

### Modifié
- Icônes de direction (chevrons, flèches, repli du menu) et montants signés prêts pour la lecture de droite à
  gauche ; marges et alignements du module pédagogique en propriétés « logiques ».

### Corrigé
- Le test des langues confirme que la **carte de chaleur** et le **budget pédagogique** ne font plus défiler la
  page de côté sur téléphone (correctif livré en v0.9.3).
- Deux textes encore en français dans la version anglaise (fil d'Ariane, format de mois du calendrier).

## [0.9.3] — Phase 9 (partie 1) : audits d'accessibilité, de sécurité et de performance

### Ajouté
- Audit d'accessibilité automatique (**axe-core**, règles WCAG 2.1 AA) sur les 32 écrans, thèmes clair et
  sombre, PC et téléphone, **dans les 3 styles** (« Éditorial de cabinet », « Instrument de précision »,
  « Grille suisse »), à chaque modification : aucun défaut grave ou critique toléré.
- Test de performance sur un **fichier chiffré réel de 1 million de montants** (ouverture et premières pages).
- Rapports `docs/SECURITY_AUDIT.md` et `docs/PERFORMANCE_AUDIT.md`.

### Modifié
- Nouveau jeton `--negative-text` (texte rouge des pastilles et messages d'erreur), égal à `--negative` dans
  les 3 styles : la nouvelle charte respectait déjà le contraste AA, aucune couleur n'a été changée.
- Les montants d'un projet sont chargés en mémoire **à l'ouverture** : ouverture d'environ 2,6 s pour
  1 million de montants, puis chaque page en environ 0,25 s.

### Corrigé
- Les petits boutons principaux (« Enregistrer la vue »…) perdaient leur texte blanc.
- Lecteurs d'écran : montant annoncé sur les cases cliquables (consolidation, carte de chaleur), nom de la liste
  « Visuel », bouton de recherche et menu utilisateur ; tableaux larges défilables au clavier.
- Lecture des montants : plus de parcours inutile quand aucun inducteur n'est importé.

## [0.9.2] — Phase 8 (partie 3/3) : partage par Internet

### Ajouté
- **Partage par Internet** (application de bureau) : dans « Partager », canal **« Internet »** ; Consolida ouvre
  un tunnel Cloudflare gratuit (sans compte) et affiche un **lien https**, un **QR code** et un **code PIN**,
  lisibles depuis n'importe quel réseau. Durée **1 heure ou 24 heures au plus**, confirmation avant chaque
  création, révocation d'un clic.
- **Paramètres › Partage** : le partage par Internet est **désactivé par défaut** ; seul l'administrateur groupe
  l'active, après avoir lu et accepté un avertissement. Le désactiver ferme les liens ouverts. Activation et
  désactivation inscrites au journal d'audit.
- Le composant **cloudflared 2026.11.1** (Apache-2.0) est inclus dans l'installeur et dans le zip portable ;
  son empreinte est vérifiée à la construction. Il n'est jamais téléchargé pendant l'utilisation.

### Sécurité
- Le lien Internet passe par un serveur local qui n'écoute que sur l'ordinateur lui-même et ne sert que les
  partages Internet ; la clé reste dans le lien et n'est jamais envoyée à aucun serveur.

### Corrigé
- **Publication de la Release** : les captures d'écran sont regroupées dans un seul zip, et chaque fichier est
  envoyé l'un après l'autre, avec de nouvelles tentatives espacées. L'envoi en rafale de 200 captures avait
  déclenché la limite anti-abus de GitHub, et la Release v0.9.1 n'avait pas pu être publiée. Son contenu est
  inclus dans la v0.9.2.

## [0.9.1] — Phase 8 (partie 2/3) : partage par le Wi-Fi local

### Ajouté
- **Partage par le Wi-Fi local** (application de bureau) : dans « Partager », choisissez « Wi-Fi local » ;
  Consolida affiche un **QR code**, un **lien** et un **code PIN de 6 chiffres** (montré une seule fois). Les
  téléphones et ordinateurs connectés au même Wi-Fi ouvrent le lien, saisissent le PIN et lisent les pages figées.
- **Sécurité** : la clé de déchiffrement voyage dans le lien et n'est jamais envoyée au serveur ; sans le bon PIN,
  rien n'est remis ; après **5 PIN faux, le partage est bloqué** pour tous jusqu'à son déblocage ; un lien expiré
  ou révoqué affiche « Lien expiré », y compris chez un lecteur déjà connecté (en 10 secondes au plus).
- **« Partages actifs »** : boutons **Révoquer** (avec confirmation) et **Débloquer**, **journal des accès** (date,
  appareil, ouvert, PIN faux, bloqué), statuts « Bloqué » et « Arrêté » (partage d'une session précédente).
- Journal d'audit : révocation, déblocage et blocage d'un partage.

### Corrigé
- Construction Windows : l'intégration du visualiseur de partage échouait (`pnpm` lancé sans interpréteur de
  commandes), ce qui avait empêché la publication de la Release v0.9.0.

## [0.9.1] (suite) — Nouvelle direction visuelle « Éditorial de cabinet » et finition de l'interface

### Modifié
- **Direction visuelle « Éditorial de cabinet »** (choisie le 06/12/2026 parmi trois maquettes) : fond papier chaud,
  encre profonde, accent encre bleue (remplaçable par la couleur du holding), surtitres et numéros de figure
  lie-de-vin ; thème sombre « encre sur charbon » conçu à part (fond charbon chaud, texte blanc papier, ocre).
- **Filets au lieu des cartes** : les blocs des tableaux de bord n'ont plus de boîte ni d'ombre, mais un filet d'encre
  au-dessus ; les angles deviennent presque droits partout.
- **Synthèse** : le titre-message passe en grand (40 px) au-dessus d'un filet d'encre ; les 6 indicateurs forment un
  seul bandeau entre deux filets, séparés par des filets fins ; les visuels sont numérotés « Fig. 1 » à « Fig. 4 » ;
  les messages clés sont numérotés en grands chiffres.
- **Écarts** : affichés en couleur sans fond de pastille ; nouvelle palette des graphes en « encres sur papier ».
- **Polices** : Inter avec son axe de taille optique pour l'interface et les chiffres ; **Source Serif 4** pour les
  titres du style Éditorial (police à empattements, exception à la règle C1 accordée le 06/12/2026).
- Exports PDF et PowerPoint : même palette d'encres.

### Ajouté
- **« Le chiffre qui remonte »** (touche signature) : quand on ouvre le détail d'un chiffre (carte de KPI, cellule du
  compte de résultat, top des écarts), il glisse jusqu'au panneau de remontée et ses lignes sources apparaissent
  l'une après l'autre sous lui. Désactivé si le système demande moins d'animations. Aucune nouvelle dépendance.
- **Le bandeau qui se replie** : quand on fait défiler la synthèse, un bandeau d'encre garde en vue le résultat net,
  son écart et les versions comparées.
- **Le flux du résultat** (Fig. 3) : un diagramme montre où va chaque dirham, du chiffre d'affaires au résultat net.
  Les flux sont calculés par le moteur (Rust) ; un clic sur un poste ouvre ses sources.
- **Le mode comité** : bouton « Présenter » sur la synthèse, en plein écran, une page par figure, au clavier
  (flèches, Espace, Échap).
- **Trois styles au choix**, chacun en clair et en sombre, dans le menu de l'avatar : « Éditorial de cabinet »
  (par défaut), « Instrument de précision » (graphite, chiffres en Geist Mono, surligneur lime) et « Grille suisse »
  (titre sur aplat vert forêt, très grands chiffres, écarts favorables en bleu et défavorables en orange).
- Nouvelles polices embarquées (licence OFL, accord du propriétaire du 06/12/2026) : Geist, Geist Mono,
  Source Serif 4.

### Corrigé
- **Mobile** : la barre d'onglets du bas ne masque plus la cellule ou le champ amené à l'écran (carte de chaleur).
- **Tableaux « Écarts les plus significatifs »** (synthèse) : les en-têtes ne se collent plus (« B2027ÉCART ») et les
  montants, écarts et pourcentages sont séparés par une gouttière ; « Écart % » tient sur une ligne.
- **Libellés tronqués** : les cartes de chiffres du budget pédagogique et les cartes de KPI passent le libellé sur
  deux lignes au lieu de le couper (« Heures d'enseignement », « Coût variable total ») ; les 6 cartes du budget
  pédagogique se rangent sur 2 lignes de 3 sur les écrans de moins de 1 400 pixels.
- **Graphe en cascade** : au-delà de 8 étapes (et sur téléphone), la cascade est dessinée à l'horizontale, une ligne
  par étape lue de haut en bas ; les libellés restent droits et entiers au lieu d'être penchés.
- **Messages clés** : quand aucun commentaire n'est marqué, le cadre affiche un état vide illustré, centré, avec un
  bouton vers l'analyse des écarts, au lieu d'une phrase perdue dans un grand cadre blanc.

## [0.9.0] — Phase 8 (partie 1/3) : partage par fichier HTML chiffré

### Ajouté
- **Bouton « Partager »** sur la synthèse, le compte de résultat et les tableaux de bord : chaque page est ajoutée
  avec ses filtres au prochain partage (20 pages au plus).
- **Fichier de partage HTML chiffré** : un seul fichier, lisible hors ligne dans n'importe quel navigateur (PC ou
  téléphone), ouvert avec un **code de 12 caractères** affiché une seule fois ; expiration au choix (1 heure,
  24 heures, 7 jours ou une date) ; noms remplacés par des codes par défaut. Les chiffres sont figés tels qu'ils
  étaient affichés.
- **Visualiseur** adapté au mobile : écran du code, écran « expiré », pages en onglets, tableaux réduits avec le
  détail d'une ligne au toucher, cascades, barres et courbes, thème clair et sombre.
- **Écran « Partages actifs »** : liste des partages, avec leur canal, leur auteur, leurs dates et leur statut.
- Journal d'audit : création de partage (le code n'est jamais enregistré).

## [0.8.2] — Phase 7 (partie 3/3) : recherche assistée et fichier de KPI JSON

### Ajouté
- **Recherche assistée de KPI** (page Indicateurs) : après consentement, recherches préparées par secteur
  (français et anglais) ouvertes dans le navigateur du système ; l'application n'émet elle-même aucun appel
  réseau, et seules les adresses de recherche Google construites par le moteur sont acceptées.
- **Fichier de KPI JSON** (`docs/KPI_FILE.md`) : modèle vierge, export des KPI personnalisés avec les groupes de
  postes qu'ils lisent, import avec aperçu (nouveau, identique, différent, invalide) et choix du remplacement
  élément par élément.

### Corrigé
- Application de bureau : l'enregistrement des exports PDF et PowerPoint était refusé.

## [0.8.1] — Phase 7 (partie 2/3) : éditeur de KPI, cibles et références

### Ajouté
- **KPI personnalisés** (Paramètres › KPI) : code, libellés, secteur, unité, sens favorable, formule et
  interprétation ; la formule est vérifiée pendant la saisie, avec la position de l'erreur ou la valeur obtenue
  sur les filtres des tableaux de bord.
- **Cibles et références** par KPI, pour toutes les entités ou pour une entité ; tolérance (±5 % par défaut) ;
  une cible en montant est annuelle et ramenée aux mois analysés.
- Cartes KPI : cible, statut (atteinte, non atteinte, dans ou hors tolérance) et référence externe avec sa source.
- Fiche KPI : tableau **par entité et par BU**, avec la cible de chaque entité (marge par filière).
- Groupes de postes modifiables dans Paramètres › KPI.

### Corrigé
- Après une modification des paramètres, les tableaux de bord affichent les valeurs recalculées.

## [0.8.0] — Phase 7 (partie 1/3) : langage de formules et bibliothèque de KPI

### Ajouté
- **Langage de formules des KPI** dans le moteur : familles, postes (ou préfixes), groupes de postes, soldes,
  inducteurs ; fonctions `REF`, `PREV` (N-1), `YTD`, `AVG`, `ABS`, `SAFE_DIV`, `DAYS`, `MONTHS` ; une division
  par zéro affiche « n.d. » ; une formule invalide est refusée avec un message clair et la position de l'erreur.
- **Bibliothèque de 69 KPI** validée (`docs/KPI_LIBRARY.md`) : 19 transversaux, 14 enseignement supérieur,
  12 santé, 6 pour chacun des secteurs services, commerce, industrie et immobilier.
- **Groupes de postes** (frais de scolarité, coût pédagogique, vacations, consommables médicaux, masse salariale
  soignante, produits des soins, charges variables…), préréglés pour les plans types et la démonstration.
- 21 nouveaux inducteurs au catalogue type (créances clients, places ouvertes, heures facturables, tickets,
  unités produites, loyers potentiels…).
- Fiche de chaque KPI : formule en clair et dans le langage des KPI, unité, sens favorable (ou lecture par
  rapport à une cible), données lues, source méthodologique.

### Modifié
- La page **Indicateurs (KPI)** est calculée à partir des fiches de la bibliothèque ; nouveaux indicateurs en
  montant (EBITDA, résultat d'exploitation, point mort, écart budgétaire).
- « Masse salariale par étudiant » et « par heure » remplacés par le **coût pédagogique** par étudiant et par
  heure d'enseignement.

## [0.7.2] — Phase 6 (partie 3/3) : export PDF

### Ajouté
- **Export PDF** (EX-E01) dans le menu « Exporter » : rapport A4 paysage au style cabinet.
- **Page de garde** (holding, logo, titre, périmètre, période, versions comparées, auteur, date, devise)
  et **sommaire** avec numéros de page.
- Une page par vue : titre-message, sous-titre, unité, **graphe vectoriel** ou tableau paginé,
  **source sous chaque visuel**, pied de page avec logo et « Page n sur N ».
- **Commentaires** de la version, des mois et du périmètre exportés en fin de rapport (auteurs remplacés
  par des codes si le masquage est actif).
- Exemples d'exports PDF et PowerPoint de la démonstration, et aperçus des pages PDF, joints à chaque
  Release.

### Corrigé
- Titres des versions 0.7.0 et 0.6.2 dans ce journal.

## [0.7.1] — Phase 6 (partie 2/3) : export PowerPoint

### Ajouté
- **Export PowerPoint** (EX-E02) dans le menu « Exporter » : page de garde, puis une diapositive par
  vue avec titre-message, sous-titre, unité, source, logo et numéro de page, aux couleurs du holding.
- **Graphes natifs modifiables** : cascades (synthèse, cascade des écarts), courbes (tendances), barres
  (axes transverses) ; données modifiables dans PowerPoint.
- **Tableaux natifs** paginés, chiffres en k MAD alignés à droite, soldes et totaux en gras.

### Corrigé
- Un nom de holding contenant « & » ne rend plus le fichier PowerPoint illisible.

## [0.7.0] — Phase 6 (partie 1/3) : export Excel des tableaux de bord

### Ajouté
- **Menu « Exporter »** sur les pages de tableau de bord (synthèse, compte de résultat, cascade des
  écarts, carte de chaleur, tendances, axes transverses, KPI, consolidation, reporting par poste,
  constructeur de vues).
- **Export Excel** (EX-E03) : feuille « Informations » (holding, auteur, date, devise, sommaire), un
  onglet par vue avec titre, sous-titre et source, montants en valeurs et formats, volets figés et
  filtres ; aucune formule ; neutralisation des injections de formules.
- **Droits et masquage** (EX-E04) : export réservé aux rôles autorisés (direction et auditeur exclus),
  périmètre de l'utilisateur respecté, chaque export inscrit au journal d'audit ; noms des personnes
  remplacés par des codes (`U01`…), option cochée par défaut.

## [0.6.2] — Phase 5 (complément) : éditeurs pédagogiques et comparateurs

### Ajouté
- **Descriptifs versionnés** (Hypothèses › Descriptifs) : lignes modifiables (année, semestre, module,
  heures par nature, semaines et valorisation des stages), ajout et suppression de lignes, **nouvelle
  version** par copie, renommage, suppression d'un descriptif qu'aucune promotion ne suit.
- **Rattachement des promotions** à un descriptif (Hypothèses › Effectifs).
- **Comparateur de descriptifs** (tableau de bord) : deux descriptifs d'une filière, année par année, à
  effectifs identiques ; totaux et écart sur les années communes ; années non décrites signalées.
- **Grille des taux horaires** : grades, rattachement, taux CM, TD et TP (« Non autorisé » possible),
  poids de chaque grade par filière.
- **Scénarios** : le scénario actif et des variantes, modifiés côte à côte (copier, renommer, rendre
  actif, supprimer) ; à l'import, toutes les lignes du tableau des scénarios d'Excel sont reprises.
- **Scénarios côte à côte** (tableau de bord) : indicateurs de chaque scénario et écarts par rapport au
  scénario actif, recalculés par le moteur.
- **Natures de séance** et **calendrier** du budget nominatif modifiables.

### Modifié
- Les hypothèses du scénario quittent l'onglet Paramètres pour l'onglet Scénarios.
- Les écarts des comparateurs sont calculés par le moteur, pas par l'interface.

### Corrigé
- Affichage mobile : la page Budget pédagogique ne déborde plus horizontalement.

## [0.6.1] — Phase 5 (partie 2/2) : passerelle, export Excel, hypothèses

### Ajouté
- **Contrôle de concordance à l'import** : les totaux calculés par Consolida sont comparés à ceux
  qu'Excel a mis en cache (`06_Synthèse`, `DASHBOARD`) ; les écarts sont listés cellule par cellule.
- **Passerelle vers le budget complet** (vue « Passerelle vers le budget ») : compte de chaque catégorie
  (vacations, retenue à la source, stages, surveillance, autres charges, permanents, frais de
  scolarité), calendrier mensuel et frais de scolarité paramétrables ; base des permanents décaissée ou
  valorisée choisie à la publication ; aperçu calculé par le moteur ; publication en lot d'import dans
  la version, l'entité et la BU choisies, qui remplace la précédente et s'annule d'un clic.
- **Export Excel** du budget pédagogique, en valeurs : paramètres, filières, taux, descriptifs,
  effectifs, volumes, valeur, synthèse (statistique) ; calendrier, enseignants, permanents,
  vacataires (nominatif).
- **Vue « Hypothèses »** : paramètres, scénario, effectifs, affectations en grille (recherche, lignes
  sans enseignant), enseignants ; le moteur recalcule à l'enregistrement.
- **Bascule d'une filière au nominatif** : les descriptifs deviennent des lignes d'affectation à
  compléter.

### Sécurité
- Export, hypothèses et passerelle réservés aux rôles qui voient les salaires (loi 09-08) ; chaque
  export, modification, bascule et publication est journalisé (sans les montants individuels).
- Export : textes neutralisés contre l'injection de formules ; enseignants désignés par leur code.

## [0.6.0] — Phase 5 (partie 1/2) : budget pédagogique sur le moteur

### Ajouté
- **Moteurs pédagogiques** (méthode statistique et méthode nominative), réimplémentés à partir des
  onglets de saisie des classeurs de référence : **0 écart** sur les 303 valeurs attendues (Santé et
  Architecture, scénarios de `COÛT PÉDAGOGIQUE` compris).
- **Import d'un classeur de référence** (Métiers › Budget pédagogique) : la méthode est reconnue
  automatiquement ; le classeur précédent de la même méthode est remplacé ; import et suppression
  journalisés (nom du fichier seulement).
- **Page D08 sur le moteur** : coût par filière, nature, maquette et promotion (statistique) ; décaissé
  ou valorisé, scénarios « semi-permanents passés vacataires », coût complet par promotion, service des
  permanents, vacataires, coût par nature (nominatif) ; filtres promotion et semestre ; avertissements
  avec leur ligne source.
- Démonstration : deux classeurs pédagogiques générés (Santé et Architecture).

### Sécurité
- Importer un classeur et voir le détail par enseignant exigent le droit « Voir les salaires » (loi 09-08) ;
  les autres rôles voient les agrégats.
- Limites de taille à l'import (onglets, lignes, colonnes, longueur des cellules).

## [0.5.2] — Phase 4 (partie 3/3) : KPI sectoriels, reporting par poste, constructeur de vues

### Ajouté
- **KPI sectoriels (D07)** : 15 indicateurs calculés par le moteur, regroupés par secteur (tous
  secteurs, enseignement supérieur, santé), avec la valeur, la référence, l'écart et la tendance
  mensuelle ; fiche de chaque indicateur (formule, interprétation, source, données lues) ; liste des
  indicateurs non calculables et des inducteurs à importer.
- **Reporting par poste (D12)** : un poste ou une famille dans tous ses détails (par poste, entité, BU,
  axe et mois), avec la remontée aux lignes sources ; le poste choisi est inscrit dans l'adresse.
- **Constructeur de vues (D11)** : lignes (1 ou 2 dimensions), colonnes (mesures ou mois), familles,
  visuel (tableau, barres, courbes, cascade, carte de chaleur) ; **vues enregistrées** dans le fichier
  projet, renommables et supprimables, journalisées.
- **Palette de commandes complète** : entités et BU (change le périmètre), postes (ouvre leur reporting),
  version comparée, vues enregistrées, en plus des pages et des actions.
- Démonstration : heures d'enseignement, lits, journées d'hospitalisation et admissions.

### Modifié
- Sur téléphone, l'onglet **KPI** remplace « Pédago » (le budget pédagogique reste dans « Plus »).
- Un écart arrondi à zéro s'affiche « 0,0 pts » au lieu de « −0,0 pts ».

### Corrigé
- Sur téléphone, la Synthèse débordait légèrement en largeur, ce qui décalait la barre d'onglets.

## [0.5.1] — Phase 4 (partie 2/3) : écarts en cascade, carte de chaleur, tendances, axes, contrôles

### Ajouté
- **Cascade des écarts (D03)** : du résultat net de la référence à celui de la version analysée, par
  poste, par entité ou par effet (volume, mix, prix, autres postes) ; variante **atterrissage** sur
  l'exercice complet (réalisé à date + budget restant). Chaque étape remonte à ses lignes sources.
- **Carte de chaleur des écarts (D04)** : postes × entités (ou × BU), couleur selon les seuils de
  matérialité (au-delà du seuil, au-delà de 2 × le seuil), tri par colonne, clic sur une case pour voir
  ses lignes.
- **Tendances et atterrissage (D05)** : 12 ou 24 mois glissants pour le résultat net, le chiffre
  d'affaires, l'EBITDA et les charges de personnel ; projection de fin d'exercice avec une **zone
  d'incertitude** (minimum et maximum des méthodes budget restant, tendance, N-1).
- **Axes transverses (D06)** : chiffre d'affaires, résultat et marge par valeur d'axe, nuage marge ×
  taille, couverture des marges signalée, indicateur par unité d'inducteur.
- **Contrôles et qualité (D09)** : 7 contrôles (réciprocité intragroupe, couverture des BU, lignes « à
  classer », imports en anomalie, versions non validées, commentaires manquants, intégrité du journal
  d'audit), chacun avec son statut et son détail.

### Modifié
- **Analyse des écarts** suit désormais la barre de filtres commune (période, versions, périmètre).
- L'onglet « Écarts » de la barre mobile ouvre la cascade des écarts.

### Corrigé
- Sur téléphone, une barre de choix trop large faisait défiler toute la page horizontalement.

## [0.5.0] — Phase 4 (partie 1/3) : premiers tableaux de bord sur les vrais chiffres

### Ajouté
- **Barre de filtres commune** : période (mois, cumul, exercice ou libre), version analysée et référence,
  année précédente (N-1), périmètre, mode, répartition et unité. Les choix sont inscrits dans l'adresse :
  un lien copié rouvre exactement la même vue.
- **Synthèse pour la direction (D01)** calculée par le moteur : 6 indicateurs avec mini-courbes, cascade
  du résultat net par ligne ou par entité, 5 écarts défavorables et 5 favorables, messages clés.
- **Compte de résultat par soldes intermédiaires de gestion (D02)** : du chiffre d'affaires au résultat
  net, détail par poste, entité et BU, colonnes N-1 et atterrissage, couverture des marges.
- **Titres-messages** rédigés automatiquement à partir des chiffres, modifiables par les contrôleurs
  groupe (modification journalisée, retour au titre généré en un clic).
- **Mention de source** sous chaque visuel : versions, numéros de lots, date d'extraction.
- **Remontée jusqu'à la ligne importée** depuis une carte, un écart ou une cellule, avec fil d'Ariane
  et retour : fichier, onglet, ligne, auteur et date de l'import.

### Modifié
- Un projet sans montants affiche désormais un état vide illustré sur la Synthèse et le Compte de
  résultat (et non plus les chiffres de démonstration).

### Corrigé
- L'en-tête du tableau du compte de résultat masquait les premières lignes.

## [0.4.1] — Phase 3 (partie 2/2) : analyse des écarts et circuit de validation

### Ajouté
- **Écran Pilotage › Analyse des écarts** : écart par famille et par poste entre deux versions, coloré
  selon son effet sur le résultat (favorable ou défavorable), en valeur et en %, avec le signal
  « au-dessus du seuil ».
- **Volume, mix et prix** pour les produits liés à un inducteur d'activité (frais de scolarité et
  effectifs, par exemple) : les trois effets s'additionnent exactement à l'écart.
- **Atterrissage** de l'exercice : réalisé + budget restant, réalisé + tendance (moyenne des 3 derniers
  mois, modifiable) ou atterrissage saisi, avec un choix poste par poste.
- **Écran Données › Versions et validation** : brouillon → soumis → validé → verrouillé par entité ;
  commentaire obligatoire sur les postes au-dessus du seuil avant validation ; verrouillage quand tout est
  validé ; déverrouillage avec motif ; duplication d'une version avec ses données.
- **Commentaires** en fil sur chaque poste, réponses de la direction, **messages clés** pour la direction.
- Plan de postes : champ « Inducteur d'activité ». Versions : champ « Version de référence ».

### Sécurité
- Toute tentative d'écriture sur une version verrouillée (modification, suppression, import, annulation
  de lot, changement de statut) est refusée et inscrite au journal d'audit.

## [0.4.0] — Phase 3 (partie 1/2) : moteur de consolidation

### Ajouté
- **Moteur de consolidation** dans le cœur : périmètres (holding, entités, regroupements), conversion des
  devises tracée, agrégation ou consolidation, éliminations intragroupe avec **tableau de réciprocité** et
  ligne « Écart de réciprocité intragroupe », **répartitions en cascade** des BU support sur la ligne
  « Charges de structure réparties », **couverture des marges** (BU avec charges seules ou produits seuls
  exclues de la marge et signalées), lignes « à classer » comptées.
- **Écran Pilotage › Consolidation** : compte de résultat par famille et poste, une colonne par version
  (3 au plus), onglets Réciprocité et Répartitions, points d'attention (taux manquant, clé vide), et
  **remontée de chaque montant** jusqu'au lot d'import, à la ligne du fichier et au taux appliqué.
- Type de taux de change par version (Référentiels › Versions).
- La démonstration contient de vrais montants importés (budget, réalisé, réalisé N-1) et des inducteurs.
- Tests : invariants comptables vérifiés sur des groupes aléatoires (proptest), test de performance sur
  1 million de montants (moins de 1,5 s).

## [0.3.1] — Phase 2 (partie 2/2) : profils, modèles Excel, inducteurs, taux et structure

### Ajouté
- **Type d'import** à choisir en tête de l'écran Import : montants, inducteurs, taux de change, entités,
  business units.
- **Import des inducteurs** (effectifs, heures, lits…) avec l'assistant en 9 étapes ; un inducteur de flux
  donné par trimestre est réparti sur ses mois, un inducteur de niveau est recopié sur chaque mois.
- **Profils d'import** : mémorisez les réglages d'un fichier ; un fichier au même en-tête est reconnu et
  pré-rempli. Nouvel onglet « Profils ».
- **Import des taux de change, des entités et des business units**, contrôlé ligne à ligne (création ou
  mise à jour), tout ou rien.
- **Modèles Excel** vierges à télécharger pour chaque type d'import, avec un onglet d'aide.
- Test de performance : 100 000 lignes importées en quelques secondes (seuil : 30 s).
- Trois fichiers de test fictifs de plus dans `fixtures/import/`.


### Modifié
- Une nouvelle entité commence son exercice en **juillet** par défaut (assistant de démarrage, qui propose
  maintenant ce choix, et page Structure).
- Intégration continue plus économe (quota gratuit de GitHub) : tests uniquement sur les Pull Requests, rien pour la
  documentation seule, Release limitée aux captures, une seule application macOS universelle pour la version officielle.

## [0.3.0] — Phase 2 (partie 1/2) : import du budget, du réalisé et de l'atterrissage

### Ajouté
- **Assistant d'import en 9 étapes** sur un vrai fichier Excel (.xlsx, .xlsm, .xls), OpenDocument (.ods) ou
  CSV : fichier, onglet et zone, orientation, colonnes, contexte, correspondance des postes, contrôles,
  aperçu, validation **Ajouter** ou **Remplacer**.
- Détection automatique de la ligne d'en-tête (même sous un titre), des mois en colonnes, en lignes ou dans
  une colonne de période, en français et en anglais ; trimestres, semestres et années répartis sur leurs mois.
- Formats de nombre marocains : « 1 234,50 », « (12 000) », « 5 000 DH », « 1.234,50 », signe en fin.
- **Correspondance mémorisée** : « Relier » crée une règle de l'entité, réutilisée aux imports suivants ;
  suggestions d'après le libellé et le code.
- **Contrôles** localisés (ligne, colonne, valeur lue) et rapprochement avec la ligne « Total » du fichier.
- **Historique des imports** : détail de chaque lot, trace de chaque montant jusqu'à sa ligne d'origine,
  annulation (les montants remplacés sont rétablis).
- Onglet **Référentiels › Versions** (budget initial, budget révisé, réalisé, atterrissage, scénario).
- Fichiers de test fictifs « difficiles » dans `fixtures/import/`.

### Modifié
- Axes transverses : les champs « Valeurs » ont des titres « Code » et « Libellé » et des exemples.

### Sécurité
- Le fichier est lu sur l'ordinateur, jamais envoyé ; 100 Mo au plus ; protection contre les fichiers
  « bombes » ; formules jamais recalculées (une formule saisie comme texte est refusée comme montant) ; macros
  ignorées. Tout est revérifié par le cœur de calcul, réservé aux rôles autorisés, limité à leur périmètre et
  journalisé ; un fichier déjà importé est signalé.

## [0.2.3] — Plusieurs modèles de plan de postes pour un groupe multi-secteurs

### Ajouté
- Plan de postes : plusieurs modèles peuvent être cochés et importés ensemble, dans l'assistant (modèles des
  secteurs présents pré-cochés) et dans **Référentiels › Plan de postes** (bouton « Importer des modèles »).

### Corrigé
- Les modèles « Enseignement supérieur » et « Clinique » réutilisaient les mêmes codes pour des postes
  différents ; combinés, des postes étaient perdus. Ils reposent désormais sur la structure du CGNC, avec des
  codes propres à chaque secteur, et se combinent sans perte entre eux et avec le CGNC simplifié.

## [0.2.2] — Phase 1 (partie 2/2) : paramétrage complet et assistant de démarrage

### Ajouté
- Page **Référentiels** (9 onglets) : holding (logo, couleur appliquée à toute l'interface, délai de
  verrouillage, traitement des lignes sans correspondance), **plan de postes** en arbre avec 4 modèles,
  **règles de correspondance** par entité avec aperçu sur des lignes collées, **devises et taux** avec import
  d'un tableau collé contrôlé ligne par ligne, **unités d'inducteurs** et modèles par secteur, **seuils de
  significativité**, **clés de répartition** en cascade, **flux intragroupe**, **axes transverses** (matrice
  BU × axes, modification en masse) et **regroupements d'entités**.
- **Assistant de premier paramétrage** à l'ouverture d'un nouveau projet : holding, entités, BU, plan de
  postes (modèle proposé selon le secteur), utilisateurs. Chaque étape peut être passée.
- Conversion automatique des fichiers v0.2.0/v0.2.1 au nouveau format, après une sauvegarde
  « Avant conversion du format ».

### Sécurité
- Toute modification des référentiels est réservée aux rôles Administrateur et Contrôleur groupe, contrôlée
  par le cœur de calcul et inscrite au journal d'audit ; les autres rôles voient les référentiels en lecture
  seule.

## [0.2.1] — Correctif : écran blanc au lancement de l'application Windows

### Corrigé
- L'application de bureau restait bloquée sur une page blanche. La protection « prototypes gelés » de Tauri
  (qui empêche toute modification malveillante des objets de base du JavaScript) faisait échouer la
  bibliothèque de graphiques ECharts dès son chargement. ECharts est corrigé localement (une ligne), la
  protection reste active.
- Les tests de l'interface tournent désormais avec la même protection que l'application de bureau : ce type de
  panne est détecté avant toute livraison.
- Les opérations longues (dérivation du mot de passe, ouverture de fichier, sauvegarde) ne figent plus la
  fenêtre.

## [0.2.0] — Phase 1 (partie 1/2) : fichier projet chiffré et sécurité

### Ajouté
- **Fichier projet `.cbh` chiffré** (SQLCipher) : illisible sans mot de passe ni clé de récupération ; aucun nom
  d'entité ou d'utilisateur n'apparaît en clair dans le fichier. Mots de passe protégés par Argon2id.
- **Création de projet** en 3 étapes : holding, compte administrateur (12 caractères minimum, jauge de robustesse,
  générateur), puis **clé de récupération** affichée une seule fois, à imprimer, avec case « J'ai conservé ma
  clé » obligatoire.
- **Connexion** : délai croissant après chaque erreur (1 s, 2 s, 4 s… jusqu'à 5 minutes), **verrouillage
  automatique après 10 minutes** d'inactivité (paramétrable), récupération par la clé, changement de mot de
  passe obligatoire après une réinitialisation.
- **Utilisateurs, rôles et périmètres** : 6 rôles du cahier des charges, périmètre par entité ou par BU ; les
  menus et boutons interdits sont masqués, et le cœur refuse (et journalise) toute tentative.
- **Journal d'audit infalsifiable** (chaque entrée contient l'empreinte de la précédente) avec bouton
  « Vérifier l'intégrité ».
- **Sauvegardes** automatiques toutes les 3 minutes en cas de modification, rotation (toutes celles de la
  dernière heure, une par heure sur 24 h, une par jour sur 30 jours, une par mois sur 12 mois), sauvegardes
  nommées, restauration (avec une sauvegarde de l'état courant avant), choix du dossier.
- **Structure modifiable** : ajout et modification des entités et des BU (codes validés, modifications
  journalisées).
- **Données de démonstration** ouvertes d'un clic, avec 5 comptes (un par rôle) pour tester les droits.

### Modifié
- Au lancement, un écran d'accueil propose : créer un projet, ouvrir un projet (ou un projet récent), ouvrir
  les données de démonstration.
- Bibliothèque `zip` mise à jour (version 9), qui corrige 6 failles connues des versions précédentes.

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
