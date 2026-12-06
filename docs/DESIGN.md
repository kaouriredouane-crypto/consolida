# DESIGN — Consolida : charte de l'interface et des restitutions

> Objectif validé par le propriétaire : **un design premium et moderne, qui ne fasse pas « logiciel SaaS générique »**.
> **Direction retenue le 06/12/2026 : « Éditorial de cabinet »** (choisie par le propriétaire parmi trois maquettes de la page Synthèse). Toute l'application, et pas seulement les tableaux de bord, adopte la grammaire d'un rapport de cabinet imprimé : papier chaud, encre profonde, filets au lieu de cartes, titres-messages en grand, figures numérotées. Elle remplace l'ancien registre « logiciel moderne et épuré » (Linear, Stripe, Vercel) et ses cartes bordées.
> La phase 0 bis produit la charte et une maquette cliquable, que le propriétaire **valide avant tout développement fonctionnel**. Les phases suivantes sont comparées à cette maquette par des captures automatiques.

---

## 1. Principes

1. **Calme et précision.** Beaucoup d'espace, une hiérarchie typographique nette, une seule couleur d'accent pour l'interaction (encre bleue) et une marque éditoriale (lie-de-vin) réservée aux surtitres et aux numéros de figure. Le chiffre est le héros.
2 bis. **Filets, pas de boîtes.** On sépare par des filets (1 px `--border`, ou 1 à 2 px `--rule-strong` pour ouvrir une section), pas par des cartes ombrées. Une section de tableau de bord commence par un filet d'encre, puis « Fig. n », puis le titre-message.
2. **Un écran = une intention.** Une action principale visible par écran ; les actions secondaires dans des menus.
3. **Le message avant la donnée.** Sur les tableaux de bord, chaque visuel a un **titre qui énonce le message** et une mention de source et de périmètre.
4. **Rien n'est gratuit.** Pas de dégradé décoratif, pas d'ombre lourde, pas d'icône sans fonction, pas de 3D, pas de camembert de plus de 4 parts.
5. **Rapide, ou qui en a l'air.** Squelettes de chargement, transitions courtes, mises à jour optimistes quand c'est sûr.
6. **Cohérence absolue.** Tout passe par les jetons (§2) et les composants (§5). Aucune valeur de couleur ou d'espacement écrite en dur dans les composants.

## 2. Jetons de design (variables CSS ; Tailwind est configuré pour les utiliser)

### 2.1 Couleurs — thème clair (« papier »)
| Jeton | Valeur | Usage |
|---|---|---|
| `--bg` | `#F4EFE5` | fond de l'application (papier chaud) |
| `--surface` | `#FAF7F0` | panneaux, champs, fenêtres (papier plus clair) |
| `--surface-2` | `#ECE5D7` | zones secondaires, survol, sélection de menu |
| `--border` | `#D9CFBD` | filets fins (1 px) |
| `--rule-strong` | `#18160F` | filets d'encre qui ouvrent une section, bandeau de KPI |
| `--text` | `#18160F` | texte principal (encre) |
| `--text-2` | `#48433A` | texte secondaire |
| `--text-3` | `#6B6457` | indications, sources (AA sur `--bg` et `--surface`) |
| `--accent` | `#1F3A5C` (encre bleue, **remplaçable par la couleur du holding**) | action principale, sélection, série principale |
| `--accent-soft` | accent à 10 % | fonds de sélection |
| `--kicker` | `#7A2E1F` (lie-de-vin) | surtitres, « Fig. n », numéros des messages clés ; **jamais pour une donnée** |
| `--positive` | `#2E6A3E` | écart favorable |
| `--positive-text` | `#2A6139` | écart favorable en petit texte (décision du 30/11/2026, contraste AA) |
| `--negative` | `#A8321D` | écart défavorable (rouge brique sobre) |
| `--negative-text` | `= --negative` | écart défavorable en petit texte, messages d'erreur (v0.9.3 ; AA vérifié par axe-core dans les 3 styles) |
| `--warning` | `#9A6A14` | alerte de seuil |
| `--focus` | accent à 45 %, anneau de 2 px | focus clavier |

L'accent est une encre **bleue**, et non lie-de-vin, pour qu'une sélection ne se lise jamais comme un écart défavorable.

