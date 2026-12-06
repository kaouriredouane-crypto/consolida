import { h } from './dom';
import { KEY_PATTERN, Malformed, openWithKey, WrongCode } from './envelope';
import { formatDate, t } from './i18n';
import type { ShareSnapshot } from '../../web/src/features/share/snapshot-types';

/**
 * Viewer served on the local network (PRD §12, channel 1): the page is at
 * `/s/<token>` and the key of the snapshot in the fragment `#k=…`, which
 * the browser never sends. The PIN is checked by the server, which only
 * then delivers the sealed snapshot; the viewer decrypts it here. While
 * the share is read, the viewer asks the server every few seconds whether
 * the share is still open: a revocation closes it at once.
 */
export interface LanLink {
  token: string;
  key: string;
}

export interface Screens {
  message: (screen: string, title: string, body: string) => void;
  show: (snap: ShareSnapshot) => void;
  root: HTMLElement;
}

const TOKEN = /^\/s\/([A-Za-z0-9_-]{22})\/?$/;
/** How often an open share checks that it is still served. */
const WATCH_MS = 10_000;

/** The link of a network share, or `null` for a file. */
export function lanLink(): LanLink | 'incomplete' | null {
  const token = TOKEN.exec(window.location.pathname)?.[1];
  if (!token) return null;
  const key = new URLSearchParams(window.location.hash.slice(1)).get('k') ?? '';
  return KEY_PATTERN.test(key) ? { token, key } : 'incomplete';
}

interface Info {
  state: 'ACTIVE' | 'BLOCKED' | 'EXPIRED';
  expires?: number;
}

async function info(token: string): Promise<Info | null> {
  try {
    const r = await fetch(`/s/${token}/info`, { cache: 'no-store' });
    if (r.status === 410) return { state: 'EXPIRED' };
    if (!r.ok) return null;
    return (await r.json()) as Info;
  } catch {
    return null;
  }
}

function closed(screens: Screens): void {
  screens.message('expired', t('expiredTitle'), t('closedBody'));
}

function blocked(screens: Screens): void {
  screens.message('blocked', t('blockedTitle'), t('blockedBody'));
}

/** Closes the share once it expires, is revoked or blocked. */
function watch(link: LanLink, screens: Screens): void {
  const id = window.setInterval(() => {
    void info(link.token).then((i) => {
      if (i?.state === 'EXPIRED') {
        window.clearInterval(id);
        closed(screens);
      }
    });
  }, WATCH_MS);
}

function pinForm(link: LanLink, expires: number, screens: Screens): void {
  const input = h('input', {
    id: 'pin',
    name: 'pin',
    autocomplete: 'one-time-code',
    inputmode: 'numeric',
    pattern: '[0-9 ]*',
    maxlength: 12,
    spellcheck: 'false',
    'data-testid': 'viewer-pin',
  });
  const error = h('p', { class: 'error', role: 'alert', 'data-testid': 'viewer-error' });
  const button = h(
    'button',
    { type: 'submit', class: 'button primary', 'data-testid': 'viewer-open' },
    t('open'),
  );
  const form = h(
    'form',
    { class: 'message', 'data-testid': 'viewer-lock' },
    h('p', { class: 'brand' }, 'Consolida'),
    h('h1', {}, t('pinTitle')),
    h('p', {}, t('pinHelp')),
    h('p', { class: 'banner' }, t('expiresOn', { date: formatDate(expires) })),
    h('label', { for: 'pin' }, t('pinLabel')),
    input,
    error,
    button,
  );
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    void (async () => {
      button.disabled = true;
      button.textContent = t('opening');
      error.textContent = '';
      try {
        const r = await fetch(`/s/${link.token}/open`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ pin: input.value }),
          cache: 'no-store',
        });
        if (r.status === 410) return closed(screens);
        if (r.status === 423) return blocked(screens);
        if (r.status === 401 || r.status === 400) {
          const body = (await r.json().catch(() => ({}))) as { remaining?: number };
          error.textContent = t('wrongPin', { n: String(body.remaining ?? '') });
          input.select();
          return;
        }
        if (!r.ok) throw new Error(String(r.status));
        const snap = await openWithKey(await r.text(), link.key);
        screens.show(snap);
        watch(link, screens);
      } catch (err) {
        if (err instanceof WrongCode || err instanceof Malformed) {
          screens.message('malformed', t('linkTitle'), t('linkBody'));
        } else {
          error.textContent = t('offline');
        }
      } finally {
        button.disabled = false;
        button.textContent = t('open');
      }
    })();
  });
  screens.root.replaceChildren(form);
  screens.root.dataset.screen = 'lock';
  input.focus();
}

/** Starts the viewer of a network share. */
export async function startLan(link: LanLink | 'incomplete', screens: Screens): Promise<void> {
  if (link === 'incomplete') return screens.message('malformed', t('linkTitle'), t('linkBody'));
  const i = await info(link.token);
  if (!i) return screens.message('offline', t('malformedTitle'), t('offline'));
  if (i.state === 'EXPIRED') return closed(screens);
  if (i.state === 'BLOCKED') return blocked(screens);
  pinForm(link, i.expires ?? 0, screens);
}
