<script lang="ts">
  import LazyPopover from '$lib/ui/LazyPopover.svelte';
  import { t } from '$lib/i18n';
  import type { PapiconName } from '$lib/icons/papicons';
  import { icons } from '$lib/icons/registry.svelte';
  import Papicon from '$lib/icons/Papicon.svelte';
  import ColorField from '$lib/ui/ColorField.svelte';
  import { roomBelow, useRoom } from '$lib/widgets/room.svelte';
  import ProjectBadge from './ProjectBadge.svelte';

  /**
   * The project's dot or icon in the title bar. Clicking it opens a menu like Linear's
   * project icon picker: a row of colours, a search field and the icon grid. Picking a
   * colour keeps the menu open; picking an icon closes it.
   */
  let {
    name,
    icon,
    accent,
    opacity,
    palette,
    onchange,
  }: {
    name: string;
    icon: string;
    accent: string;
    /** Background opacity at rest, from 0.02 to 1 (the project only: no slider without). */
    opacity?: number;
    palette: readonly string[];
    onchange: (patch: { icon?: string; accent?: string; opacity?: number }) => void;
  } = $props();

  /** Mirrors MIN_OPACITY (0.02) in `src-tauri/src/config/schema.rs`, in percent. */
  const OPACITY_MIN = 2;
  /** The slider's value while it is dragged (percent): shown live, saved on release. */
  let dragged = $state<number | null>(null);
  const percent = $derived(dragged ?? Math.round((opacity ?? 0) * 100));
  // The saved value has come back: it takes over from the dragged one.
  $effect(() => {
    void opacity;
    dragged = null;
  });

  /** Every icon, once the full set has loaded (asked when the menu opens). */
  const ICONS = $derived((icons.full ? Object.keys(icons.full) : []) as PapiconName[]);

  let open = $state(false);
  /** The free colour picker, unfolded under the palette. */
  let customOpen = $state(false);
  let query = $state('');
  const room = useRoom();
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return q ? ICONS.filter((n) => n.replaceAll('-', ' ').includes(q)) : ICONS;
  });
  /** Palette colours, plus the current one when it was picked by hand. */
  const colours = $derived(
    palette.some((c) => c.toLowerCase() === accent.toLowerCase()) ? palette : [accent, ...palette],
  );

  // Opening loads every icon; closing resets the menu and gives the room back.
  $effect(() => {
    if (open) {
      void icons.load();
    } else {
      query = '';
      customOpen = false;
      room?.release();
    }
  });

  let trigger = $state<HTMLElement | null>(null);

  function pickIcon(next: string) {
    onchange({ icon: next });
    open = false;
  }
</script>

<button
  bind:this={trigger}
  type="button"
  class="project-trigger"
  aria-haspopup="dialog"
  aria-expanded={open}
  data-state={open ? 'open' : 'closed'}
  aria-label={t('Icône et couleur de {name}', { name })}
  title={t('Icône et couleur')}
  onclick={() => (open = !open)}
>
  <ProjectBadge {icon} />
</button>
<LazyPopover
  bind:open
  anchor={trigger}
  contentClass="project-picker"
  sideOffset={6}
  style="--color-accent: {accent}"
>
  <div class="body" use:roomBelow={{ room, trigger: () => trigger }}>
    <div class="colours" role="radiogroup" aria-label={t('Couleur')}>
      {#each colours as colour (colour)}
        <button
          type="button"
          role="radio"
          class="colour"
          style:--swatch={colour}
          aria-checked={colour.toLowerCase() === accent.toLowerCase()}
          aria-label={colour}
          title={colour}
          onclick={() => onchange({ accent: colour })}
        ></button>
      {/each}
      <button
        type="button"
        class="colour custom"
        aria-expanded={customOpen}
        aria-label={t('Autre couleur')}
        title={t('Autre couleur')}
        onclick={() => (customOpen = !customOpen)}
      ></button>
    </div>
    {#if customOpen}
      <ColorField value={accent} oncommit={(color) => onchange({ accent: color })} />
    {/if}

    <input
      class="search"
      type="search"
      placeholder={t('Rechercher une icône')}
      aria-label={t('Rechercher une icône')}
      bind:value={query}
    />

    <div class="icons" role="listbox" aria-label={t('Icône')}>
      {#if !query}
        <button
          type="button"
          role="option"
          class="tile"
          aria-selected={icon === ''}
          title={t('Pastille')}
          aria-label={t('Pastille')}
          onclick={() => pickIcon('')}><span class="dot"></span></button
        >
      {/if}
      {#each shown as candidate (candidate)}
        <button
          type="button"
          role="option"
          class="tile"
          aria-selected={icon === candidate}
          title={candidate}
          aria-label={candidate}
          onclick={() => pickIcon(candidate)}><Papicon name={candidate} /></button
        >
      {:else}
        <p class="none">{t('Aucune icône')}</p>
      {/each}
    </div>

    {#if opacity !== undefined}
      <label class="opacity">
        <span>{t('Opacité au repos')}</span>
        <input
          type="range"
          min={OPACITY_MIN}
          max="100"
          step="1"
          value={percent}
          style:--fill="{((percent - OPACITY_MIN) / (100 - OPACITY_MIN)) * 100}%"
          oninput={(e) => (dragged = Number(e.currentTarget.value))}
          onchange={(e) => onchange({ opacity: Number(e.currentTarget.value) / 100 })}
        />
        <output>{percent} %</output>
      </label>
    {/if}
  </div>
</LazyPopover>

<style>
  :global(.project-trigger) {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: var(--control-compact);
    height: var(--control-compact);
    margin-left: calc(-1 * var(--space-1));
    padding: 0;
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  :global(.project-trigger:hover),
  :global(.project-trigger[data-state='open']) {
    background: var(--color-menu-item-hover);
  }

  :global(.project-picker) {
    z-index: 50;
    width: 15.5rem;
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

  .colours {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .colour {
    width: 1.125rem;
    height: 1.125rem;
    padding: 0;
    background: var(--swatch);
    border: var(--focus-ring-width) solid transparent;
    border-radius: 50%;
    cursor: pointer;
  }

  .colour[aria-checked='true'] {
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-text);
  }

  .custom {
    background: conic-gradient(red, yellow, lime, aqua, blue, magenta, red);
  }

  .custom[aria-expanded='true'] {
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-text);
  }

  .search {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  .icons {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: calc(var(--space-1) / 2);
    max-height: 11rem;
    overflow-y: auto;
  }

  .tile {
    display: flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 1;
    padding: 0;
    color: var(--color-text-muted);
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .tile:hover {
    color: var(--color-text);
    background: var(--color-menu-item-hover);
  }

  .tile[aria-selected='true'] {
    color: var(--color-accent);
    background: color-mix(in srgb, var(--color-accent) 18%, transparent);
  }

  .dot {
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--color-accent);
  }

  .opacity {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2);
    padding-top: var(--space-2);
    font-size: var(--text-sm);
    color: var(--color-text-muted);
    border-top: var(--border-width) solid var(--color-border);
  }

  .opacity input {
    min-width: 0;
  }

  .opacity output {
    min-width: 3ch;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .none {
    grid-column: 1 / -1;
    margin: var(--space-2) 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
    text-align: center;
  }
</style>
