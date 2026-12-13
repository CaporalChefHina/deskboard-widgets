<script lang="ts">
  import Link from '@lucide/svelte/icons/link';
  import { BRAND_ICONS, isBrandIcon } from './icons';

  /** A brand icon from simple-icons, or lucide's generic link icon. Monochrome, like iOS. */
  let { icon, size = 'var(--icon-size)' }: { icon: string; size?: string } = $props();

  const brand = $derived(isBrandIcon(icon) ? BRAND_ICONS[icon] : null);
</script>

{#if brand}
  <svg
    viewBox="0 0 24 24"
    width={size}
    height={size}
    fill="currentColor"
    aria-hidden="true"
    focusable="false"><path d={brand.path} /></svg
  >
{:else}
  <Link style="width: {size}; height: {size}" aria-hidden="true" />
{/if}
