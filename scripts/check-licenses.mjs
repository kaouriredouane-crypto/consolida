#!/usr/bin/env node
// Checks the licences of every JavaScript dependency shipped in the
// application (production dependencies of the pnpm workspace) — CLAUDE.md C1.
// Rust crates are checked by `cargo deny` (deny.toml).
import { execFileSync } from 'node:child_process';

const ALLOWED = new Set([
  'MIT',
  'Apache-2.0',
  'BSD-2-Clause',
  'BSD-3-Clause',
  'ISC',
  'MPL-2.0',
  '0BSD',
  'Zlib',
  'Unicode-DFS-2016',
  'Unicode-3.0',
  'CC0-1.0',
  'Unlicense',
]);

// SIL Open Font License: allowed for embedded fonts only (owner decision of
// 28/11/2026, phase 0).
const FONT_ONLY = { licence: 'OFL-1.1', packages: /^@fontsource(-variable)?\// };

/** Evaluates a simple SPDX expression (OR / AND, optional parentheses). */
function isAllowed(expression, name) {
  const clean = expression.replace(/[()]/g, '').trim();
  if (clean.includes(' OR ')) return clean.split(' OR ').some((part) => isAllowed(part, name));
  if (clean.includes(' AND ')) return clean.split(' AND ').every((part) => isAllowed(part, name));
  if (clean === FONT_ONLY.licence) return FONT_ONLY.packages.test(name);
  return ALLOWED.has(clean);
}

const output = execFileSync('pnpm', ['licenses', 'list', '--prod', '--json'], { encoding: 'utf8' });
const byLicence = JSON.parse(output);

const violations = [];
let count = 0;
for (const [licence, packages] of Object.entries(byLicence)) {
  for (const pkg of packages) {
    count += 1;
    if (!isAllowed(licence, pkg.name)) violations.push(`${pkg.name}@${pkg.versions.join(',')} → ${licence}`);
  }
}

if (violations.length > 0) {
  console.error(`Licences non autorisées (${violations.length}) :\n  ${violations.join('\n  ')}`);
  process.exit(1);
}
console.log(`Licences OK : ${count} paquets JavaScript livrés, tous sous licence autorisée.`);
