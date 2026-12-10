import type { ProjectSettings } from '@/backend/generated/ProjectSettings';
import type { StructureView } from '@/backend/generated/StructureView';
import type { ImportKind } from '../wizard/store';

/** Short month names recognised by the import (fr and en). */
const MONTHS: Record<'fr' | 'en', string[]> = {
  fr: ['Janv', 'Févr', 'Mars', 'Avr', 'Mai', 'Juin', 'Juil', 'Août', 'Sept', 'Oct', 'Nov', 'Déc'],
  en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
};

/** Translation of a key built at runtime (`tc` of `useCodeT`). */
type Tr = (key: string, values?: Record<string, string>) => string;

export interface TemplateSheet {
  name: string;
  rows: (string | number)[][];
}

export interface Template {
  fileName: string;
  sheets: TemplateSheet[];
}

interface Sources {
  structure: StructureView | undefined;
  settings: ProjectSettings | undefined;
  currency: string;
  lang: 'fr' | 'en';
}

/** Months of the fiscal year, from the first entity's start month (July by default). */
function fiscalMonths(src: Sources): string[] {
  const start = src.structure?.entities[0]?.entity.fyStartMonth ?? 7;
  return Array.from({ length: 12 }, (_, i) => MONTHS[src.lang][(start - 1 + i) % 12] ?? '');
}

/**
 * Content of the standard template of each kind of import (EX-I13): the
 * headers the import recognises, two example rows taken from the project
 * when it has data, and a sheet of instructions.
 */
