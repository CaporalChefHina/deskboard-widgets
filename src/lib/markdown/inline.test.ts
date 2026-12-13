import { describe, expect, it } from 'vitest';
import { plainText, renderInline } from './inline';

describe('inline markdown', () => {
  it('renders bold, italic, struck and code', () => {
    expect(renderInline('**Deck** *v2* ~~old~~ `x`')).toBe(
      '<strong>Deck</strong> <em>v2</em> <s>old</s> <code>x</code>',
    );
  });

  it('renders no links, blocks or raw HTML', () => {
    expect(renderInline('[a](https://x.y) # t <b>b</b>')).toBe(
      '[a](https://x.y) # t &lt;b&gt;b&lt;/b&gt;',
    );
    expect(renderInline('<img src=x onerror=alert(1)>')).not.toContain('<img');
  });

  it('gives the plain text for labels', () => {
    expect(plainText('**Deck** *v2*')).toBe('Deck v2');
    expect(plainText('a < b')).toBe('a < b');
  });
});

describe('inline markdown, edge cases', () => {
  it('keeps escaped marks and code content as written', () => {
    expect(renderInline('\\*not italic\\*')).toBe('*not italic*');
    expect(renderInline('`**x**`')).toBe('<code>**x**</code>');
  });

  it('does not format words joined by underscores or lone stars', () => {
    expect(renderInline('snake_case_name')).toBe('snake_case_name');
    expect(renderInline('2 * 3 * 4')).toBe('2 * 3 * 4');
    expect(renderInline('_italic_ and __bold__')).toBe('<em>italic</em> and <strong>bold</strong>');
  });

  it('escapes HTML inside marks too', () => {
    expect(renderInline('**<img src=x onerror=alert(1)>**')).toBe(
      '<strong>&lt;img src=x onerror=alert(1)&gt;</strong>',
    );
    expect(plainText('**a & b**')).toBe('a & b');
  });
});
