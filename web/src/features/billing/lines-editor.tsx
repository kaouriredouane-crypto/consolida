import { Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, parsePercent, parseScaled } from '@/lib/parse-input';
import { DEFAULT_ACCOUNT, VAT_RATES } from './format';

/** A line as typed: text fields, parsed on submit. */
export interface LineDraft {
  label: string;
  qty: string;
  unit: string;
  discount: string;
  vatBps: number;
  account: string;
}

export const newLine = (vatBps: number): LineDraft => ({
  label: '',
  qty: '1',
  unit: '',
  discount: '',
  vatBps,
  account: DEFAULT_ACCOUNT,
});

/** Integer units of a line, or `null` when a field is not a valid figure. */
export function parseLine(l: LineDraft) {
  const qtyMilli = parseScaled(l.qty, 3);
  const unitCents = parseMoney(l.unit);
  const discountBps = l.discount.trim() === '' ? 0 : parsePercent(l.discount);
  if (qtyMilli === null || unitCents === null || discountBps === null || l.label.trim() === '') return null;
  return { label: l.label, qtyMilli, unitCents, discountBps, vatBps: l.vatBps, account: l.account };
}

interface Props {
  lines: LineDraft[];
  onChange: (lines: LineDraft[]) => void;
}

/** The lines of an invoice: label, quantity, unit price, discount, VAT rate and revenue account. */
export function LinesEditor({ lines, onChange }: Props) {
  const { t } = useCodeT();
  const set = (i: number, patch: Partial<LineDraft>) =>
    onChange(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)));
  const cell = 'h-9 px-2 text-small';
  return (
    <div className="flex flex-col gap-2" data-testid="bl-lines">
      <div className="scroll-region overflow-x-auto">
        <table className="w-full min-w-[44rem] text-small">
          <caption className="sr-only">{t('billing.lines.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="px-1 py-1 text-start font-medium">
                {t('billing.lines.label')}
              </th>
              <th scope="col" className="w-20 px-1 py-1 text-end font-medium">
                {t('billing.lines.qty')}
              </th>
              <th scope="col" className="w-28 px-1 py-1 text-end font-medium">
                {t('billing.lines.unit')}
              </th>
              <th scope="col" className="w-20 px-1 py-1 text-end font-medium">
                {t('billing.lines.discount')}
              </th>
              <th scope="col" className="w-28 px-1 py-1 text-start font-medium">
                {t('billing.lines.vat')}
              </th>
              <th scope="col" className="w-24 px-1 py-1 text-start font-medium">
                {t('billing.lines.account')}
              </th>
              <th scope="col" className="w-10">
                <span className="sr-only">{t('receivables.sources.actions')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {lines.map((l, i) => {
              const n = i + 1;
              return (
                <tr key={i}>
                  <td className="px-1 py-1">
                    <Input
                      className={cell}
                      value={l.label}
                      maxLength={500}
                      aria-label={t('billing.lines.labelN', { n })}
                      data-testid={`bl-line-label-${i}`}
                      onChange={(e) => set(i, { label: e.target.value })}
                    />
                  </td>
                  <td className="px-1 py-1">
                    <Input
                      className={`${cell} text-end`}
                      inputMode="decimal"
                      value={l.qty}
                      invalid={parseScaled(l.qty, 3) === null}
                      aria-label={t('billing.lines.qtyN', { n })}
                      data-testid={`bl-line-qty-${i}`}
                      onChange={(e) => set(i, { qty: e.target.value })}
                    />
                  </td>
                  <td className="px-1 py-1">
                    <Input
                      className={`${cell} text-end`}
                      inputMode="decimal"
                      value={l.unit}
                      invalid={l.unit !== '' && parseMoney(l.unit) === null}
                      aria-label={t('billing.lines.unitN', { n })}
                      data-testid={`bl-line-unit-${i}`}
                      onChange={(e) => set(i, { unit: e.target.value })}
                    />
                  </td>
                  <td className="px-1 py-1">
                    <Input
                      className={`${cell} text-end`}
                      inputMode="decimal"
                      value={l.discount}
                      placeholder="0"
                      invalid={l.discount !== '' && parsePercent(l.discount) === null}
                      aria-label={t('billing.lines.discountN', { n })}
                      data-testid={`bl-line-discount-${i}`}
                      onChange={(e) => set(i, { discount: e.target.value })}
                    />
                  </td>
                  <td className="px-1 py-1">
                    <Select
                      className={cell}
                      value={l.vatBps}
                      aria-label={t('billing.lines.vatN', { n })}
                      data-testid={`bl-line-vat-${i}`}
                      onChange={(e) => set(i, { vatBps: Number(e.target.value) })}
                    >
                      {VAT_RATES.map((r) => (
                        <option key={r} value={r}>
                          {r === 0 ? t('billing.vatExempt') : formatBps(r)}
                        </option>
                      ))}
                    </Select>
                  </td>
                  <td className="px-1 py-1">
                    <Input
                      className={`${cell} font-mono`}
                      inputMode="numeric"
                      value={l.account}
                      maxLength={10}
                      aria-label={t('billing.lines.accountN', { n })}
                      data-testid={`bl-line-account-${i}`}
                      onChange={(e) => set(i, { account: e.target.value.replace(/\D/g, '') })}
                    />
                  </td>
                  <td className="px-1 py-1 text-end">
                    <Button
                      variant="ghost"
                      size="icon"
                      disabled={lines.length === 1}
                      aria-label={t('billing.lines.remove', { n })}
                      onClick={() => onChange(lines.filter((_, j) => j !== i))}
                    >
                      <Trash2 aria-hidden="true" />
                    </Button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <div>
        <Button
          variant="secondary"
          size="sm"
          data-testid="bl-line-add"
          onClick={() => onChange([...lines, newLine(lines[lines.length - 1]?.vatBps ?? 2000)])}
        >
          <Plus aria-hidden="true" />
          {t('billing.lines.add')}
        </Button>
      </div>
    </div>
  );
}