export function buildTemplate(kind: ImportKind, t: Tr, src: Sources): Template {
  const entity = src.structure?.entities[0];
  const ent = entity?.entity.code ?? 'UA';
  const bu = entity?.bus[0]?.code ?? 'MED';
  const h = (k: string) => t(`import.templates.headers.${k}`);
  const months = fiscalMonths(src);
  const leaves = (src.settings?.accounts ?? []).filter(
    (a) => !(src.settings?.accounts ?? []).some((b) => b.parent === a.code),
  );
  const label = (fr: string, en: string) => (src.lang === 'en' ? en : fr);
  const revenue = leaves.find((a) => a.nature === 'PRODUIT');
  const cost = leaves.find((a) => a.nature === 'CHARGE');
  const drivers = src.settings?.drivers ?? [];
  let data: (string | number)[][];
  switch (kind) {
    case 'AMOUNTS':
      data = [
        [h('entity'), h('bu'), h('accountCode'), h('label'), ...months],
        [
          ent,
          bu,
          revenue?.code ?? '7124',
          revenue ? label(revenue.labelFr, revenue.labelEn) : h('exampleRevenue'),
          ...months.map(() => '100 000,00'),
        ],
        [
          ent,
          bu,
          cost?.code ?? '6131',
          cost ? label(cost.labelFr, cost.labelEn) : h('exampleCost'),
          ...months.map(() => '(25 000,00)'),
        ],
      ];
      break;
    case 'DRIVERS':
      data = [
        [h('entity'), h('bu'), h('driverCode'), h('driverLabel'), ...months],
        ...(drivers.length ? drivers.slice(0, 2) : [null, null]).map((d, i) => [
          ent,
          bu,
          d?.code ?? (i ? 'TEACHING_HOURS' : 'STUDENTS'),
          d ? label(d.labelFr, d.labelEn) : '',
          ...months.map(() => (i ? '320' : '1 250')),
        ]),
      ];
      break;
    case 'RATES':
      data = [
        [h('from'), h('to'), h('period'), h('rateType'), h('rate')],
        ['EUR', src.currency, '2026-07', h('avg'), '10,8500'],
        ['USD', src.currency, '2026-07', h('close'), '9,9500'],
      ];
      break;
    case 'ENTITIES':
      data = [
        [h('code'), h('name'), h('sector'), h('currency'), h('fyStart'), h('ownership')],
        [ent, entity?.entity.name ?? h('exampleEntity'), h('sectorExample'), src.currency, 7, '100 %'],
      ];
      break;
    case 'ASSETS':
      data = [
        [
          h('entity'),
          h('assetCode'),
          h('label'),
          h('account'),
          h('inService'),
          h('cost'),
          h('life'),
          h('method'),
          h('disposalDate'),
          h('disposalPrice'),
        ],
        [ent, 'MAT-001', h('exampleAsset'), '2332', '15/09/2025', '250 000,00', 5, h('declining'), '', ''],
        [
          ent,
          'BAT-001',
          h('exampleBuilding'),
          '2321',
          '01/09/2020',
          '12 000 000,00',
          25,
          h('linear'),
          '',
          '',
        ],
      ];
      break;
    case 'INVESTMENTS': {
      const budget =
        (src.settings?.versions ?? []).find((v) =>
          ['BUDGET_INITIAL', 'BUDGET_REVISE', 'SCENARIO'].includes(v.kind),
        )?.code ?? 'B2027';
      data = [
        [
          h('version'),
          h('entity'),
          h('projectCode'),
          h('label'),
          h('account'),
          h('inService'),
          h('costHt'),
          h('life'),
          h('method'),
          h('vat'),
          h('schedule'),
        ],
        [
          budget,
          ent,
          'INV-001',
          h('exampleProject'),
          '2355',
          '03/05/2027',
          '600 000,00',
          5,
          h('declining'),
          '',
          '',
        ],
        [
          budget,
          ent,
          'INV-002',
          h('exampleExtension'),
          '2321',
          '01/06/2027',
          '4 500 000,00',
          25,
          h('linear'),
          '20 %',
          '04/2027 : 30 ; 05/2027 : 40 ; 06/2027 : 30',
        ],
      ];
      break;
    }
    case 'RECEIVABLES':
      data = [
        [
          h('entity'),
          h('customerCode'),
          h('customerName'),
          h('piece'),
          h('docDate'),
          h('dueDate'),
          h('amount'),
          h('letter'),
        ],
        [ent, 'C0001', h('exampleCustomer'), 'FA-2027-0001', '15/01/2027', '14/02/2027', '45 000,00', 'A'],
        [ent, 'C0001', h('exampleCustomer'), 'RG-2027-0001', '10/02/2027', '', '-45 000,00', 'A'],
        [ent, 'C0001', h('exampleCustomer'), 'FA-2027-0102', '15/03/2027', '14/04/2027', '45 000,00', ''],
      ];
      break;
    case 'AGED_RECEIVABLES':
      data = [
        [
          h('entity'),
          h('customerCode'),
          h('customerName'),
          h('asOf'),
          h('notDue'),
          h('d30'),
          h('d60'),
          h('d90'),
          h('d180'),
          h('d360'),
          h('over360'),
          h('total'),
        ],
        [
          ent,
          'C0001',
          h('exampleCustomer'),
          '31/03/2027',
          '45 000,00',
          '12 000,00',
          '',
          '',
          '3 500,00',
          '',
          '',
          '60 500,00',
        ],
      ];
      break;
    case 'PARTICIPATIONS': {
      const sub = src.structure?.entities[1]?.entity.code ?? 'UB';
      data = [
        [
          h('holder'),
          h('subsidiary'),
          h('interest'),
          h('acquired'),
          h('control'),
          h('joint'),
          h('sharesCost'),
          h('equityAtAcquisition'),
          h('goodwillYears'),
        ],
        ['HO', sub, '85 %', '01/09/2021', '85 %', h('no'), '12 000 000,00', '10 000 000,00', 10],
      ];
      break;
    }
    case 'LEASES':
      data = [
        [
          h('entity'),
          h('contract'),
          h('label'),
          h('startDate'),
          h('termMonths'),
          h('rent'),
          h('frequency'),
          h('inAdvance'),
          h('borrowingRate'),
        ],
        [ent, 'BAIL-001', h('exampleLease'), '01/01/2025', 60, '25 000,00', h('monthly'), h('yes'), '6 %'],
      ];
      break;
    case 'EMPLOYEES':
      data = [
        [h('employeeCode'), h('entity'), h('birthDate'), h('hireDate'), h('monthlySalary')],
        ['S-0001', ent, '15/04/1985', '01/09/2015', '18 500,00'],
      ];
      break;
    default:
      data = [
        [h('buCode'), h('name'), h('entity'), h('budgetType'), h('role'), h('owner')],
        [bu, entity?.bus[0]?.name ?? h('exampleBu'), ent, h('mixed'), h('productive'), ''],
        ['ADM', h('exampleSupport'), ent, h('costs'), h('support'), ''],
      ];
  }
  // Instructions: one line per paragraph (`\n` in the translation).
  const help = t(`import.templates.help.${kind}`).split('\n');
  return {
    fileName: `${t(`import.templates.files.${kind}`)}.xlsx`,
    sheets: [
      { name: t('import.templates.dataSheet'), rows: data },
      {
        name: t('import.templates.helpSheet'),
        rows: [[t('import.templates.helpTitle')], [], ...help.map((line) => [line])],
      },
    ],
  };
}

/** Writes the template as an .xlsx file (SheetJS, bundled locally). */
export async function writeTemplate(template: Template): Promise<Uint8Array> {
  const XLSX = await import('xlsx');
  const book = XLSX.utils.book_new();
  for (const sheet of template.sheets) {
    const ws = XLSX.utils.aoa_to_sheet(sheet.rows);
    const widths = sheet.rows[0]?.map((_, c) =>
      Math.min(60, Math.max(10, ...sheet.rows.map((r) => String(r[c] ?? '').length + 2))),
    );
    ws['!cols'] = (widths ?? [60]).map((wch) => ({ wch }));
    XLSX.utils.book_append_sheet(book, ws, sheet.name.slice(0, 31));
  }
  const out = XLSX.write(book, { type: 'array', bookType: 'xlsx' }) as ArrayBuffer;
  return new Uint8Array(out);
}
