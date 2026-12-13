import { describe, expect, it } from 'vitest';
import {
  checkTranslations,
  extractRustKeys,
  extractTsKeys,
  isClean,
  placeholders,
} from './extract.ts';
import { checkProject } from './project.ts';

describe('extractTsKeys', () => {
  it('finds single- and double-quoted keys, with or without variables', () => {
    const source = `
      const a = t('Nouveau widget');
      const b = t("Mis à jour il y a {minutes} min", { minutes });
      <button aria-label={t('Fermer')}>{t('L\\'onglet')}</button>
    `;
    expect(extractTsKeys(source)).toEqual([
      'Nouveau widget',
      'Mis à jour il y a {minutes} min',
      'Fermer',
      "L'onglet",
    ]);
  });

  it('ignores other functions whose name ends with t', () => {
    expect(extractTsKeys(`split('a'); obj.t('x'); format('y'); $t('z')`)).toEqual([]);
  });
});

describe('extractRustKeys', () => {
  it('finds t and t_with calls, qualified or not', () => {
    const source = `
      let a = t("Quitter", lang);
      let b = i18n::t_with("{count} widgets", lang, &[("count", "3")]);
      let c = crate::i18n::t("Paramètres", lang);
      let d = format!("x"); let e = it("y"); let f = self.t("z");
    `;
    expect(extractRustKeys(source)).toEqual(['Quitter', '{count} widgets', 'Paramètres']);
  });
});

describe('placeholders', () => {
  it('returns the sorted unique placeholder names', () => {
    expect(placeholders('{b} et {a} puis {b}')).toEqual(['a', 'b']);
  });
});

describe('checkTranslations', () => {
  it('reports missing, orphan, empty and mismatched entries', () => {
    const report = checkTranslations(['Quitter', 'Il y a {n} min', 'Absent'], {
      Quitter: 'Quit',
      'Il y a {n} min': '{minutes} min ago',
      'Plus utilisé': 'No longer used',
      Vide: '',
    });
    expect(report.missing).toEqual(['Absent']);
    expect(report.orphans).toEqual(['Plus utilisé', 'Vide']);
    expect(report.empty).toEqual(['Vide']);
    expect(report.placeholderMismatches).toEqual([
      { key: 'Il y a {n} min', expected: ['n'], actual: ['minutes'] },
    ]);
  });

  it('is clean when every used key is translated with the same placeholders', () => {
    const report = checkTranslations(['Il y a {n} min'], { 'Il y a {n} min': '{n} min ago' });
    expect(isClean(report)).toBe(true);
  });
});

describe('the project', () => {
  it('has an English translation for every key it uses, and no orphans', () => {
    const report = checkProject();
    expect(report).toEqual({ missing: [], orphans: [], placeholderMismatches: [], empty: [] });
  });
});
