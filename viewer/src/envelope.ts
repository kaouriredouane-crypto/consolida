import { xchacha20poly1305 } from '@noble/ciphers/chacha';
import { pbkdf2Async } from '@noble/hashes/pbkdf2';
import { sha256 } from '@noble/hashes/sha2';
import type { ShareSnapshot } from '../../web/src/features/share/snapshot-types';

/**
 * Opening of a share envelope (`consolida-core::share`, ARCHITECTURE §8):
 * `CSHARE1.<header>.<ciphertext>`, base64url. The header is in clear (the
 * expiry is read before the code is asked) and authenticated as the
 * associated data of XChaCha20-Poly1305. Pure JavaScript: it works offline
 * and in a non-secure (HTTP) context.
 */
export interface EnvelopeHeader {
  v: number;
  /** Code of a file (channel 3), or key of a link (local network). */
  kdf: 'PBKDF2-SHA256' | 'KEY';
  iter: number;
  salt: string;
  nonce: string;
  created: number;
  expires: number;
}

export class WrongCode extends Error {}
export class Malformed extends Error {}

const CODE_ALPHABET = '23456789ABCDEFGHJKMNPQRSTUVWXYZ';
const MAX_ITERATIONS = 10_000_000;
const MAX_SNAPSHOT_BYTES = 32 * 1024 * 1024;

function fromBase64Url(text: string): Uint8Array {
  if (!/^[A-Za-z0-9_-]*$/.test(text)) throw new Malformed();
  const b64 = text.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - (text.length % 4)) % 4);
  const bin = atob(b64);
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}

function split(envelope: string): [string, string] {
  const parts = envelope.trim().split('.');
  if (parts.length !== 3 || parts[0] !== 'CSHARE1' || !parts[1] || !parts[2]) throw new Malformed();
  return [parts[1], parts[2]];
}

export function readHeader(envelope: string): EnvelopeHeader {
  const [headerText] = split(envelope);
  let header: EnvelopeHeader;
  try {
    header = JSON.parse(new TextDecoder().decode(fromBase64Url(headerText))) as EnvelopeHeader;
  } catch {
    throw new Malformed();
  }
  const kdfOk =
    header.kdf === 'PBKDF2-SHA256'
      ? Number.isInteger(header.iter) && header.iter > 0 && header.iter <= MAX_ITERATIONS
      : header.kdf === 'KEY' && header.iter === 0 && header.salt === '';
  const ok = header.v === 1 && kdfOk && Number.isFinite(header.expires);
  if (!ok) throw new Malformed();
  return header;
}

/** Code as typed: case, spaces and dashes are ignored; `null` if it cannot be a code. */
export function normalizeCode(typed: string): string | null {
  const code = typed.replace(/[\s-]/g, '').toUpperCase();
  return code.length === 12 && [...code].every((c) => CODE_ALPHABET.includes(c)) ? code : null;
}

async function inflate(data: Uint8Array): Promise<string> {
  const stream = new Blob([data as BlobPart]).stream().pipeThrough(new DecompressionStream('deflate'));
  const reader = stream.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.byteLength;
    if (size > MAX_SNAPSHOT_BYTES) throw new Malformed();
    chunks.push(value);
  }
  const all = new Uint8Array(size);
  let at = 0;
  for (const c of chunks) {
    all.set(c, at);
    at += c.byteLength;
  }
  return new TextDecoder().decode(all);
}

async function decrypt(envelope: string, key: Uint8Array): Promise<ShareSnapshot> {
  const [headerText, sealedText] = split(envelope);
  const header = readHeader(envelope);
  const nonce = fromBase64Url(header.nonce);
  if (nonce.length !== 24) throw new Malformed();
  let compressed: Uint8Array;
  try {
    compressed = xchacha20poly1305(key, nonce, new TextEncoder().encode(headerText)).decrypt(
      fromBase64Url(sealedText),
    );
  } catch {
    throw new WrongCode();
  } finally {
    key.fill(0);
  }
  try {
    return JSON.parse(await inflate(compressed)) as ShareSnapshot;
  } catch {
    throw new Malformed();
  }
}

/** Opens the envelope of a file with its code; throws `WrongCode` or `Malformed`. */
export async function openWithCode(envelope: string, typed: string): Promise<ShareSnapshot> {
  const code = normalizeCode(typed);
  if (!code) throw new WrongCode();
  const header = readHeader(envelope);
  if (header.kdf !== 'PBKDF2-SHA256') throw new Malformed();
  const key = await pbkdf2Async(sha256, new TextEncoder().encode(code), fromBase64Url(header.salt), {
    c: header.iter,
    dkLen: 32,
  });
  return decrypt(envelope, key);
}

/** Text of a key, as written in the fragment of a link (`#k=…`). */
export const KEY_PATTERN = /^[A-Za-z0-9_-]{43}$/;

/**
 * Opens an envelope served on the local network with the key of its link
 * (the key never leaves the browser); throws `WrongCode` or `Malformed`.
 */
export async function openWithKey(envelope: string, keyText: string): Promise<ShareSnapshot> {
  if (!KEY_PATTERN.test(keyText)) throw new Malformed();
  const header = readHeader(envelope);
  if (header.kdf !== 'KEY') throw new Malformed();
  const key = fromBase64Url(keyText);
  if (key.length !== 32) throw new Malformed();
  return decrypt(envelope, key);
}
