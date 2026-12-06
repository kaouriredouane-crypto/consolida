import type { ShareRow, ShareSheet, ShareSnapshot } from '../../web/src/features/share/snapshot-types';
import { renderChart } from './charts';
import { h } from './dom';
import { formatDate, t } from './i18n';

/**
 * Reading screen of a share (DESIGN §8): pages in a side list on a
 * computer, in a tab bar at the bottom of a phone; each view is a card with
 * its message title, its chart, its table and its source line.
 */
const MOBILE = '(max-width: 720px)';
/** Value columns kept on a phone; the others are in the row detail. */
const MOBILE_VALUES = 2;

function isMobile(): boolean {
  return window.matchMedia(MOBILE).matches;
}

function detailDialog(sheet: ShareSheet, row: ShareRow): HTMLDialogElement {
  const dialog = h(
    'dialog',
    { class: 'detail', 'aria-label': t('detail') },
    h(
      'h3',
      {},
      row.cells
        .slice(0, sheet.labelCols)
        .map((c) => c.t)
        .filter(Boolean)
        .join(' · '),
    ),
    h(
      'dl',
      {},
      ...sheet.header.slice(sheet.labelCols).flatMap((head, i) => {
        const c = row.cells[sheet.labelCols + i];
        return [h('dt', {}, head), h('dd', {}, c?.x ?? c?.t ?? '')];
      }),
    ),
  );
  const close = h('button', { type: 'button', class: 'button' }, t('close'));
  close.addEventListener('click', () => {
    dialog.close();
    dialog.remove();
  });
  dialog.append(close);
  dialog.addEventListener('close', () => dialog.remove());
  return dialog;
}

function table(sheet: ShareSheet, mobile: boolean): HTMLElement {
  const values = sheet.header.length - sheet.labelCols;
  const keep = mobile ? Math.min(values, MOBILE_VALUES) : values;
  const cols = [...Array(sheet.labelCols + keep).keys()];
  const reduced = keep < values;
  const head = h(
    'thead',
    {},
    h(
      'tr',
      {},
      ...cols.map((i) =>
        h('th', { scope: 'col', class: i < sheet.labelCols ? '' : 'num' }, sheet.header[i] ?? ''),
      ),
    ),
  );
  const body = h('tbody');
  for (const row of sheet.rows) {
    const tr = h(
      'tr',
      { class: row.bold ? 'bold' : undefined },
      ...cols.map((i) => {
        const c = row.cells[i];
        return h(
          i < sheet.labelCols ? 'th' : 'td',
          { class: c?.n ? 'num' : undefined, title: c?.x, scope: i < sheet.labelCols ? 'row' : undefined },
          c?.t ?? '',
        );
      }),
    );
    if (reduced) {
      tr.tabIndex = 0;
      tr.classList.add('tap');
      const open = () => {
        const d = detailDialog(sheet, row);
        document.body.append(d);
        d.showModal();
      };
      tr.addEventListener('click', open);
      tr.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') open();
      });
    }
    body.append(tr);
  }
  return h(
    'div',
    { class: 'table-wrap' },
    reduced ? h('p', { class: 'hint' }, t('more')) : null,
    h('table', {}, head, body),
  );
}

function sheetCard(sheet: ShareSheet, mobile: boolean, width: number): HTMLElement {
  return h(
    'article',
    { class: 'card', 'data-testid': 'viewer-sheet' },
    h('h2', {}, sheet.title),
    h('p', { class: 'subtitle' }, sheet.subtitle),
    sheet.chart ? renderChart(sheet.chart, width, mobile ? 240 : 300) : null,
    sheet.header.length ? h('p', { class: 'unit' }, sheet.unitNote) : null,
    sheet.header.length ? table(sheet, mobile) : null,
    h('p', { class: 'source' }, sheet.source),
  );
}

export function renderSnapshot(root: HTMLElement, snap: ShareSnapshot): void {
  let current = 0;
  const content = h('section', { class: 'content', 'aria-live': 'polite' });
  const nav = h('nav', { class: 'pages', 'aria-label': t('pages') });

  const draw = () => {
    const mobile = isMobile();
    const width = Math.min(content.clientWidth || window.innerWidth, 1100) - (mobile ? 32 : 48);
    const page = snap.pages[current];
    content.replaceChildren(
      h('h1', { class: 'page-title' }, page?.title ?? ''),
      ...(page?.sheets ?? []).map((sh) => sheetCard(sh, mobile, Math.max(240, width))),
    );
    nav
      .querySelectorAll('button')
      .forEach((b, i) => b.setAttribute('aria-current', i === current ? 'page' : 'false'));
  };

  snap.pages.forEach((p, i) => {
    const b = h('button', { type: 'button', 'data-testid': 'viewer-tab' }, p.title);
    b.addEventListener('click', () => {
      current = i;
      draw();
      window.scrollTo({ top: 0 });
    });
    nav.append(b);
  });

  const header = h(
    'header',
    { class: 'top' },
    h('div', {}, h('p', { class: 'holding' }, snap.holding), h('p', { class: 'share-title' }, snap.title)),
  );
  const banner = h(
    'p',
    { class: 'banner', 'data-testid': 'viewer-banner' },
    t('expiresOn', { date: formatDate(snap.expiresMs) }),
  );
  const meta = h(
    'p',
    { class: 'meta' },
    t('sharedBy', { author: snap.author, date: formatDate(Date.parse(snap.generatedAt)) }),
  );
  root.replaceChildren(header, banner, h('div', { class: 'layout' }, nav, h('main', {}, content, meta)));
  root.dataset.screen = 'snapshot';
  draw();
  let timer = 0;
  let lastMobile = isMobile();
  let lastWidth = window.innerWidth;
  window.addEventListener('resize', () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => {
      if (isMobile() !== lastMobile || Math.abs(window.innerWidth - lastWidth) > 40) {
        lastMobile = isMobile();
        lastWidth = window.innerWidth;
        draw();
      }
    }, 150);
  });
}
