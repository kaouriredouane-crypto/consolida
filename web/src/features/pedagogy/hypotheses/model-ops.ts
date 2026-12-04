import type { CurriculumLine } from '@/backend/generated/CurriculumLine';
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
