<script lang="ts">
  import LazyPopover from './LazyPopover.svelte';
  import { t } from '$lib/i18n';
  import { roomBelow, useRoom } from '$lib/widgets/room.svelte';
  import ColorField from './ColorField.svelte';

  /**
   * A colour swatch that opens a menu to pick any colour: the palette first, then the
   * free picker. Styled like the other menus; replaces `<input type="color">`.
   */
  let {
    value,
    palette = [],
    label,
    onchange,
  }: {
    value: string;
    palette?: readonly string[];
    label: string;
    onchange: (hex: string) => void;
  } = $props();

  let open = $state(false);
  let trigger = $state<HTMLElement | null>(null);
  const room = useRoom();
  $effect(() => {
    if (!open) room?.release();
  });
</script>

<button
  bind:this={trigger}
  type="button"
  class="color-swatch"
  aria-haspopup="dialog"
  aria-expanded={open}
  data-state={open ? 'open' : 'closed'}
  aria-label={label}
  title={label}
  style:--swatch={value}
  onclick={() => (open = !open)}
></button>
<LazyPopover bind:open anchor={trigger} contentClass="color-menu">
  <div class="body" use:roomBelow={{ room, trigger: () => trigger }}>
    {#if palette.length > 0}
      <div class="palette" role="radiogroup" aria-label={t('Couleur')}>
        {#each palette as colour (colour)}
          <button
            type="button"
            role="radio"
            class="dot"
            style:--swatch={colour}
            aria-checked={colour.toLowerCase() === value.toLowerCase()}
            aria-label={colour}
            title={colour}
            onclick={() => onchange(colour)}
          ></button>
        {/each}
      </div>
    {/if}
    <ColorField {value} oncommit={onchange} />
  </div>
</LazyPopover>

<style>
  .color-swatch {
    flex: none;
    width: var(--control-compact);
    height: var(--control-compact);
    padding: 0;
    background: var(--swatch);
    border: var(--border-width) solid var(--color-border);
    border-radius: 50%;
    cursor: pointer;
  }

  .color-swatch[data-state='open'] {
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-accent);
  }

  :global(.color-menu) {
    z-index: 60;
    width: 13rem;
    padding: var(--space-2);
    color: var(--color-text);
    background: var(--color-menu);
    border-radius: var(--radius-md);
    box-shadow: var(--menu-shadow);
    animation: menu-in var(--duration-fast) ease-out;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .palette {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .dot {
    width: 1.125rem;
    height: 1.125rem;
    padding: 0;
    background: var(--swatch);
    border: 0;
    border-radius: 50%;
    cursor: pointer;
  }

  .dot[aria-checked='true'] {
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-text);
  }
</style>
