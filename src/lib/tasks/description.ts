import DOMPurify from 'dompurify';
import MarkdownIt from 'markdown-it';
import { IMAGE_PREFIX, imageUrl } from './images';

/**
 * Renders a task description: markdown with links and images, no raw HTML. Loaded only
 * when a task card opens (`TaskList`), so widgets do not carry markdown-it otherwise. Images saved
 * by Deskboard are written `deskboard-image:<name>` and served by the `dbimg` protocol.
 */
const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

md.renderer.rules.image = (tokens, idx, options, _env, self) => {
  const token = tokens[idx]!;
  const src = String(token.attrGet('src') ?? '');
  if (src.startsWith(IMAGE_PREFIX)) token.attrSet('src', imageUrl(src.slice(IMAGE_PREFIX.length)));
  token.attrSet('loading', 'lazy');
  return self.renderToken(tokens, idx, options);
};

// Links open through Rust (scheme checked there), never inside the widget.
md.renderer.rules.link_open = (tokens, idx, options, _env, self) => {
  tokens[idx]!.attrSet('data-external', '');
  return self.renderToken(tokens, idx, options);
};

export function renderDescription(source: string): string {
  return DOMPurify.sanitize(md.render(source), {
    ADD_ATTR: ['data-external', 'loading'],
    // Same shape as DOMPurify's default, with only our schemes (dbimg for saved images).
    ALLOWED_URI_REGEXP:
      /^(?:(?:https?|notion|discord|steam|linear|dbimg):|[^a-z]|[a-z+.-]+(?:[^a-z+.\-:]|$))/i,
  });
}
