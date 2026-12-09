// Generates the « difficult » import test files of fixtures/import/.
// All figures and labels are fictitious (CLAUDE.md C3).
// Run: node scripts/make-import-fixtures.mjs
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

// SheetJS is vendored for the web package (vendor/sheetjs).
const XLSX = createRequire(new URL('../web/package.json', import.meta.url))('xlsx');

const out = (name) => fileURLToPath(new URL(`../fixtures/import/${name}`, import.meta.url));

// 1. UA budget, months in columns, title above the header, merged cells,
//    Moroccan number formats, a total row and an unmapped account.
{
  const months = ['Sept', 'Oct', 'Nov', 'Déc', 'Janv', 'Févr', 'Mars', 'Avr', 'Mai', 'Juin', 'Juil', 'Août'];
  const rows = [
    ['Université Atlas Santé — Budget 2027 (MAD)'],
    ['Filière Médecine · document fictif'],
    [],
    ['Code', 'Libellé', ...months, 'Total'],
  ];
  const lines = [
    ['711100', 'Frais de scolarité', 1_250_000],
    ['711200', "Frais d'inscription", 85_000],
    ['617110', 'Salaires enseignants permanents', -620_000],
    ['613100', 'Loyer du campus', -140_000],
    ['618500', 'Frais de mission', -12_500],
  ];
  let total = 0;
  const byMonth = months.map(() => 0);
  for (const [code, label, monthly] of lines) {
    const values = months.map((_, i) => monthly + (i % 3) * 1000 * Math.sign(monthly));
    values.forEach((v, i) => (byMonth[i] += v));
    total += values.reduce((a, b) => a + b, 0);
    rows.push([code, label, ...values, values.reduce((a, b) => a + b, 0)]);
  }
  // Text amounts as typed in Morocco (read by the core, never by Excel).
  rows[5][3] = '86 000,00';
  rows[7][4] = '(142 000)';
  rows[8][5] = '-12 500 DH';
  rows.push([]);
  rows.push(['', 'Total général', ...byMonth, total]);
  const ws = XLSX.utils.aoa_to_sheet(rows);
  ws['!merges'] = [
    { s: { r: 0, c: 0 }, e: { r: 0, c: 14 } },
    { s: { r: 1, c: 0 }, e: { r: 1, c: 14 } },
  ];
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, ws, 'Budget MED');
  XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet([['Notes'], ['Fichier de test fictif']]), 'Notes');
  XLSX.writeFile(wb, out('budget_ua_med_mois_en_colonnes.xlsx'));
}

// 2. CC actuals, CSV in Windows-1252 with « ; », a period column, entity and
//    BU columns, and a formula injection attempt (kept as text, never run).
{
  const lines = [
    'Entité;Service;Compte;Libellé;Période;Montant',
    'CC;HOS;712100;Séjours hospitaliers;01/2027;2 450 000,00',
    'CC;HOS;712100;Séjours hospitaliers;02/2027;2 380 500,50',
    'CC;HOS;712250;Consultations externes;01/2027;310 000',
    'CC;HOS;712250;Consultations externes;02/2027;298 750',
    'CC;HOS;612100;Consommables médicaux;01/2027;-410 000',
    'CC;HOS;612100;Consommables médicaux;02/2027;(395 200,25)',
    "CC;HOS;612100;=cmd|' /C calc'!A0;03/2027;=1+1",
  ];
  const text = `${lines.join('\r\n')}\r\n`;
  // Windows-1252: every character used here is in Latin-1.
  writeFileSync(out('realise_cc_colonne_periode_cp1252.csv'), Buffer.from(text, 'latin1'));
}

// 3. UB landing, months in rows (one column per account).
{
  const rows = [
    ['Mois', '7111 Frais de scolarité', '7112 Frais d’inscription', '6171 Rémunérations enseignants'],
    ['sept-26', 410000, 25000, -180000],
    ['oct-26', 410000, 0, -180000],
    ['nov-26', 405000, 0, -181500],
    ['déc-26', 405000, 0, -181500],
  ];
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet(rows), 'Atterrissage ARC');
  XLSX.writeFile(wb, out('atterrissage_ub_arc_mois_en_lignes.ods'), { bookType: 'ods' });
}

// 4. CC budget by quarter, legacy .xls: each quarter is spread evenly over
//    its three months, to the cent.
{
  const rows = [
    ['Compte', 'Intitulé', 'T1', 'T2', 'T3', 'T4'],
    ['712100', 'Séjours hospitaliers', 7_000_000.01, 7_200_000, 6_900_000, 7_400_000],
    ['712200', 'Consultations', 900_000, 950_000, 880_000, 990_000],
  ];
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet(rows), 'Budget trimestriel');
  XLSX.writeFile(wb, out('budget_cc_hos_trimestres.xls'), { bookType: 'biff8' });
}
console.log('fixtures/import written');

// 5. Activity drivers of UA (v0.3.1): quarters in columns, a title, a
//    driver given by its label only and a headcount (level, not split).
{
  const rows = [
    ['Université Atlas Santé — Inducteurs 2027 (fictif)'],
    [],
    ['Entité', 'BU', 'Code inducteur', 'Inducteur', 'T1', 'T2', 'T3', 'T4'],
    ['UA', 'MED', 'STUDENTS', 'Effectif étudiants', '1 250', '1 248', '1 240', '1 236'],
    ['UA', 'MED', 'TEACHING_HOURS', "Heures d'enseignement", '3 600', '3 450,50', '2 900', '1 200'],
    ['UA', 'PHA', '', 'Nouveaux inscrits', '310', '0', '0', '15'],
  ];
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet(rows), 'Inducteurs');
  XLSX.writeFile(wb, out('inducteurs_ua_trimestres.xlsx'));
}

