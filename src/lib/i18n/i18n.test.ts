import { afterEach, describe, expect, it } from 'vitest';
import { detectLanguage, getLanguage, interpolate, setLanguage, t } from './index';

afterEach(() => setLanguage('fr'));

describe('t', () => {
  it('returns the French key itself in French', () => {
    setLanguage('fr');
    expect(t('Texte sans traduction')).toBe('Texte sans traduction');
  });

  it('falls back to the French key when an English entry is missing', () => {
    setLanguage('en');
    expect(t('Texte sans traduction')).toBe('Texte sans traduction');
  });

  it('interpolates variables in either language', () => {
    expect(t('Il reste {count} tâches', { count: 3 })).toBe('Il reste 3 tâches');
  });
});

describe('setLanguage', () => {
  it('updates the active language and the document language', () => {
    setLanguage('en');
    expect(getLanguage()).toBe('en');
    expect(document.documentElement.lang).toBe('en');
  });
});

describe('interpolate', () => {
  it('leaves unknown placeholders untouched', () => {
    expect(interpolate('{a} et {b}', { a: 1 })).toBe('1 et {b}');
  });

  it('does not read inherited properties', () => {
    expect(interpolate('{toString}', {})).toBe('{toString}');
  });
});

describe('detectLanguage', () => {
  it.each([
    ['fr-FR', 'fr'],
    ['fr', 'fr'],
    ['FR-ca', 'fr'],
    ['en-US', 'en'],
    ['de-DE', 'en'],
    ['', 'en'],
    [undefined, 'en'],
  ])('maps %s to %s', (locale, expected) => {
    expect(detectLanguage(locale)).toBe(expected);
  });
});
