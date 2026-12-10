import { useState } from 'react';
import type { Employee } from '@/backend/generated/Employee';
import type { IfrsView } from '@/backend/generated/IfrsView';
import type { Lease } from '@/backend/generated/Lease';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { EmployeeDialog } from './employee-dialog';
import { LeaseDialog } from './lease-dialog';
import { LeasesCard } from './leases-card';
import { StaffCard } from './staff-card';
import { useEmployeeDelete, useEmployeeSave, useLeaseDelete, useLeaseSave } from './use-ifrs';

type Deleting = { kind: 'lease' | 'employee'; entity: string; code: string };

/** Lease contracts (IFRS 16) or staff census (IAS 19), with their dialogs. */
export function RegistersTab({ view, kind }: { view: IfrsView; kind: 'leases' | 'staff' }) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const leaseSave = useLeaseSave();
  const leaseDelete = useLeaseDelete();
  const employeeSave = useEmployeeSave();
  const employeeDelete = useEmployeeDelete();
  const [lease, setLease] = useState<{ initial: Lease | null } | null>(null);
  const [employee, setEmployee] = useState<{ initial: Employee | null } | null>(null);
  const [deleting, setDeleting] = useState<Deleting | null>(null);
  const remove = deleting?.kind === 'lease' ? leaseDelete : employeeDelete;
  const codes = view.entities.map((e) => e.code);
  return (
    <>
      {kind === 'leases' ? (
        <LeasesCard
          rows={view.leases}
          editable={view.locked ? [] : view.leaseEntities}
          onAdd={() => setLease({ initial: null })}
          onEdit={(l) => setLease({ initial: l })}
          onDelete={(l) => setDeleting({ kind: 'lease', entity: l.entity, code: l.code })}
        />
      ) : (
        <StaffCard
          employees={view.employees}
          staff={view.staff}
          canEdit={view.canEditStaff}
          onAdd={() => setEmployee({ initial: null })}
          onEdit={(e) => setEmployee({ initial: e })}
          onDelete={(e) => setDeleting({ kind: 'employee', entity: e.entity, code: e.code })}
        />
      )}
      {lease ? (
        <LeaseDialog
          initial={lease.initial}
          entities={view.leaseEntities}
          pending={leaseSave.isPending}
          error={leaseSave.isError ? errorMessage(t, leaseSave.error) : null}
          onClose={() => {
            leaseSave.reset();
            setLease(null);
          }}
          onSubmit={(l) =>
            leaseSave.mutate(
              {
                previous: lease.initial ? { entity: lease.initial.entity, code: lease.initial.code } : null,
                lease: l,
              },
              {
                onSuccess: () => {
                  push({ text: t('ifrs.toasts.leaseSaved', { code: l.code }) });
                  setLease(null);
                },
              },
            )
          }
        />
      ) : null}
      {employee ? (
        <EmployeeDialog
          initial={employee.initial}
          entities={codes}
          pending={employeeSave.isPending}
          error={employeeSave.isError ? errorMessage(t, employeeSave.error) : null}
          onClose={() => {
            employeeSave.reset();
            setEmployee(null);
          }}
          onSubmit={(e) =>
            employeeSave.mutate(
              {
                previous: employee.initial
                  ? { entity: employee.initial.entity, code: employee.initial.code }
                  : null,
                employee: e,
              },
              {
                onSuccess: () => {
                  push({ text: t('ifrs.toasts.employeeSaved', { code: e.code }) });
                  setEmployee(null);
                },
              },
            )
          }
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title={t('ifrs.deleteDialog.title', { code: deleting?.code ?? '' })}
        body={t(deleting?.kind === 'lease' ? 'ifrs.deleteDialog.lease' : 'ifrs.deleteDialog.employee')}
        confirmLabel={t('ifrs.deleteDialog.confirm')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={() => {
          remove.reset();
          setDeleting(null);
        }}
        onConfirm={() => {
          if (!deleting) return;
          const { code } = deleting;
          remove.mutate(
            { entity: deleting.entity, code },
            {
              onSuccess: () => {
                push({ text: t('ifrs.toasts.deleted', { code }) });
                setDeleting(null);
              },
            },
          );
        }}
      />
    </>
  );
}
