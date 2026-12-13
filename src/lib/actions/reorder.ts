/** Copy of `items` with the element at `from` moved to `to` (indexes clamped). */
export function reorder<T>(items: readonly T[], from: number, to: number): T[] {
  const next = [...items];
  if (from < 0 || from >= next.length) return next;
  const [item] = next.splice(from, 1);
  const target = Math.min(Math.max(to, 0), next.length);
  next.splice(target, 0, item as T);
  return next;
}
