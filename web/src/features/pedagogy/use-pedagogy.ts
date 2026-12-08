import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { CurriculumComparison } from '@/backend/generated/CurriculumComparison';
import type { NomFilter } from '@/backend/generated/NomFilter';
import type { PedagogyCompareRequest } from '@/backend/generated/PedagogyCompareRequest';
import type { PedagogyImportResult } from '@/backend/generated/PedagogyImportResult';
import type { PedagogyOverview } from '@/backend/generated/PedagogyOverview';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { readWorkbook } from '@/features/import/workbook';
import { rpc } from '@/project/use-project';

/**
 * Input sheets of each layout (`pedagogy::workbook`), recomputed by the
 * engine, and the restitution sheets whose cached totals are compared with
 * it (`pedagogy::concordance`, EX-PE70).
 */
const INPUT_SHEETS = [
  '01_Paramètres',
  '02_Hypothèses',
  '03_Maquettes',
  '04_Effectifs',
  'PARAMETRES',
  'MAQUETTE',
  '06_Synthèse',
  'DASHBOARD',
];

export function usePedagogyOverview(filter: NomFilter) {
  return useQuery({
    queryKey: ['pedagogy-overview', filter],
    queryFn: () => rpc<PedagogyOverview>({ cmd: 'pedagogyOverview', args: filter }),
    placeholderData: keepPreviousData,
  });
}

/** Reads the workbook in the interface (SheetJS) and sends its input sheets. */
export function usePedagogyImport() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (file: File) => {
      const book = await readWorkbook(await file.arrayBuffer(), file.name);
      const sheets: Record<string, string[][]> = {};
      for (const s of book.sheets) {
        if (!INPUT_SHEETS.includes(s.name)) continue;
        // Trailing empty rows carry nothing: drop them (size limits).
        let end = s.rows.length;
        while (end > 0 && (s.rows[end - 1] ?? []).every((c) => c === '')) end -= 1;
        sheets[s.name] = s.rows.slice(0, end);
      }
      return rpc<PedagogyImportResult>({ cmd: 'pedagogyImport', args: { fileName: file.name, sheets } });
    },
    onSuccess: () => client.invalidateQueries({ queryKey: ['pedagogy-overview'] }),
  });
}

export function usePedagogyRemove() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (kind: WorkbookKind) => rpc<null>({ cmd: 'pedagogyRemove', args: { kind } }),
    onSuccess: () => client.invalidateQueries({ queryKey: ['pedagogy-overview'] }),
  });
}

/** Two curricula of a program at identical headcounts (EX-PE12). */
export function useCurriculumComparison(req: PedagogyCompareRequest | null) {
  return useQuery({
    queryKey: ['pedagogy-compare', req],
    queryFn: () => rpc<CurriculumComparison>({ cmd: 'pedagogyCompare', args: req as PedagogyCompareRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Starts a statistical budget without a workbook (v1.2). */
export function usePedagogyCreate() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => rpc<null>({ cmd: 'pedagogyCreate', args: { name } }),
    onSuccess: () => client.invalidateQueries({ queryKey: ['pedagogy-overview'] }),
  });
}
