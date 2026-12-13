<script lang="ts">
  import type { PapiconName } from './papicons';
  import { icons } from './registry.svelte';

  /**
   * One Papicons icon, filled with the current text colour. Decorative unless `label`.
   * An icon outside the controls' set appears once the full set has loaded.
   */
  let {
    name,
    size = 'var(--icon-size)',
    label,
  }: { name: PapiconName; size?: string; label?: string } = $props();

  const paths = $derived(icons.get(name));
</script>

<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  fill="currentColor"
  role={label ? 'img' : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : 'true'}
>
  {#each paths ?? [] as path, i (i)}
    <path d={path.d} fill-rule={path.evenOdd ? 'evenodd' : undefined} />
  {/each}
</svg>

<style>
  svg {
    flex: none;
  }
</style>
