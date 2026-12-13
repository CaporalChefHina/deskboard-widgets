import { describe, expect, it } from 'vitest';
import { renderDescription } from './description';
import { imageMarkdown } from './images';

describe('task descriptions', () => {
  it('renders markdown with links opened outside', () => {
    const html = renderDescription('**Deploy** see https://github.com/x');
    expect(html).toContain('<strong>Deploy</strong>');
    expect(html).toContain('data-external');
  });

  it('serves the images Deskboard saved through its protocol', () => {
    const html = renderDescription(imageMarkdown('0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.png'));
    expect(html).toMatch(/<img[^>]+src="(http:\/\/dbimg\.localhost|dbimg:\/\/localhost)\/0b7e4c1a/);
  });

  it('keeps online images and drops dangerous ones and raw HTML', () => {
    expect(renderDescription('![](https://x.y/a.png)')).toContain('src="https://x.y/a.png"');
    // Refused by markdown-it: left as plain text, never as a src or href.
    expect(renderDescription('![](javascript:alert(1))')).not.toMatch(/(src|href)="javascript/);
    expect(renderDescription('<script>alert(1)</script>')).not.toContain('<script');
  });
});
