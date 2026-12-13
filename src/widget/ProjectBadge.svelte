<script lang="ts">
  import type { PapiconName } from '$lib/icons/papicons';
  import Papicon from '$lib/icons/Papicon.svelte';
  import { icons } from '$lib/icons/registry.svelte';

  /** The project's mark in the title bar: its icon in the accent colour, or a dot. */
  let { icon }: { icon: string } = $props();
  // Until the full set is loaded, an icon is assumed to exist; an unknown one turns back
  // into the dot afterwards.
  const known = $derived(
    icon && (icons.full === null || Object.hasOwn(icons.full, icon)) ? (icon as PapiconName) : null,
  );
</script>

{#if known}
  <span class="badge icon"><Papicon name={known} size="var(--icon-size)" /></span>
{:else}
  <span class="badge dot" aria-hidden="true"></span>
{/if}

<style>
  .badge {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    color: var(--color-accent);
  }

  .dot {
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--color-accent);
  }
</style>
