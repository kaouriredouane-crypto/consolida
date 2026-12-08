import { CopyPlus, FilePlus2, PencilLine, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { StatModel } from '@/backend/generated/StatModel';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Select } from '@/components/ui/field';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import { CurriculumLines } from './curriculum-lines';
import {
  addLine,
  curriculaOf,
  curriculumInUse,
  deleteCurriculum,
  duplicateCurriculum,
  newCurriculum,
  removeLine,
  renameCurriculum,
  setLine,
} from './model-ops';
import { NameDialog } from './name-dialog';

interface Props {
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

type Dialog = 'new' | 'copy' | 'rename' | 'delete' | null;

/** Versioned curricula of each program (EX-PE10): lines, copies, names. */
export function CurriculaEditor({ model, disabled, onChange }: Props) {
  const { t } = useCodeT();
  const [chosen, setProgram] = useState(model.programs[0]?.code ?? '');
  const program = model.programs.some((p) => p.code === chosen) ? chosen : (model.programs[0]?.code ?? '');
  const list = curriculaOf(model, program);
  const [picked, setPicked] = useState(list[0] ?? '');
  const [dialog, setDialog] = useState<Dialog>(null);
  const curriculum = list.includes(picked) ? picked : (list[0] ?? '');
  const followers = model.cohorts.filter((c) => c.program === program && c.curriculum === curriculum);
  const rows = model.lines
    .map((line, index) => ({ line, index }))
    .filter(({ line }) => line.program === program && line.curriculum === curriculum);
  const close = () => setDialog(null);
  return (
    <div className="flex flex-col gap-4" data-testid="hyp-curricula">
      <div className="flex flex-wrap items-end gap-3">
        <label className="flex flex-col gap-1 text-caption text-text-2">
          {t('pedagogy.edit.curricula.program')}
          <Select
            value={program}
            className="h-9 w-44"
            data-testid="hyp-curricula-program"
            onChange={(e) => {
              setProgram(e.target.value);
              setPicked(curriculaOf(model, e.target.value)[0] ?? '');
            }}
          >
            {model.programs.map((p) => (
              <option key={p.code} value={p.code}>
                {p.label || p.code}
              </option>
            ))}
          </Select>
        </label>
        <label className="flex flex-col gap-1 text-caption text-text-2">
          {t('pedagogy.edit.curricula.curriculum')}
          <Select
            value={curriculum}
            className="h-9 w-48"
            data-testid="hyp-curricula-pick"
            onChange={(e) => setPicked(e.target.value)}
          >
            {list.map((c) => (
              <option key={c} value={c}>
                {c}
              </option>
            ))}
          </Select>
        </label>
        <StatusChip tone={followers.length ? 'accent' : 'neutral'} className="mb-2">
          {followers.length
            ? t('pedagogy.edit.curricula.followed', { count: followers.length })
            : t('pedagogy.edit.curricula.draft')}
        </StatusChip>
        <div className="ms-auto flex flex-wrap gap-2">
          <Button
            variant="secondary"
            size="sm"
            disabled={disabled || !program}
            onClick={() => setDialog('new')}
            data-testid="hyp-curricula-new"
          >
            <FilePlus2 aria-hidden="true" />
            {t('pedagogy.edit.curricula.new')}
          </Button>
          <Button
            variant="secondary"
            size="sm"
            disabled={disabled || !curriculum}
            onClick={() => setDialog('copy')}
            data-testid="hyp-curricula-copy"
          >
            <CopyPlus aria-hidden="true" />
            {t('pedagogy.edit.curricula.copy')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={disabled || !curriculum}
            onClick={() => setDialog('rename')}
          >
            <PencilLine aria-hidden="true" />
            {t('pedagogy.edit.curricula.rename')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={disabled || !curriculum || curriculumInUse(model, program, curriculum)}
            title={
              curriculumInUse(model, program, curriculum) ? t('pedagogy.edit.curricula.inUse') : undefined
            }
            onClick={() => setDialog('delete')}
          >
            <Trash2 aria-hidden="true" />
            {t('pedagogy.edit.curricula.delete')}
          </Button>
          <Button
            variant="secondary"
            size="sm"
            disabled={disabled || !curriculum}
            onClick={() => onChange(addLine(model, program, curriculum))}
            data-testid="hyp-curricula-add"
          >
            <Plus aria-hidden="true" />
            {t('pedagogy.edit.curricula.addLine')}
          </Button>
        </div>
      </div>
      <p className="text-caption text-text-3">
        {!program
          ? t('pedagogy.edit.curricula.noProgram')
          : !curriculum
            ? t('pedagogy.edit.curricula.none')
            : t('pedagogy.edit.curricula.help')}
      </p>
      <CurriculumLines
        key={`${program}/${curriculum}`}
        rows={rows}
        disabled={disabled}
        onChange={(i, line) => onChange(setLine(model, i, line))}
        onRemove={(i) => onChange(removeLine(model, i))}
      />
      <NameDialog
        key={`new-${program}`}
        open={dialog === 'new'}
        title={t('pedagogy.edit.curricula.newTitle')}
        body={t('pedagogy.edit.curricula.newBody')}
        initial=""
        taken={list}
        testId="hyp-curricula-new-dialog"
        onCancel={close}
        onSubmit={(name) => {
          onChange(newCurriculum(model, program, name));
          setPicked(name);
          close();
        }}
      />
      <NameDialog
        key={`copy-${curriculum}`}
        open={dialog === 'copy'}
        title={t('pedagogy.edit.curricula.copyTitle')}
        body={t('pedagogy.edit.curricula.copyBody', { name: curriculum })}
        initial={`${curriculum} (2)`}
        taken={list}
        testId="hyp-curricula-copy-dialog"
        onCancel={close}
        onSubmit={(name) => {
          onChange(duplicateCurriculum(model, program, curriculum, name));
          setPicked(name);
          close();
        }}
      />
      <NameDialog
        key={`rename-${curriculum}`}
        open={dialog === 'rename'}
        title={t('pedagogy.edit.curricula.renameTitle')}
        body={t('pedagogy.edit.curricula.renameBody')}
        initial={curriculum}
        taken={list.filter((c) => c !== curriculum)}
        testId="hyp-curricula-rename-dialog"
        onCancel={close}
        onSubmit={(name) => {
          onChange(renameCurriculum(model, program, curriculum, name));
          setPicked(name);
          close();
        }}
      />
      <ConfirmDialog
        open={dialog === 'delete'}
        title={t('pedagogy.edit.curricula.deleteTitle')}
        body={t('pedagogy.edit.curricula.deleteBody', { name: curriculum, count: rows.length })}
        confirmLabel={t('pedagogy.edit.curricula.delete')}
        cancelLabel={t('settings.cancel')}
        onCancel={close}
        onConfirm={() => {
          onChange(deleteCurriculum(model, program, curriculum));
          setPicked('');
          close();
        }}
      />
    </div>
  );
}
