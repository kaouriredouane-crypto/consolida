import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { cellText, decodeText, detectSeparator, readWorkbook, ReadError } from './workbook';

const fixture = (name: string) => {
  const buf = readFileSync(fileURLToPath(new URL(`../../../../fixtures/import/${name}`, import.meta.url)));
  return buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength);
};

describe('workbook reader', () => {
  it('reads an xlsx with a title, merged cells and Moroccan text amounts', async () => {
    const wb = await readWorkbook(fixture('budget_ua_med_mois_en_colonnes.xlsx'), 'budget.xlsx');
    expect(wb.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(wb.sheets.map((s) => s.name)).toEqual(['Budget MED', 'Notes']);
    const rows = wb.sheets[0]?.rows ?? [];
    // The merged title fills its whole area.
    expect(rows[0]?.[14]).toBe('Université Atlas Santé — Budget 2027 (MAD)');
    expect(rows[3]?.slice(0, 3)).toEqual(['Code', 'Libellé', 'Sept']);
    // Numbers as JS text, typed amounts untouched.
    expect(rows[4]?.[2]).toBe('1250000');
    expect(rows[5]?.[3]).toBe('86 000,00');
    expect(rows[7]?.[4]).toBe('(142 000)');
  });

  it('reads a Windows-1252 CSV with « ; » and keeps texts as typed', async () => {
    const wb = await readWorkbook(fixture('realise_cc_colonne_periode_cp1252.csv'), 'realise.csv');
    const rows = wb.sheets[0]?.rows ?? [];
    expect(rows[0]).toEqual(['Entité', 'Service', 'Compte', 'Libellé', 'Période', 'Montant']);
    expect(rows[1]?.[5]).toBe('2 450 000,00');
    expect(rows[1]?.[4]).toBe('01/2027');
    // A formula is a text, never evaluated.
    expect(rows[7]?.[5]).toBe('=1+1');
  });

  it('reads ODS and legacy XLS', async () => {
    const ods = await readWorkbook(fixture('atterrissage_ub_arc_mois_en_lignes.ods'), 'a.ods');
    expect(ods.sheets[0]?.rows[0]?.[1]).toBe('7111 Frais de scolarité');
    const xls = await readWorkbook(fixture('budget_cc_hos_trimestres.xls'), 'b.xls');
    expect(xls.sheets[0]?.rows[1]?.[2]).toBe('7000000.01');
  });

  it('refuses unknown formats and empty files', async () => {
    await expect(readWorkbook(new ArrayBuffer(4), 'x.pdf')).rejects.toBeInstanceOf(ReadError);
    await expect(readWorkbook(new ArrayBuffer(0), 'x.csv')).rejects.toMatchObject({
      key: 'import.read.empty',
    });
  });

  it('decodes and splits CSV text', () => {
    expect(decodeText(new TextEncoder().encode('﻿é;a').buffer)).toBe('é;a');
    expect(decodeText(new Uint8Array([0xe9, 0x3b]).buffer)).toBe('é;');
    expect(detectSeparator('a;b;c\n1;"2;3";4')).toBe(';');
    expect(detectSeparator('a\tb\tc')).toBe('\t');
    expect(detectSeparator('a,b,c')).toBe(',');
    expect(cellText(new Date(2027, 0, 31))).toBe('2027-01-31');
    expect(cellText(1234.5)).toBe('1234.5');
    expect(cellText(Number.NaN)).toBe('');
  });
});
