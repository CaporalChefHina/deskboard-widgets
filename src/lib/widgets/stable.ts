/**
 * Keeps the previous value while a new one has the same content. Every
 * `config-changed` event carries a fresh copy of the whole config, so without this a
 * widget would re-render (and re-parse its todos) whenever any other widget is saved.
 */
export function stableValue<T>(): (next: T) => T {
  let last: T;
  let key: string | undefined;
  return (next) => {
    const nextKey = JSON.stringify(next);
    if (nextKey !== key) {
      key = nextKey;
      last = next;
    }
    return last;
  };
}
