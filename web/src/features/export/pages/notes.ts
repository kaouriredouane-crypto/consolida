import type { Comment } from '@/backend/generated/Comment';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { Perimeter } from '@/backend/generated/Perimeter';
import { text, type XSheet } from '../document';
import type { Kit } from '../kit';

/** Filters of the page exported, to keep the comments that concern it. */
export interface NotesScope {
  version: string;
  from: string;
  to: string;
  perimeter: Perimeter;
}

/** Whether a comment concerns the version, the months and the perimeter shown. */
export function inScope(c: Comment, s: NotesScope): boolean {
  if (c.version !== s.version) return false;
  if (c.period && (c.period < s.from || c.period > s.to)) return false;
  if (s.perimeter.kind === 'ENTITIES') return s.perimeter.codes.includes(c.entity);
  if (s.perimeter.kind === 'BUS') return c.bu !== null && s.perimeter.codes.includes(c.bu);
  return true;
}

/**
 * Comments of the variances (PRD §14, EX-E01 « notes et commentaires »):
 * the core returns only those of the user's data scope; authors are
 * replaced by their codes when names are masked.
 */
export function notesSheet(
  comments: Comment[],
  s: NotesScope,
  kit: Kit,
  ctx: ExportContext,
  source: string,
): XSheet {
  const author = (c: Comment) => (ctx.maskNames ? (ctx.aliases[c.author] ?? '') : c.authorName);
  const kept = comments
    .filter((c) => inScope(c, s))
    .sort((a, b) => a.account.localeCompare(b.account) || a.entity.localeCompare(b.entity) || a.id - b.id);
  return {
    name: kit.tr('export.pdf.notes'),
    title: kit.tr('export.pdf.notesTitle', { version: kit.labels.version(s.version) }),
    subtitle: kit.scope(kit.tr('export.pdf.notes'), false),
    source,
    header: [
      kit.tr('common.account'),
      kit.tr('common.entity'),
      kit.tr('export.pdf.period'),
      kit.tr('export.pdf.author'),
      kit.tr('comments.body'),
      kit.tr('export.status'),
    ],
    rows: kept.map((c) => [
      text(kit.labels.account(c.account)),
      text(c.bu ? `${kit.labels.entity(c.entity)} · ${kit.labels.bu(c.bu)}` : kit.labels.entity(c.entity)),
      text(c.period ? kit.period(c.period) : kit.tr('export.pdf.allMonths')),
      text(author(c)),
      text(c.parent ? `› ${c.body}` : c.body),
      text(c.parent ? '' : c.status === 'RESOLVED' ? kit.tr('comments.resolved') : kit.tr('export.pdf.open')),
    ]),
    labelCols: 6,
    widths: [2, 2, 1.1, 0.9, 5, 1],
  };
}
