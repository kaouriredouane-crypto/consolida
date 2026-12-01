#!/usr/bin/env node
// Renames the single-file build to prototype.html and checks that it is
// self-contained (no external URL, no separate asset).
import { existsSync, readdirSync, readFileSync, renameSync, statSync } from 'node:fs';
import { join } from 'node:path';

const dir = join(process.cwd(), 'dist-prototype');
const files = readdirSync(dir);
if (files.length !== 1 || !existsSync(join(dir, 'index.html'))) {
  console.error(`prototype: expected a single index.html, found: ${files.join(', ')}`);
  process.exit(1);
}
const html = readFileSync(join(dir, 'index.html'), 'utf8');
const external = html.match(/(?:src|href)=["'](?:https?:)?\/\/[^"']+/g);
if (external) {
  console.error(`prototype: external references found: ${external.join(', ')}`);
  process.exit(1);
}
renameSync(join(dir, 'index.html'), join(dir, 'prototype.html'));
const size = statSync(join(dir, 'prototype.html')).size;
console.log(`prototype.html ready (${(size / 1024 / 1024).toFixed(2)} MB, self-contained)`);
