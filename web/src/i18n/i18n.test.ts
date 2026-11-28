import { describe, expect, it } from 'vitest';
import en from './en.json';
import fr from './fr.json';

type Tree = { [key: string]: string | Tree };

function keys(tree: Tree, prefix = ''): string[] {
  return Object.entries(tree).flatMap(([k, v]) =>
    typeof v === 'string' ? [`${prefix}${k}`] : keys(v, `${prefix}${k}.`),
  );
}

function placeholders(text: string): string[] {
  return [...text.matchAll(/{{(\w+)}}/g)].map((m) => m[1] ?? '').sort();
}

describe('i18n', () => {
  it('has exactly the same keys in fr and en', () => {
    expect(keys(en as Tree).sort()).toEqual(keys(fr as Tree).sort());
  });

  it('keeps the same interpolation placeholders in both languages', () => {
    const flat = (tree: Tree) =>
      Object.fromEntries(
        keys(tree).map((k) => [k, k.split('.').reduce<Tree | string>((n, p) => (n as Tree)[p] ?? '', tree)]),
      );
    const f = flat(fr as Tree);
    const e = flat(en as Tree);
    for (const key of Object.keys(f)) {
      expect(placeholders(String(e[key])), key).toEqual(placeholders(String(f[key])));
    }
  });

  it('has no empty translation', () => {
    for (const tree of [fr, en] as Tree[]) {
      for (const key of keys(tree)) {
        const value = key.split('.').reduce<Tree | string>((n, p) => (n as Tree)[p] ?? '', tree);
        expect(String(value).trim(), key).not.toBe('');
      }
    }
  });
});
