# Captures de référence (v2.0)

Captures des **45 écrans** de l'application, sur les données de démonstration, **validées par le propriétaire le
11/12/2026** (« Nouvelles références v2.0 »). Elles remplacent la maquette v0.1.0 du 30/11/2026, archivée dans
`v0.1.0/` (6 écrans) : depuis, les écrans ont changé de direction visuelle (« Éditorial de cabinet », décision du
06/12/2026) et de nombreux écrans ont été ajoutés.

| Taille | Thèmes | Fichiers |
|---|---|---|
| PC 1440 × 900 | clair et sombre | `<écran>-desktop-1440-light.png`, `<écran>-desktop-1440-dark.png` |
| PC 1280 × 720 | clair | `<écran>-desktop-1280-light.png` |
| Mobile 390 × 844 | clair | `<écran>-mobile-390-light.png` |

Le test `e2e/visual.spec.ts` compare chaque écran à sa référence. Il échoue au-delà de **1 % de pixels
différents**. Les dates sont figées (horloge simulée au 15/04/2027) et les animations désactivées pour que la
comparaison soit stable.

Une modification volontaire de l'apparence se traite ainsi : présenter les nouvelles captures au propriétaire,
puis, avec son accord, régénérer les références avec
`npx playwright test e2e/visual.spec.ts --update-snapshots=changed`. Le seuil n'est jamais élargi pour faire
passer un écart.