### 2.2 Couleurs — thème sombre (« encre sur charbon », **conçu spécifiquement**, pas une inversion)
| Jeton | Valeur |
|---|---|
| `--bg` | `#16140F` (charbon chaud) |
| `--surface` | `#1C1913` |
| `--surface-2` | `#26221B` |
| `--border` | `rgba(239,232,219,0.13)` |
| `--rule-strong` | `#EFE8DB` |
| `--text` | `#EFE8DB` (blanc papier) |
| `--text-2` | `#C2B9A8` |
| `--text-3` | `#9A9180` |
| `--accent` | `#9DB6D8` (encre bleue éclaircie, AA garanti) |
| `--kicker` | `#D4B06A` (ocre) |
| `--positive` / `--negative` / `--warning` | `#86C095` / `#EB8B74` / `#E0B45C` |

Couleur du holding : l'accent est **dérivé automatiquement** (variantes survol et sombre) et son contraste est **vérifié** contre les surfaces papier et charbon. S'il est insuffisant, on l'ajuste en luminosité (espace OKLCH).

### 2.3 Palette des graphes
- **Séries catégorielles** (8 encres sur papier, différenciées aussi par la luminosité) : `#1F3A5C, #2F6F73, #B07A1E, #7A2E1F, #6B7A2A, #6B3E66, #8A8172, #C2A878` ; thème sombre : `#9DB6D8, #6FB5B8, #E0B45C, #E08F7A, #A9BA62, #B58AB0, #A39A8A, #D9C59A`.
- **Séries de référence** (budget, N-1) : **gris** (`--text-3`) en pointillé ou en barre claire ; le réalisé est en accent.
- **Écarts** : `--positive` et `--negative` **uniquement** pour les écarts, jamais pour des catégories.
- **Carte de chaleur** : palette divergente (négatif → neutre → positif) centrée sur 0, avec des paliers alignés sur les seuils de significativité.

