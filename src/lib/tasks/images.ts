/** How a description refers to an image Deskboard saved (`deskboard-image:<name>`). */
export const IMAGE_PREFIX = 'deskboard-image:';

/** URL of an image saved by Deskboard (`http://dbimg.localhost/…` on Windows). */
export function imageUrl(name: string): string {
  const windows = typeof navigator !== 'undefined' && /windows/i.test(navigator.userAgent);
  return `${windows ? 'http://dbimg.localhost/' : 'dbimg://localhost/'}${encodeURIComponent(name)}`;
}

/** Markdown for an image saved by Deskboard. */
export function imageMarkdown(name: string): string {
  return `![](${IMAGE_PREFIX}${name})`;
}
