# Fichier de KPI Consolida (format JSON, version 1)

Ce format sert à **échanger des KPI personnalisés** entre projets Consolida, et à revenir d'une recherche de
meilleures pratiques (PRD EX-K04) avec des indicateurs prêts à importer. Il se télécharge vierge depuis
l'application (bouton « Modèle vierge (JSON) ») et s'importe dans **Paramètres › KPI**, après un aperçu.

## Structure

```json
{
  "format": "consolida-kpi",
  "version": 1,
  "groups": [
    { "code": "TEACHERS", "labelFr": "Enseignants", "labelEn": "Teachers", "members": ["6171"] }
  ],
  "kpis": [
    {
      "code": "TEACHERS_STUDENT",
      "labelFr": "Coût enseignant par étudiant",
      "labelEn": "Teacher cost per student",
      "sector": "HIGHER_EDUCATION",
      "unit": "MONEY_PER_UNIT",
      "per": "STUDENT",
      "direction": "DOWN",
      "formula": "SAFE_DIV(GRP(\"TEACHERS\"), AVG(DRV(\"STUDENTS\")))",
      "readingFr": "Coût des enseignants rapporté à l'effectif moyen.",
      "readingEn": "Teacher cost over the average headcount."
    }
  ]
}
```

| Champ | Obligatoire | Contenu |
|---|---|---|
| `format` | oui | Toujours `consolida-kpi`. |
| `version` | oui | Toujours `1`. |
| `groups` | non | Groupes de postes lus par les formules avec `GRP("CODE")`. |
| `groups[].code` | oui | Lettres majuscules, chiffres et `_`. |
| `groups[].labelFr`, `labelEn` | oui | 80 caractères au plus. |
| `groups[].members` | oui | Postes du projet (`6136`, avec ses sous-postes), préfixes (`61*`) ou familles (`FAM:PURCHASES`). |
| `kpis` | non | KPI personnalisés. |
| `kpis[].code` | oui | Lettres majuscules, chiffres et `_` ; différent des codes de la bibliothèque. |
| `kpis[].labelFr`, `labelEn` | oui | 80 caractères au plus. |
| `kpis[].sector` | oui | `ALL` (tout le périmètre) ou `HIGHER_EDUCATION`, `HEALTH`, `SERVICES`, `INDUSTRY`, `TRADE`, `REAL_ESTATE`, `HOLDING`, `OTHER`. |
| `kpis[].unit` | oui | `PERCENT`, `MONEY`, `MONEY_PER_UNIT` ou `QUANTITY`. |
| `kpis[].per` | selon l'unité | `null` pour `PERCENT` et `MONEY` ; pour `MONEY_PER_UNIT` : `FTE`, `ACT`, `HOUR`, `DAY`, `PATIENT_DAY`, `BED`, `STORE`, `SQM`, `TICKET`, `UNIT`, `STUDENT` ; pour `QUANTITY` : `HOURS`, `DAYS`, `MONTHS`, `COUNT`, `RATIO`. |
| `kpis[].direction` | oui | `UP` (une hausse est favorable), `DOWN` (une baisse est favorable) ou `TARGET` (à lire par rapport à une cible). |
| `kpis[].formula` | oui | Formule dans le langage des KPI (ARCHITECTURE §5.4) : `FAM`, `ACC`, `GRP`, `RUB`, `DRV`, `REF`, `PREV`, `YTD`, `AVG`, `ABS`, `SAFE_DIV`, `DAYS`, `MONTHS`. Le séparateur décimal est le point. |
| `kpis[].readingFr`, `readingEn` | non | Interprétation, 300 caractères au plus. |

Les cibles et références ne sont pas dans le fichier : elles dépendent des entités du projet et se saisissent
dans Paramètres › KPI (décision du 05/12/2026).

## Import

- Fichier de 1 Mo et de 500 éléments au plus. Un fichier illisible, d'un autre format ou d'une autre version est
  refusé entièrement.
- Chaque groupe puis chaque KPI est contrôlé comme une saisie manuelle (les formules sont vérifiées avec les
  groupes du fichier). L'aperçu indique pour chacun : **Nouveau** (ajouté), **Identique** (rien à faire),
  **Différent** (remplacé seulement si vous cochez « Remplacer la version du projet »), **Invalide** (jamais importé, avec la raison).
- Seuls l'administrateur groupe et le contrôleur groupe importent. Chaque élément enregistré est journalisé,
  ainsi que l'import lui-même et chaque export.

## Export

« Exporter les KPI » enregistre tous les KPI personnalisés du projet et les groupes de postes qu'ils lisent
(réglage du projet, ou réglage par défaut de la bibliothèque), pour qu'ils fonctionnent dans un autre projet.