// 6. Exchange rates (UTF-8 CSV, « ; »): French headers and rate types.
{
  const text = [
    'Devise;Vers;Période;Type de taux;Taux',
    'EUR;MAD;07/2026;Moyen;10,8512',
    'EUR;MAD;07/2026;Clôture;10,9031',
    'USD;MAD;juil-26;Budget;9,95',
  ].join('\r\n');
  writeFileSync(out('taux_de_change_2026_2027.csv'), `﻿${text}\r\n`);
}

// 8. Register of fixed assets (UTF-8 CSV, « ; »): French headers, dates
// dd/mm/yyyy, lives in years or months, a disposal.
{
  const text = [
    "Entité;Code immobilisation;Libellé;Compte;Date de mise en service;Valeur d'origine;Durée (ans);Mode d'amortissement;Date de cession;Prix de cession",
    "UA;INF-001;Serveurs de la bibliothèque;2355;15/09/2025;480 000,00;5;Linéaire;;",
    "UA;VEH-001;Minibus de navette;2340;03/01/2026;620 000,00;5;Dégressif;;",
    "CC;MOB-001;Mobilier des chambres;2351;01/07/2024;150 000,00;120 mois;Linéaire;28/02/2027;40 000,00",
  ].join('\r\n');
  writeFileSync(out('registre_immobilisations.csv'), `\ufeff${text}\r\n`);
}

// 9. Customer ledger (UTF-8 CSV, « ; »): debit and credit columns, a
//    matched payment, a document without due date (due on its date).
{
  const text = [
    'Entité;Code client;Nom du client;N° de pièce;Date de pièce;Échéance;Débit;Crédit;Lettrage',
    'HO;K001;Client fictif A;FA-0001;15/12/2026;14/01/2027;120 000,00;;A',
    'HO;K001;Client fictif A;RG-0001;20/01/2027;;;120 000,00;A',
    'HO;K001;Client fictif A;FA-0002;10/02/2027;12/03/2027;80 000,00;;',
    'HO;K002;Client fictif B;FA-0003;05/11/2026;05/12/2026;45 000,00;;',
    'HO;K003;Client fictif C;FA-0004;25/03/2027;;30 000,00;;',
  ].join('\r\n');
  writeFileSync(out('grand_livre_clients.csv'), `\ufeff${text}\r\n`);
}

// 10. Aged receivables at a month end (UTF-8 CSV, « ; »), with a total.
{
  const text = [
    "Entité;Code client;Nom du client;Date d'arrêté;Non échu;0-30 jours;31-60 jours;61-90 jours;91-180 jours;181-360 jours;Plus de 360 jours;Total",
    'HO;K001;Client fictif A;31/03/2027;50 000,00;30 000,00;;;;;;80 000,00',
    'HO;K002;Client fictif B;31/03/2027;;;;45 000,00;;;;45 000,00',
  ].join('\r\n');
  writeFileSync(out('balance_agee_clients.csv'), `\ufeff${text}\r\n`);
}

// 7. Group structure: an entity sheet (one new, one update) and a BU sheet.
{
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(
    wb,
    XLSX.utils.aoa_to_sheet([
      ['Code', 'Nom', 'Secteur', 'Devise', "Début d'exercice", 'Détention'],
      ['EN', 'École du Nord (fictive)', 'Enseignement supérieur', 'MAD', 'juillet', '80 %'],
      ['UB', 'Université Atlas Business', '', '', '', '100'],
    ]),
    'Entités',
  );
  XLSX.utils.book_append_sheet(
    wb,
    XLSX.utils.aoa_to_sheet([
      ['Code BU', 'Libellé', 'Entité', 'Type de budget', 'Rôle', 'Responsable'],
      ['EN-ING', "École d'ingénieurs", 'EN', 'Mixte', 'Productive', ''],
      ['EN-ADM', 'Administration', 'EN', 'Charges', 'Support', ''],
    ]),
    'BU',
  );
  XLSX.writeFile(wb, out('structure_groupe.xlsx'));
}

// 8. UA trial balance of the fiscal year: debit and credit columns, the
//    year above the header, balance-sheet accounts (classes 1 to 5) to
//    leave aside, a credit on a charge account and a total row.
{
  const rows = [
    ['Université Atlas Santé — Balance générale (MAD)'],
    ['Document fictif'],
    ['', '', '2026-2027', '2026-2027'],
    ['COMPTE', 'LIBELLE', 'DEBIT', 'CREDIT'],
    ['1111000000', 'Capital social', '', 5_000_000],
    ['2332000000', 'Matériel et outillage', 1_200_000, ''],
    ['3421000000', 'Clients', 300_000, ''],
    ['5141000000', 'Banques', 250_000, ''],
    ['613100', 'Loyer du campus', 1_680_000, 12_000],
    ['617110', 'Salaires enseignants permanents', 7_440_000, ''],
    ['711100', 'Frais de scolarité', 25_000, 15_000_000],
  ];
  const sum = (c) => rows.slice(4).reduce((a, r) => a + (Number(r[c]) || 0), 0);
  rows.push(['TOTAL', '', sum(2), sum(3)]);
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet(rows), 'Balance');
  XLSX.writeFile(wb, out('balance_ua_debit_credit.xlsx'));
}
