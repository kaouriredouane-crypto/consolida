import type { Cohort } from '@/backend/generated/Cohort';
import type { CurriculumLine } from '@/backend/generated/CurriculumLine';
import type { ProgramPermanents } from '@/backend/generated/ProgramPermanents';
import type { StatModel } from '@/backend/generated/StatModel';
import type { StatScenario } from '@/backend/generated/StatScenario';

/**
 * Edits of the statistical model made by the editors (EX-PE10, EX-PE71).
 * They move or copy what the user typed; no figure is computed here: the
 * core recalculates and checks the model when it is saved.
 */

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Curricula of a program, in the order of their first line. */
export function curriculaOf(model: StatModel, program: string): string[] {
  const out: string[] = [];
  for (const l of model.lines) {
    if (l.program === program && !out.includes(l.curriculum)) out.push(l.curriculum);
  }
  return out;
}

/** A name not yet used in the list (empty or taken → `null`). */
export function freeName(name: string, taken: string[]): string | null {
  const n = name.trim();
  if (!n || taken.some((t) => same(t, n))) return null;
  return n;
}

/** New version of a curriculum: a copy of its lines under a new name. */
export function duplicateCurriculum(m: StatModel, program: string, from: string, name: string): StatModel {
  const copy = m.lines
    .filter((l) => l.program === program && l.curriculum === from)
    .map((l) => ({ ...l, curriculum: name }));
  return { ...m, lines: [...m.lines, ...copy] };
}

/** Renames a curriculum and the cohorts that follow it. */
export function renameCurriculum(m: StatModel, program: string, from: string, to: string): StatModel {
  return {
    ...m,
    lines: m.lines.map((l) =>
      l.program === program && l.curriculum === from ? { ...l, curriculum: to } : l,
    ),
    cohorts: m.cohorts.map((c) =>
      c.program === program && c.curriculum === from ? { ...c, curriculum: to } : c,
    ),
  };
}

/** Whether a cohort follows the curriculum (it cannot be deleted then). */
export function curriculumInUse(m: StatModel, program: string, name: string): boolean {
  return m.cohorts.some((c) => c.program === program && c.curriculum === name);
}

export function deleteCurriculum(m: StatModel, program: string, name: string): StatModel {
  return { ...m, lines: m.lines.filter((l) => !(l.program === program && l.curriculum === name)) };
}

/** Empty line added at the end of a curriculum. */
export function addLine(m: StatModel, program: string, curriculum: string): StatModel {
  const line: CurriculumLine = {
    program,
    curriculum,
    year: 1,
    semesterCursus: '',
    semester: 'S1',
    code: '',
    label: '',
    internship: false,
    cm: 0,
    app: 0,
    td: 0,
    tp: 0,
    stage: 0,
    eval: 0,
    weeks: 0,
    nature: 'NONE',
    sourceRow: 0,
  };
  return { ...m, lines: [...m.lines, line] };
}

export function setLine(m: StatModel, index: number, line: CurriculumLine): StatModel {
  return { ...m, lines: m.lines.map((l, i) => (i === index ? line : l)) };
}

export function removeLine(m: StatModel, index: number): StatModel {
  return { ...m, lines: m.lines.filter((_, i) => i !== index) };
}

// ------------------------------------------------------------- scenarios

/** Every scenario: the active one first (index 0), then the variants. */
export function scenariosOf(m: StatModel): StatScenario[] {
  return [m.scenario, ...m.variants];
}

export function setScenario(m: StatModel, index: number, s: StatScenario): StatModel {
  if (index === 0) return { ...m, scenario: s };
  return { ...m, variants: m.variants.map((v, i) => (i === index - 1 ? s : v)) };
}

/** New variant: a copy of the scenario at `index` under a new name. */
export function addVariant(m: StatModel, index: number, name: string): StatModel {
  const base = scenariosOf(m)[index] ?? m.scenario;
  return { ...m, variants: [...m.variants, { ...base, cursorsPpm: { ...base.cursorsPpm }, code: name }] };
}

export function removeVariant(m: StatModel, index: number): StatModel {
  if (index === 0) return m;
  return { ...m, variants: m.variants.filter((_, i) => i !== index - 1) };
}

