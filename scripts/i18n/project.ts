import { readdirSync, readFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { checkTranslations, extractRustKeys, extractTsKeys, type I18nReport } from './extract.ts';

const ROOT = resolve(import.meta.dirname, '..', '..');
const FRONT_DIR = join(ROOT, 'src');
const RUST_DIR = join(ROOT, 'src-tauri', 'src');
export const LOCALE_FILE = join(ROOT, 'locales', 'en.json');

function walk(dir: string, extensions: string[]): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === 'bindings' ? [] : walk(path, extensions);
    return extensions.includes(extname(entry.name)) ? [path] : [];
  });
}

const isTest = (path: string) => /\.test\.ts$/.test(path);

/** Every `t()` key used by the app (front and Rust), test files excluded. */
export function collectProjectKeys(): Set<string> {
  const keys = new Set<string>();
  for (const file of walk(FRONT_DIR, ['.ts', '.svelte'])) {
    if (isTest(file)) continue;
    for (const key of extractTsKeys(readFileSync(file, 'utf8'))) keys.add(key);
  }
  for (const file of walk(RUST_DIR, ['.rs'])) {
    // Unit tests sit in a trailing `#[cfg(test)]` module and use throwaway keys.
    const [code = ''] = readFileSync(file, 'utf8').split('#[cfg(test)]');
    for (const key of extractRustKeys(code)) keys.add(key);
  }
  return keys;
}

export function checkProject(): I18nReport {
  const translations = JSON.parse(readFileSync(LOCALE_FILE, 'utf8')) as Record<string, string>;
  return checkTranslations(collectProjectKeys(), translations);
}
