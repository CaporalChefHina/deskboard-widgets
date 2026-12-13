/**
 * Inline markdown for one-line texts (widget and module titles): **bold**, *italic*
 * (or _italic_), ~~struck~~ and `code`, with `\*`-style escapes. No links, no blocks, no
 * raw HTML. Written by hand rather than with markdown-it, so that every widget does not
 * load a full markdown parser for its title: the text is escaped first, then only these
 * four marks become tags, so nothing else can reach the page as HTML.
 */

const ENTITIES: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
};

function escape(text: string): string {
  return text.replace(/[&<>"']/g, (c) => ENTITIES[c]!);
}

/** Placeholders for escaped characters and code spans, out of the marks' way. */
const HOLD = '\u0000';

export function renderInline(source: string): string {
  const held: string[] = [];
  const hold = (html: string) => `${HOLD}${held.push(html) - 1}${HOLD}`;
  let text = source
    // `\*` and friends: the character itself, never a mark.
    .replace(/\\([\\`*_~[\]()#+\-.!])/g, (_, c: string) => hold(escape(c)))
    // Code first: its content is not formatted.
    .replace(/`([^`]+)`/g, (_, code: string) => hold(`<code>${escape(code)}</code>`));
  text = escape(text)
    .replace(/\*\*(?=\S)(.+?)(?<=\S)\*\*/g, '<strong>$1</strong>')
    .replace(/__(?=\S)(.+?)(?<=\S)__/g, '<strong>$1</strong>')
    .replace(/~~(?=\S)(.+?)(?<=\S)~~/g, '<s>$1</s>')
    .replace(/(^|[^*\w])\*(?=\S)(.+?)(?<=\S)\*(?![*\w])/g, '$1<em>$2</em>')
    .replace(/(^|[^_\w])_(?=\S)(.+?)(?<=\S)_(?![_\w])/g, '$1<em>$2</em>');
  return text.replace(new RegExp(`${HOLD}(\\d+)${HOLD}`, 'g'), (_, i: string) => held[+i]!);
}

const DECODE: Record<string, string> = {
  '&amp;': '&',
  '&lt;': '<',
  '&gt;': '>',
  '&quot;': '"',
  '&#39;': "'",
};

/** The text a reader sees, without the markdown marks (labels, tooltips, window title). */
export function plainText(source: string): string {
  return renderInline(source)
    .replace(/<[^>]+>/g, '')
    .replace(/&(?:amp|lt|gt|quot|#39);/g, (e) => DECODE[e]!);
}
