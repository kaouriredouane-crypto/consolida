import type { QrMatrix } from '@/backend/generated/QrMatrix';

/** Quiet zone around the code, in modules (ISO/IEC 18004). */
const QUIET = 4;

/**
 * QR code of a share link, computed by the core (`qrcodegen`) and drawn
 * here as squares: always dark on white, in both themes, so that every
 * phone can read it.
 */
export function ShareQr({ qr, label }: { qr: QrMatrix; label: string }) {
  const side = qr.size + QUIET * 2;
  const squares: string[] = [];
  qr.modules.forEach((dark, i) => {
    if (dark) squares.push(`M${(i % qr.size) + QUIET} ${Math.floor(i / qr.size) + QUIET}h1v1h-1z`);
  });
  return (
    <svg
      viewBox={`0 0 ${side} ${side}`}
      role="img"
      aria-label={label}
      className="size-48 rounded-md border border-border bg-white"
      shapeRendering="crispEdges"
      data-testid="share-qr"
    >
      <rect width={side} height={side} fill="#ffffff" />
      <path d={squares.join('')} fill="#0b0f19" />
    </svg>
  );
}
