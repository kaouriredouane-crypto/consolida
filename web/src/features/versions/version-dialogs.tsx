import { useState } from 'react';
import type { Version } from '@/backend/generated/Version';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { VERSION_KINDS } from '@/features/settings/versions-section';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useDuplicateVersion, useUnlockVersion } from './use-workflow';

const MIN_REASON = 5;

/** Unlocking needs a reason, written to the audit log. */
export function UnlockDialog({ version, onClose }: { version: Version | null; onClose: () => void }) {
  const { t } = useCodeT();
  const unlock = useUnlockVersion();
  const [reason, setReason] = useState('');
  const close = () => {
    setReason('');
    unlock.reset();
    onClose();
  };
  return (
    <FormDialog
      open={version !== null}
      title={t('workflow.unlockTitle', { version: version?.code ?? '' })}
      body={t('workflow.unlockBody')}
      submitLabel={t('workflow.actions.unlock')}
      cancelLabel={t('settings.cancel')}
      canSubmit={reason.trim().length >= MIN_REASON}
      pending={unlock.isPending}
      error={unlock.error ? errorMessage(t, unlock.error) : null}
      destructive
      testId="unlock-dialog"
      onCancel={close}
      onSubmit={() => version && unlock.mutate({ code: version.code, reason }, { onSuccess: close })}
    >
      <Field label={t('workflow.reason')} help={t('workflow.reasonHelp')}>
        {(p) => (
          <textarea
            id={p.id}
            aria-describedby={p.describedBy}
            rows={3}
            maxLength={2000}
            value={reason}
            onChange={(e) => setReason(e.target.value)}
            className="w-full rounded-sm border border-border bg-surface px-3 py-2 text-body focus-visible:border-accent"
            data-testid="unlock-reason"
          />
        )}
      </Field>
    </FormDialog>
  );
}

/** Copies a version and its active data into a new draft (EX-V03). */
export function DuplicateDialog({ version, onClose }: { version: Version | null; onClose: () => void }) {
  const { t, tc } = useCodeT();
  const duplicate = useDuplicateVersion();
  const [code, setCode] = useState('');
  const [label, setLabel] = useState('');
  const [kind, setKind] = useState<string>('SCENARIO');
  const close = () => {
    setCode('');
    setLabel('');
    duplicate.reset();
    onClose();
  };
  return (
    <FormDialog
      open={version !== null}
      title={t('workflow.duplicateTitle', { version: version?.code ?? '' })}
      body={t('workflow.duplicateBody')}
      submitLabel={t('workflow.actions.duplicate')}
      cancelLabel={t('settings.cancel')}
      canSubmit={code.trim().length > 0 && label.trim().length > 0}
      pending={duplicate.isPending}
      error={duplicate.error ? errorMessage(t, duplicate.error) : null}
      testId="duplicate-dialog"
      onCancel={close}
      onSubmit={() =>
        version && duplicate.mutate({ source: version.code, code, label, kind }, { onSuccess: close })
      }
    >
      <Field label={t('workflow.code')}>
        {(p) => (
          <Input
            {...p}
            value={code}
            maxLength={20}
            onChange={(e) => setCode(e.target.value.toUpperCase())}
            className="font-mono"
            data-testid="duplicate-code"
          />
        )}
      </Field>
      <Field label={t('workflow.label')}>
        {(p) => (
          <Input
            {...p}
            value={label}
            maxLength={120}
            onChange={(e) => setLabel(e.target.value)}
            data-testid="duplicate-label"
          />
        )}
      </Field>
      <Field label={t('workflow.kind')}>
        {(p) => (
          <Select {...p} value={kind} onChange={(e) => setKind(e.target.value)} data-testid="duplicate-kind">
            {VERSION_KINDS.map((k) => (
              <option key={k} value={k}>
                {tc(`settings.versions.kinds.${k}`)}
              </option>
            ))}
          </Select>
        )}
      </Field>
    </FormDialog>
  );
}
