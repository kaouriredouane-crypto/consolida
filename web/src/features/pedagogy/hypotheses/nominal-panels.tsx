import type { NomModel } from '@/backend/generated/NomModel';
import { AssignmentsEditor } from './assignments-editor';
import { HeadcountsEditor } from './headcounts-editor';
import { NaturesEditor } from './natures-editor';
import { NOM_FIELDS } from './param-fields';
import { ParamsEditor } from './params-editor';
import { TeachersEditor } from './teachers-editor';
import { TeachingCalendarEditor } from './teaching-calendar-editor';

export type NominalTab = 'params' | 'headcounts' | 'natures' | 'calendar' | 'assignments' | 'teachers';

interface Props {
  tab: NominalTab;
  model: NomModel;
  disabled: boolean;
  onChange: (model: NomModel) => void;
}

/** Editors of the nominative method. */
export function NominalPanels({ tab, model: n, disabled, onChange }: Props) {
  switch (tab) {
    case 'params':
      return (
        <ParamsEditor
          model={n.params}
          fields={NOM_FIELDS}
          disabled={disabled}
          onChange={(params) => onChange({ ...n, params })}
        />
      );
    case 'headcounts':
      return (
        <HeadcountsEditor
          rows={n.cohorts.map((c) => ({ label: c.label, detail: String(c.year), headcount: c.headcount }))}
          disabled={disabled}
          onChange={(i, headcount) =>
            onChange({ ...n, cohorts: n.cohorts.map((c, k) => (k === i ? { ...c, headcount } : c)) })
          }
        />
      );
    case 'natures':
      return (
        <NaturesEditor
          rows={n.natures}
          used={new Set(n.assignments.map((a) => a.nature.trim().toLowerCase()))}
          disabled={disabled}
          onChange={(natures) => onChange({ ...n, natures })}
        />
      );
    case 'calendar':
      return (
        <TeachingCalendarEditor
          rows={n.calendar}
          disabled={disabled}
          onChange={(calendar) => onChange({ ...n, calendar })}
        />
      );
    case 'assignments':
      return (
        <AssignmentsEditor
          rows={n.assignments}
          teachers={n.teachers}
          disabled={disabled}
          onChange={(i, row) =>
            onChange({ ...n, assignments: n.assignments.map((a, k) => (k === i ? row : a)) })
          }
        />
      );
    case 'teachers':
      return (
        <TeachersEditor
          rows={n.teachers}
          disabled={disabled}
          onChange={(i, row) => onChange({ ...n, teachers: n.teachers.map((x, k) => (k === i ? row : x)) })}
        />
      );
  }
}
