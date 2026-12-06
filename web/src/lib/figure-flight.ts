/**
 * « Le chiffre qui remonte » (DESIGN §5, signature): the figure the user
 * opens glides from where it was clicked to the head of the drill panel,
 * then the source lines arrive under it. Pure presentation: no business
 * value is computed here, only positions read from the DOM.
 *
 * Markup contract:
 * - `data-flight-origin` on the element whose text flies (a KPI value, a
 *   table cell); its value names the landing slot: `value` (default),
 *   `reference` or `variance`;
 * - `data-flight-scope` on a clickable container whose origin is inside it
 *   (a KPI card and its « Détail » link, a table row).
 */

export type FlightSlot = 'value' | 'reference' | 'variance';

interface Origin {
  slot: FlightSlot;
  rect: DOMRect;
  text: string;
  font: string;
  color: string;
  at: number;
}

/** An origin older than this is ignored (the panel opened for another reason). */
const MAX_AGE_MS = 1500;
const DURATION_MS = 480;
const EASING = 'cubic-bezier(0.2, 0.8, 0.2, 1)';

let last: Origin | null = null;

function reducedMotion(): boolean {
  return (
    typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}

function originOf(target: EventTarget | null): Element | null {
  const el = target instanceof Element ? target : null;
  if (!el) return null;
  const scope = el.closest('[data-flight-scope]');
  if (scope)
    return scope.matches('[data-flight-origin]') ? scope : scope.querySelector('[data-flight-origin]');
  return el.closest('[data-flight-origin]');
}

/** Remembers the figure under a click or an Enter / Space key press. */
export function recordFlightOrigin(target: EventTarget | null): void {
  const el = originOf(target);
  if (!el) return;
  const style = getComputedStyle(el);
  const slot = el.getAttribute('data-flight-origin');
  last = {
    slot: slot === 'reference' || slot === 'variance' ? slot : 'value',
    rect: el.getBoundingClientRect(),
    text: (el.textContent ?? '').trim(),
    font: `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`,
    color: style.color,
    at: performance.now(),
  };
}

let installed = false;

/** Listens once, in the capture phase, so that every opener is covered. */
export function installFigureFlight(): void {
  if (installed || typeof document === 'undefined') return;
  installed = true;
  document.addEventListener('click', (e) => recordFlightOrigin(e.target), true);
  document.addEventListener(
    'keydown',
    (e) => {
      if (e.key === 'Enter' || e.key === ' ') recordFlightOrigin(e.target);
    },
    true,
  );
}

/**
 * Flies the remembered figure onto the target of its slot: a ghost of the clicked text
 * travels and scales to the target's box, then hands over to the real
 * value, which fades in. Does nothing without a fresh origin, or when the
 * user asked for reduced motion.
 */
export function flyTo(targets: Partial<Record<FlightSlot, HTMLElement | null>>): void {
  const origin = last;
  last = null;
  if (!origin || performance.now() - origin.at > MAX_AGE_MS || reducedMotion()) return;
  const target = targets[origin.slot] ?? targets.value;
  if (!target || typeof target.animate !== 'function') return;
  const to = target.getBoundingClientRect();
  if (to.width === 0 || origin.rect.width === 0) return;

  // Marks the landing (read by the end-to-end tests).
  target.dataset.flownFrom = origin.text;
  const ghost = document.createElement('span');
  ghost.textContent = origin.text;
  ghost.setAttribute('aria-hidden', 'true');
  Object.assign(ghost.style, {
    position: 'fixed',
    left: `${origin.rect.left}px`,
    top: `${origin.rect.top}px`,
    font: origin.font,
    color: origin.color,
    whiteSpace: 'nowrap',
    fontVariantNumeric: 'tabular-nums',
    transformOrigin: 'left top',
    pointerEvents: 'none',
    zIndex: '1000',
  });
  document.body.append(ghost);

  const scale = to.height / Math.max(1, origin.rect.height);
  const dx = to.left - origin.rect.left;
  const dy = to.top - origin.rect.top;
  const flight = ghost.animate(
    [
      { transform: 'translate(0, 0) scale(1)', opacity: 1 },
      { transform: `translate(${dx}px, ${dy}px) scale(${scale})`, opacity: 1, offset: 0.8 },
      { transform: `translate(${dx}px, ${dy}px) scale(${scale})`, opacity: 0 },
    ],
    { duration: DURATION_MS, easing: EASING },
  );
  target.animate([{ opacity: 0 }, { opacity: 0, offset: 0.7 }, { opacity: 1 }], {
    duration: DURATION_MS,
    easing: 'linear',
  });
  const done = () => ghost.remove();
  flight.onfinish = done;
  flight.oncancel = done;
}
