# DESIGN — Consolida : charte de l'interface et des restitutions

> Objectif validé par le propriétaire : **un design premium et moderne**. Pour l'application (navigation, paramétrage, import), le registre « logiciel moderne et épuré » (référence : Linear, Stripe, Vercel). Pour les tableaux de bord et les exports, le registre « rapport de cabinet » (référence : la rigueur éditoriale de McKinsey et des Big Four).
> La phase 0 bis produit la charte et une maquette cliquable, que le propriétaire **valide avant tout développement fonctionnel**. Les phases suivantes sont comparées à cette maquette par des captures automatiques.

---

## 1. Principes

1. **Calme et précision.** Beaucoup d'espace, une hiérarchie typographique nette, une seule couleur d'accent. Le chiffre est le héros.
2. **Un écran = une intention.** Une action principale visible par écran ; les actions secondaires dans des menus.
3. **Le message avant la donnée.** Sur les tableaux de bord, chaque visuel a un **titre qui énonce le message** et une mention de source et de périmètre.
4. **Rien n'est gratuit.** Pas de dégradé décoratif, pas d'ombre lourde, pas d'icône sans fonction, pas de 3D, pas de camembert de plus de 4 parts.
5. **Rapide, ou qui en a l'air.** Squelettes de chargement, transitions courtes, mises à jour optimistes quand c'est sûr.
6. **Cohérence absolue.** Tout passe par les jetons (§2) et les composants (§5). Aucune valeur de couleur ou d'espacement écrite en dur dans les composants.

## 2. Jetons de design (variables CSS ; Tailwind est configuré pour les utiliser)

### 2.1 Couleurs — thème clair
| Jeton | Valeur | Usage |
|---|---|---|
| `--bg` | `#F7F8FA` | fond de l'application |
| `--surface` | `#FFFFFF` | cartes, panneaux |
| `--surface-2` | `#F1F3F6` | zones secondaires, survol |
| `--border` | `#E4E7EC` | bordures (1 px) |
| `--text` | `#0B1220` | texte principal |
| `--text-2` | `#475467` | texte secondaire |
| `--text-3` | `#98A2B3` | indications, désactivé |
| `--accent` | `#1F4FD8` (cobalt, **remplaçable par la couleur du holding**) | action principale, sélection, série principale |
| `--accent-soft` | accent à 10 % | fonds de sélection |
| `--positive` | `#0E8A5F` | écart favorable (graphes, icônes, grands chiffres) |
| `--positive-text` | `#0B7A54` | écart favorable en **petit texte** (contraste AA 5,3:1) — décision du propriétaire du 30/11/2026 |
| `--negative` | `#C2362B` | écart défavorable (rouge **sobre**) |
| `--warning` | `#B7791F` | alerte de seuil |
| `--focus` | accent à 40 %, anneau de 2 px | focus clavier |

### 2.2 Couleurs — thème sombre (**conçu spécifiquement**, pas une inversion)
| Jeton | Valeur |
|---|---|
| `--bg` | `#0A0D14` |
| `--surface` | `#11151F` |
| `--surface-2` | `#171C28` |
| `--border` | `rgba(255,255,255,0.08)` |
| `--text` | `#E7EAF0` |
| `--text-2` | `#A3ACBD` |
| `--text-3` | `#6B7487` |
| `--accent` | accent éclairci, avec un contraste AA garanti sur `--surface` (calculé automatiquement) |
| `--positive` / `--negative` / `--warning` | `#34C38F` / `#F0645A` / `#E3A43A` |

Couleur du holding : l'accent est **dérivé automatiquement** (variantes douce, survol et sombre) et son contraste est **vérifié**. S'il est insuffisant, on l'ajuste en luminosité (espace OKLCH).

### 2.3 Palette des graphes
- **Séries catégorielles** (8 couleurs, adaptées au daltonisme, dans le même ton que l'accent) : `#1F4FD8, #19A7CE, #7A5AF8, #E07A2F, #2BAE66, #D6409F, #8A94A6, #C9A227`.
- **Séries de référence** (budget, N-1) : **gris** (`--text-3`) en pointillé ou en barre claire ; le réalisé est en accent.
- **Écarts** : `--positive` et `--negative` **uniquement** pour les écarts, jamais pour des catégories.
- **Carte de chaleur** : palette divergente (négatif → neutre → positif) centrée sur 0, avec des paliers alignés sur les seuils de significativité.

### 2.4 Typographie
- Police **Inter** (variable, embarquée), avec les fonctions OpenType `tnum`, `cv11` et `ss01` ; **chiffres à largeur fixe partout où il y a des montants**. Geist est disponible en option dans les réglages.
- Échelle (px / hauteur de ligne / graisse) : affichage 32/40/600 · titre 1 24/32/600 · titre 2 18/28/600 · titre 3 15/22/600 · corps 14/20/400 · petit 13/18/400 · légende 12/16/500 (majuscules légèrement espacées pour les libellés des cartes de KPI) · chiffre de KPI 28/32/600 en `tnum`.

### 2.5 Espacement, rayons, ombres, mouvement
- Grille de 4 px ; espacements autorisés : 4, 8, 12, 16, 20, 24, 32, 40, 48, 64.
- Rayons : 6 (champs, puces), 10 (cartes, boutons), 14 (fenêtres et panneaux).
- Ombres : seulement `0 1px 2px rgba(16,24,40,.05)` (cartes) et `0 12px 32px rgba(16,24,40,.12)` (éléments flottants). Thème sombre : bordure claire, et pas d'ombre visible.
- Mouvement : 120 à 200 ms, `cubic-bezier(.2,.8,.2,1)` ; on respecte `prefers-reduced-motion`.
- Densité : `Confortable` (défaut) et `Compacte` (tableaux : lignes de 32 px au lieu de 40 px), au choix dans les réglages.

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
- **Carte de KPI** : libellé (légende en majuscules), valeur (28 px, chiffres fixes), écart (puce ▲▼ colorée + valeur et %), mini-courbe sur 12 mois (budget en gris pointillé, réalisé en accent), lien « Détail ».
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
10. Les **exports PDF et PowerPoint** reprennent la même grammaire (titre-message, sous-titre, source, numéro de page, logo discret en pied de page).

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
- [ ] Titres-messages et mentions de source sur chaque visuel de tableau de bord.
- [ ] Navigation au clavier complète, focus visible, ordre logique ; contrastes AA.
- [ ] Animations de 200 ms au plus, et `prefers-reduced-motion` respecté.
- [ ] Rendu 1440 × 900, 1280 × 720 et 390 × 844 conforme à la maquette validée.
- [ ] Textes fr et en ; aucun débordement de texte en anglais.
- [ ] Permissions : les éléments interdits sont masqués (pas seulement désactivés), sauf lorsqu'une explication est utile.