/** Makes a variant the active scenario; the former active one becomes a variant. */
export function activate(m: StatModel, index: number): StatModel {
  const chosen = m.variants[index - 1];
  if (index === 0 || !chosen) return m;
  return {
    ...m,
    scenario: chosen,
    variants: m.variants.map((v, i) => (i === index - 1 ? m.scenario : v)),
  };
}

// -------------------------------------------------------------- programs

/** Whether a curriculum line or a cohort belongs to the program. */
export function programInUse(m: StatModel, code: string): boolean {
  return m.lines.some((l) => l.program === code) || m.cohorts.some((c) => c.program === code);
}

/** New program, with an empty weight in every grade of the rate grid. */
export function addProgram(m: StatModel, code: string): StatModel {
  return {
    ...m,
    programs: [...m.programs, { code, label: code, appTeachers: 1 }],
    rates: m.rates.map((r) => ({ ...r, weights: { ...r.weights, [code]: 0 } })),
  };
}

const rekey = <T>(record: Record<string, T>, from: string, to: string): Record<string, T> =>
  Object.fromEntries(Object.entries(record).map(([k, v]) => [k === from ? to : k, v]));

/** Renames a program code everywhere it is used. */
export function renameProgram(m: StatModel, from: string, to: string): StatModel {
  const move = (p: string) => (p === from ? to : p);
  return {
    ...m,
    programs: m.programs.map((p) => (p.code === from ? { ...p, code: to } : p)),
    lines: m.lines.map((l) => ({ ...l, program: move(l.program) })),
    cohorts: m.cohorts.map((c) => ({ ...c, program: move(c.program) })),
    rates: m.rates.map((r) => ({ ...r, weights: rekey(r.weights, from, to) })),
    params: {
      ...m.params,
      permanents: m.params.permanents.map((x) => ({ ...x, program: move(x.program) })),
    },
    scenario: { ...m.scenario, cursorsPpm: rekey(m.scenario.cursorsPpm, from, to) },
    variants: m.variants.map((v) => ({ ...v, cursorsPpm: rekey(v.cursorsPpm, from, to) })),
  };
}

/** Removes an unused program and what refers to it (weights, permanents, cursors). */
export function removeProgram(m: StatModel, code: string): StatModel {
  const drop = <T>(record: Record<string, T>) =>
    Object.fromEntries(Object.entries(record).filter(([k]) => k !== code));
  return {
    ...m,
    programs: m.programs.filter((p) => p.code !== code),
    rates: m.rates.map((r) => ({ ...r, weights: drop(r.weights) })),
    params: { ...m.params, permanents: m.params.permanents.filter((x) => x.program !== code) },
    scenario: { ...m.scenario, cursorsPpm: drop(m.scenario.cursorsPpm) },
    variants: m.variants.map((v) => ({ ...v, cursorsPpm: drop(v.cursorsPpm) })),
  };
}

/** Permanent staff costs of a program (payroll, share, hourly cost), zero when not entered. */
export function permanentsOf(m: StatModel, program: string): ProgramPermanents {
  return (
    m.params.permanents.find((x) => x.program === program) ?? {
      program,
      payrollCents: 0,
      sharePpm: 0,
      hourlyCents: 0,
    }
  );
}

export function setPermanents(m: StatModel, value: ProgramPermanents): StatModel {
  const others = m.params.permanents.filter((x) => x.program !== value.program);
  return { ...m, params: { ...m.params, permanents: [...others, value] } };
}

// --------------------------------------------------------------- cohorts

/** New curriculum of a program: one empty line, to be filled in. */
export function newCurriculum(m: StatModel, program: string, name: string): StatModel {
  return addLine(m, program, name);
}

/** New cohort of a program, following its first curriculum. */
export function addCohort(m: StatModel, program: string): StatModel {
  const level = Math.max(0, ...m.cohorts.filter((c) => c.program === program).map((c) => c.level)) + 1;
  const cohort: Cohort = {
    label: `${program} ${level}`,
    program,
    level,
    curriculum: curriculaOf(m, program)[0] ?? '',
    headcount: 0,
  };
  return { ...m, cohorts: [...m.cohorts, cohort] };
}

export function setCohort(m: StatModel, index: number, cohort: Cohort): StatModel {
  return { ...m, cohorts: m.cohorts.map((c, i) => (i === index ? cohort : c)) };
}

export function removeCohort(m: StatModel, index: number): StatModel {
  return { ...m, cohorts: m.cohorts.filter((_, i) => i !== index) };
}
