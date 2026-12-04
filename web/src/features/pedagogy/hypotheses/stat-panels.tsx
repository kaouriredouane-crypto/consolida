import type { StatModel } from '@/backend/generated/StatModel';
import { CurriculaEditor } from './curricula-editor';
import { HeadcountsEditor } from './headcounts-editor';
import { curriculaOf } from './model-ops';
import { STAT_FIELDS } from './param-fields';
import { ParamsEditor } from './params-editor';
import { RatesEditor } from './rates-editor';
import { ScenariosEditor } from './scenarios-editor';

export type StatTab = 'params' | 'scenarios' | 'headcounts' | 'curricula' | 'rates';

interface Props {
  tab: StatTab;
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

/** Editors of the statistical method. */
export function StatPanels({ tab, model: s, disabled, onChange }: Props) {
  switch (tab) {
    case 'params':
      return <ParamsEditor model={s} fields={STAT_FIELDS} disabled={disabled} onChange={onChange} />;
    case 'scenarios':
      return <ScenariosEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'headcounts':
      return (
        <HeadcountsEditor
          rows={s.cohorts.map((c) => ({
            label: c.label,
            detail: c.program,
            headcount: c.headcount,
            curriculum: c.curriculum,
            curricula: curriculaOf(s, c.program),
          }))}
          disabled={disabled}
          onChange={(i, headcount) =>
            onChange({ ...s, cohorts: s.cohorts.map((c, k) => (k === i ? { ...c, headcount } : c)) })
          }
          onCurriculum={(i, curriculum) =>
            onChange({ ...s, cohorts: s.cohorts.map((c, k) => (k === i ? { ...c, curriculum } : c)) })
          }
        />
      );
    case 'curricula':
      return <CurriculaEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'rates':
      return (
        <RatesEditor
          rows={s.rates}
          programs={s.programs}
          disabled={disabled}
          onChange={(rates) => onChange({ ...s, rates })}
        />
      );
  }
}
