/**
 * Translation key extraction and checks, shared by `npm run i18n:check` and the vitest suite.
 *
 * Keys are the French source strings passed literally to `t(...)`:
 * - TypeScript / Svelte: `t('Texte {var}', { var })` (single or double quotes)
 * - Rust: `t("Texte", lang)` or `t_with("Texte {var}", lang, &[("var", value)])`
 */

const TS_CALL = /(?<![\w$.])t\(\s*(['"])((?:\\.|(?!\1)[^\\\n])*)\1/g;
const RS_CALL = /(?<![\w.])t(?:_with)?\(\s*"((?:\\.|[^"\\])*)"/g;
const PLACEHOLDER = /\{(\w+)\}/g;

function unescape(raw: string): string {
  return raw.replace(/\\(.)/g, (_, c: string) => (c === 'n' ? '\n' : c === 't' ? '\t' : c));
}

export function extractTsKeys(source: string): string[] {
  return [...source.matchAll(TS_CALL)].map((m) => unescape(m[2] ?? ''));
}

export function extractRustKeys(source: string): string[] {
  return [...source.matchAll(RS_CALL)].map((m) => unescape(m[1] ?? ''));
}

export function placeholders(text: string): string[] {
  return [...new Set([...text.matchAll(PLACEHOLDER)].map((m) => m[1] ?? ''))].sort();
}

export interface I18nReport {
  missing: string[];
  orphans: string[];
  placeholderMismatches: { key: string; expected: string[]; actual: string[] }[];
  empty: string[];
}

export function checkTranslations(
  usedKeys: Iterable<string>,
  translations: Record<string, string>,
): I18nReport {
  const used = new Set(usedKeys);
  const known = new Set(Object.keys(translations));
  const report: I18nReport = { missing: [], orphans: [], placeholderMismatches: [], empty: [] };

  for (const key of [...used].sort()) {
    if (!known.has(key)) report.missing.push(key);
  }
  for (const key of [...known].sort()) {
    if (!used.has(key)) report.orphans.push(key);
    const value = translations[key] ?? '';
    if (value.trim() === '') {
      report.empty.push(key);
      continue;
    }
    const expected = placeholders(key);
    const actual = placeholders(value);
    if (expected.join() !== actual.join()) {
      report.placeholderMismatches.push({ key, expected, actual });
    }
  }
  return report;
}

export function isClean(report: I18nReport): boolean {
  return (
    report.missing.length === 0 &&
    report.orphans.length === 0 &&
    report.placeholderMismatches.length === 0 &&
    report.empty.length === 0
  );
}

export function formatReport(report: I18nReport): string {
  const lines: string[] = [];
  const section = (title: string, items: string[]) => {
    if (items.length === 0) return;
    lines.push(`${title} (${items.length}):`, ...items.map((k) => `  - ${JSON.stringify(k)}`));
  };
  section('Missing English translation', report.missing);
  section('Orphan translation (key no longer used)', report.orphans);
  section('Empty translation', report.empty);
  if (report.placeholderMismatches.length > 0) {
    lines.push(`Placeholder mismatch (${report.placeholderMismatches.length}):`);
    for (const m of report.placeholderMismatches) {
      lines.push(
        `  - ${JSON.stringify(m.key)}: expected {${m.expected.join('}, {')}} got {${m.actual.join('}, {')}}`,
      );
    }
  }
  return lines.join('\n');
}