### 2.4 Typographie
- Police **Inter** (variable, embarquée, **avec l'axe de taille optique** `opsz` : les grands titres prennent automatiquement la coupe « Display », plus serrée), avec les fonctions OpenType `tnum`, `cv11` et `ss01` ; **chiffres à largeur fixe partout où il y a des montants**. Geist et Geist Mono servent au style « Instrument de précision » (§2.6).
- **Titres** (titre-message, titre de page, titres de section) : **Source Serif 4** (variable, axe optique, OFL, exception C1 du 06/12/2026) dans le style « Éditorial de cabinet » ; interlettrage −0,012 em, graisse 600. Les chiffres et l'interface restent en Inter. Classe utilitaire `title-face` (variables `--font-title` et `--title-tracking`).
- Une seule police à empattements, Source Serif 4, et seulement pour les titres : jamais pour un chiffre, un tableau ou un libellé d'interface.
- Échelle (px / hauteur de ligne / graisse) : titre-message 40/46/600, interlettrage −0,025 em · titre 1 28/34/600 · titre 2 20/26/600 · titre 3 16/22/600 · corps 14/20/400 · petit 13/18/400 · légende 12/16/500 (majuscules espacées de 0,08 em) · surtitre (`kicker`) 12/16/600, majuscules espacées de 0,14 em, en `--kicker` · chiffre de KPI 32/36/600 en `tnum`, interlettrage −0,03 em.

### 2.5 Espacement, rayons, ombres, mouvement
- Grille de 4 px ; espacements autorisés : 4, 8, 12, 16, 20, 24, 32, 40, 48, 64.
- Rayons : presque droits, 2 (champs, puces), 3 (boutons), 4 (fenêtres et panneaux). Les avatars restent ronds.
- Ombres : **aucune** sur les blocs de contenu. Les éléments flottants (menus, infobulles, fenêtres) ont un filet `--border` et une ombre douce `0 12px 32px rgba(24,22,15,.14)`. Thème sombre : filet clair, ombre plus profonde.
- Mouvement : 120 à 200 ms, `cubic-bezier(.2,.8,.2,1)` ; on respecte `prefers-reduced-motion`.
- Densité : `Confortable` (défaut) et `Compacte` (tableaux : lignes de 32 px au lieu de 40 px), au choix dans les réglages.

### 2.6 Styles au choix (décision du propriétaire du 06/12/2026)
Chaque utilisateur choisit son style dans le menu de son avatar (ou par la palette de commandes) ; le choix est gardé sur son ordinateur. Chaque style existe en clair et en sombre. L'attribut `data-style` de `<html>` vaut `editorial`, `instrument` ou `swiss` ; `tokens.css` redéfinit les jetons par style.
- **Éditorial de cabinet** (défaut) : tout ce qui précède.
- **Instrument de précision** : graphite, coins droits, interface en Geist et **chiffres en Geist Mono** ; les surtitres (« Fig. n ») sont surlignés au marqueur lime (`--mark`) ; l'élément de menu actif est plein (encre en clair, clair en sombre). Clair : fond #E9E9E5, panneau #F8F8F5, encre #121312, marqueur #DDF54A. Sombre : fond #0B0C0B, panneau #111311, encre #E8EAE5, marqueur et accent #C9EF2E.
- **Grille suisse** : coins droits, chiffres de KPI à 48 px (36 px sur mobile), titre-message sur un **aplat vert forêt** (`--hero-bg` #123B2F en clair, #1B5241 en sombre). **Favorable en bleu, défavorable en orange** (lisible par les daltoniens), propre à ce style : #1C5DB5 / #B04B15 en clair, #76ACF5 / #F39D62 en sombre.
- La couleur de la holding, si elle est définie, remplace l'accent dans tous les styles.
- Les contrastes AA de chaque style sont vérifiés par `tokens.test.ts`.

## 3. Disposition générale (PC)

```
┌──────────┬───────────────────────────────────────────────────────────────┐
│          │ Barre de filtres commune (56 px) : Période · Versions ·       │
│  Menu    │ Périmètre · Mode [Agrégation | Consolidation] · Répartition · │
│ latéral  │ Unité · ⌘K                                    [avatar] [🔒]   │
│ 248 px   ├───────────────────────────────────────────────────────────────┤
│ repliable│ Fil d'Ariane                                                  │
│ (64 px)  │ Titre de page (H1) + sous-titre (périmètre, version, date)    │
│          │                                                               │
│ Sections │ Contenu : grille de 12 colonnes, marges de 32 px, écarts      │
│ - Accueil│ de 24 px                                                      │
│ - Tableaux│                                         ┌─────────────────┐  │
│ - Import │                                          │ Panneau latéral │  │
│ - Pédago │                                          │ de détail       │  │
│ - KPI    │                                          │ (480 px)        │  │
│ - Partage│                                          └─────────────────┘  │
│ - Admin  │                                                               │
│ [holding]│                                                               │
└──────────┴───────────────────────────────────────────────────────────────┘
```
- Le menu latéral affiche le logo et le nom du holding en haut, et le sélecteur de fichier projet en bas.
- Le détail (remontée vers la source, commentaires, aide d'un KPI) s'ouvre dans un **panneau latéral à droite**, pas dans une fenêtre modale. Les fenêtres modales sont réservées aux confirmations et aux assistants.
- La palette de commandes (⌘K / Ctrl+K) est accessible partout.

## 4. Mise en forme des nombres
- Format marocain et français : séparateur de milliers = espace fine insécable (U+202F), virgule décimale.
- Abréviations : `30,7 M MAD`, `412 k MAD` ; la valeur exacte s'affiche au survol et dans le panneau de détail.
- Négatifs : **entre parenthèses** `(1 250 000)`, en `--negative` uniquement s'il s'agit d'un écart ; un montant de charge n'est pas rouge par nature.
- Pourcentages : 1 décimale (`4,2 %`) ; points de pourcentage pour les écarts de taux (`-6,4 pts`).
- Écarts : flèche ▲▼ + couleur selon **favorable ou défavorable** (pas selon le signe).
- « n.d. » pour une valeur non calculable, avec une infobulle qui explique pourquoi (par exemple une division par zéro, ou un inducteur manquant).

## 5. Composants (shadcn/ui personnalisés)
- **Boutons** : principal (accent plein), secondaire (contour), fantôme, destructif ; hauteurs 32 et 36 px ; icône Lucide 16 px.
- **Champs** : libellé au-dessus, aide en dessous, erreur en ligne ; montants alignés à droite.
- **Bloc de section** (`Card`, `ChartFrame`) : pas de boîte ni d'ombre ; un filet d'encre au-dessus, le surtitre « Fig. n » (tableaux de bord), le titre-message, le sous-titre, le contenu, la mention de source sous un filet fin.
- **Bandeau de KPI** : les indicateurs forment une seule bande entre deux filets d'encre, séparés par des filets fins verticaux (et horizontaux entre deux rangées). Chaque cellule : libellé (légende en majuscules), valeur (32 px, chiffres fixes), écart en couleur (▲▼ + valeur et %, sans fond de puce), mini-courbe sur 12 mois (budget en pointillé, réalisé en accent), lien « Détail ». Sur mobile, les cellules défilent horizontalement, chacune sous un filet d'encre.
- **Titre-message de page** : 40 px, sous lui un filet d'encre de 2 px qui ouvre la page.
- **Touche signature « Le chiffre qui remonte »** (décision du propriétaire du 06/12/2026) : quand on ouvre la remontée depuis un chiffre (carte de KPI, cellule du compte de résultat, ligne du top des écarts), ce chiffre glisse jusqu'à sa place dans l'en-tête du panneau (valeur, référence ou écart), puis les lignes sources apparaissent l'une après l'autre sous lui. 480 ms pour le vol, 30 ms entre deux lignes, rien du tout si l'utilisateur a demandé moins d'animations (`prefers-reduced-motion`). Fait avec l'API d'animation du navigateur, sans dépendance. Le balisage : `data-flight-origin` (`value`, `reference`, `variance`) sur le chiffre, `data-flight-scope` sur son conteneur cliquable.
- **Touche signature A, « Le bandeau qui se replie »** : quand le titre-message sort de l'écran, un bandeau d'encre collant le remplace sous la barre du haut : résultat net, écart, versions comparées (et le titre-message sur grand écran).
- **Touche signature B, « Le flux du résultat »** (Fig. 3 de la Synthèse) : diagramme de flux du chiffre d'affaires au résultat net, où chaque dirham va. Les flux sont calculés dans `consolida-core` (`dashboard/flows.rs`, conservation à chaque nœud) ; l'interface ne fait que les dessiner. Clic sur un nœud : remontée aux sources.
- **Touche signature C, « Le mode comité »** : bouton « Présenter », plein écran, une page par figure (couverture, KPI, cascade, flux, écarts), flèches et Espace pour avancer, Échap pour sortir ; les chiffres restent cliquables.
- **Tableau financier** : en-tête collant, première colonne figée, lignes dépliables (chevron), **lignes de sous-totaux en graisse 600 avec un filet supérieur**, colonnes d'écart colorées, survol de ligne en `--surface-2`, sélection de cellule → panneau de détail, menu de colonne (trier, masquer, figer).
- **Puces de statut** : Brouillon (gris), Soumis (bleu), Validé (vert), Verrouillé (graphite avec un cadenas).
- **États vides** : illustration linéaire monochrome (SVG maison, simple, aux couleurs des jetons), titre, une phrase, une action principale.
- **Squelettes** : formes qui reprennent exactement la mise en page finale, avec une animation douce de 1,2 s.
- **Notifications** : en bas à droite, 4 s, avec une action d'annulation quand c'est pertinent.
- **Assistant** (import, création de projet) : étapes à gauche, contenu au centre, aperçu à droite, et le pied de page Précédent / Suivant toujours visible.

## 6. Règles éditoriales des tableaux de bord (registre « cabinet »)
1. **Titre qui énonce le message** (phrase, 90 caractères au maximum), généré à partir des données, puis modifiable. Exemple : « Le chiffre d'affaires dépasse le budget de 3,1 % grâce aux effectifs de Médecine (+120 étudiants) ».
2. **Sous-titre** : la mesure, l'unité, la période et le périmètre (« Chiffre d'affaires, M MAD, cumul à fin septembre 2027, Groupe, consolidé »).
3. **Mention de source** sous chaque visuel : « Source : Consolida, version Budget révisé 1 et Réalisé, lots #12 à #18, extraction du 27/11/2026 ».
4. **Annotations directes** sur les graphes (étiquettes en bout de barre, valeur du dernier point) plutôt qu'une légende lointaine ; légende seulement s'il y a plus de 2 séries.
5. **Axes discrets** : pas de grille verticale, une grille horizontale très légère, une ligne de base à 0 marquée.
6. **Graphe en cascade** : barres de départ et d'arrivée en graphite, hausses en `--positive`, baisses en `--negative` (selon l'effet sur le résultat), connecteurs fins, étiquettes de valeur sur chaque barre, un regroupement « Autres » au-delà de 8 éléments.
7. **Ordre** : du plus important au moins important (tri par valeur absolue de l'écart), sauf pour l'ordre naturel (les mois, les SIG).
8. **Un graphe = une question.** Pas de double axe, sauf pour volume × prix, et alors clairement annoté.
9. **Tableaux** : chiffres alignés à droite, unités dans l'en-tête et non dans les cellules, au plus 7 colonnes de chiffres visibles sans défilement.
10. Les **exports PDF et PowerPoint** reprennent la même grammaire (titre-message, sous-titre, source, numéro de page, logo discret en pied de page) et la même palette d'encres.
11. **Figures numérotées** : chaque visuel d'un tableau de bord porte un surtitre « Fig. n » (en `--kicker`), dans l'ordre de lecture ; les messages clés sont numérotés de la même façon.

## 7. Écrans de la maquette cliquable (phase 0 bis)
Construite avec les **vrais composants et jetons** (elle devient la base du code), avec les données de démonstration, et livrée en **fichier HTML unique** (`vite-plugin-singlefile`) que l'on peut ouvrir en double-cliquant, ainsi qu'en captures PNG.

1. **Accueil et synthèse pour la direction** : cartes de KPI, messages clés, mini-cascade, top des écarts.
2. **Assistant d'import** (étapes 3 à 6) : détection de l'orientation, correspondance des colonnes, correspondance des postes avec suggestions.
3. **Compte de résultat consolidé** : tableau financier dépliable, bascule agrégation / consolidation, ligne de couverture, panneau de remontée ouvert sur une cellule.
4. **Budget pédagogique** : vue d'une filière (heures, groupes, valeur), comparaison des scénarios, comparaison de l'ancien et du nouveau descriptif.
5. **Paramétrage de la structure** : arbre Holding > Entités > BU, matrice des axes transverses, fiche d'une entité.
6. **Mobile** (390 × 844) : synthèse pour la direction et graphe en cascade.

Chaque écran est livré en thème clair **et** sombre, et la palette de commandes est démontrée.

## 8. Mobile et visualiseur de partage
- Navigation par **onglets en bas d'écran** (Synthèse, Résultat, Écarts, KPI, Plus).
- Cartes de KPI que l'on fait **défiler horizontalement** ; graphes en pleine largeur, hauteur de 240 px ; tableaux réduits à 3 colonnes (Réalisé, Écart, Écart %), le reste dans une fiche détaillée.
- Zones tactiles d'au moins 44 px ; pas de survol nécessaire ; la valeur exacte s'affiche au toucher.
- Le visualiseur affiche un bandeau discret « Lecture seule · expire le … ».

## 9. Checklist de finition (une case non cochée = écran non terminé)
- [ ] Jetons uniquement (aucune couleur ni aucun espacement en dur).
- [ ] Thème clair **et** sombre vérifiés (captures).
- [ ] Squelette de chargement qui reprend la mise en page finale.
- [ ] État vide illustré, avec une action principale.
- [ ] État d'erreur lisible, avec une action de récupération.
- [ ] Montants formatés selon §4 (chiffres fixes, abréviations, parenthèses, infobulle de la valeur exacte).
- [ ] Titres-messages, numéros de figure et mentions de source sur chaque visuel de tableau de bord.
- [ ] Aucune carte ombrée ni bordée pour séparer du contenu : filets uniquement (§1, §5).
- [ ] Navigation au clavier complète, focus visible, ordre logique ; contrastes AA.
- [ ] Animations de 200 ms au plus, et `prefers-reduced-motion` respecté.
- [ ] Rendu 1440 × 900, 1280 × 720 et 390 × 844 conforme à la maquette validée.
- [ ] Textes fr et en ; aucun débordement de texte en anglais.
- [ ] Permissions : les éléments interdits sont masqués (pas seulement désactivés), sauf lorsqu'une explication est utile.
