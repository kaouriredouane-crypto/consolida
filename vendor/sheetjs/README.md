# SheetJS Community Edition 0.20.3 (Apache-2.0)

La version publiée sur npm sous le nom `xlsx` est figée en 0.18.5, avec des failles connues. SheetJS distribue
désormais ses versions sur `cdn.sheetjs.com`, inaccessible depuis l'environnement de développement cloud.

- `xlsx-0.20.3.tgz` : archive du paquet (republication npm `@e965/xlsx@0.20.3`), utilisée **à la compilation
  uniquement** et empaquetée dans l'application (aucun CDN à l'exécution, règle C2).
- **Contrôle d'intégrité en CI** (`ci.yml`, tâche `vendor-integrity`) : la CI télécharge l'archive officielle
  `https://cdn.sheetjs.com/xlsx-0.20.3/xlsx-0.20.3.tgz` et vérifie que `xlsx.mjs` et `xlsx.js` sont identiques
  octet pour octet à ceux de cette archive.

Empreintes (SHA-256) :

| Fichier | SHA-256 |
|---|---|
| `xlsx-0.20.3.tgz` | `f93cd23533d5356f34d4b24ea48431f8cf8945d1ae1bd2045ab5d92163c82bb2` |
| `package/xlsx.mjs` | `1a0fb062ee9781b13f6687371b202aaefc53b6ce55b530c027e01f9c087b77db` |
| `package/xlsx.js` | `fd159f1e2d694e12cd0709c1ec1b63c6e1f045d2c4ce857a346f9b965798cbfa` |
