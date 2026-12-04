import { describe, expect, it } from 'vitest';
import type { StatModel } from '@/backend/generated/StatModel';
import type { StatScenario } from '@/backend/generated/StatScenario';
import {
  activate,
  addLine,
  addVariant,
  curriculaOf,
  curriculumInUse,
  deleteCurriculum,
  duplicateCurriculum,
  freeName,
  removeVariant,
  renameCurriculum,
  scenariosOf,
} from './model-ops';

const scenario = (code: string): StatScenario => ({
  code,
  headcountVarPpm: 0,
  cursorsPpm: { MED: 0 },
  vacSharePpm: 400_000,
  rateVarPpm: 0,
  rateMode: 'AVERAGE',
  internshipVarPpm: 0,
  sizeVarPpm: 0,
  rasRatePpm: 300_000,
});

function model(): StatModel {
  const base = addLine(
    { lines: [], cohorts: [], scenario: scenario('Central'), variants: [] } as unknown as StatModel,
    'MED',
    'Nouveau',
  );
  const first = base.lines[0];
  if (!first) throw new Error('no line');
  return {
    ...base,
    lines: [...base.lines, { ...first, curriculum: 'Ancien', year: 4 }],
    cohorts: [{ label: 'MED N1', program: 'MED', level: 1, curriculum: 'Nouveau', headcount: 100 }],
  };
}

describe('curriculum edits', () => {
  it('copies a curriculum under a new name and keeps the original', () => {
    const m = duplicateCurriculum(model(), 'MED', 'Nouveau', 'Nouveau 2027');
    expect(curriculaOf(m, 'MED')).toEqual(['Nouveau', 'Ancien', 'Nouveau 2027']);
    expect(m.lines.filter((l) => l.curriculum === 'Nouveau 2027')).toHaveLength(1);
  });

  it('renames the cohorts with their curriculum', () => {
    const m = renameCurriculum(model(), 'MED', 'Nouveau', 'Réforme');
    expect(m.cohorts[0]?.curriculum).toBe('Réforme');
    expect(curriculumInUse(m, 'MED', 'Réforme')).toBe(true);
    expect(curriculumInUse(m, 'MED', 'Ancien')).toBe(false);
    expect(curriculaOf(deleteCurriculum(m, 'MED', 'Ancien'), 'MED')).toEqual(['Réforme']);
  });

  it('refuses an empty name or one already taken, whatever the case', () => {
    expect(freeName('  ', ['A'])).toBeNull();
    expect(freeName(' nouveau ', ['Nouveau'])).toBeNull();
    expect(freeName(' Nouveau 2027 ', ['Nouveau'])).toBe('Nouveau 2027');
  });
});

describe('scenario edits', () => {
  it('adds, activates and removes variants', () => {
    let m = addVariant(model(), 0, 'Haut');
    expect(scenariosOf(m).map((s) => s.code)).toEqual(['Central', 'Haut']);
    m = activate(m, 1);
    expect(m.scenario.code).toBe('Haut');
    expect(m.variants.map((s) => s.code)).toEqual(['Central']);
    expect(removeVariant(m, 0)).toBe(m);
    expect(removeVariant(m, 1).variants).toEqual([]);
  });
});
