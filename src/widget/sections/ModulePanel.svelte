<script lang="ts">
  import type { ComponentProps, Snippet } from 'svelte';
  import CategoryHeading from './CategoryHeading.svelte';
  import Papicon from '$lib/icons/Papicon.svelte';
  import { t } from '$lib/i18n';

  /**
   * One module of the widget body: a glass panel with a small title. In edit mode the
   * title becomes a grip to reorder it, a cross removes it and its bottom-right corner
   * resizes it.
   */
  let {
    moduleId,
    kind,
    title,
    empty = null,
    action = null,
    editing = false,
    dragging = false,
    resizing = false,
    bare = false,
    onGripDown,
    onResizeDown,
    onRemove,
    onSettings,
    onnaturalheight,
    category,
    accent,
    children,
  }: {
    moduleId: string;
    kind: string;
    title: string;
    /** Shown instead of the content when the module has nothing to show. */
    empty?: string | null;
    /** Button offered next to the empty state (e.g. open the right configuration tab). */
    action?: { label: string; run: () => void } | null;
    editing?: boolean;
    /** This module is the one being moved. */
    dragging?: boolean;
    /** This module is the one being resized. */
    resizing?: boolean;
    /** No title row (a strip half a cell high): the title only names it for readers. */
    bare?: boolean;
    onGripDown?: (event: PointerEvent) => void;
    onResizeDown?: (event: PointerEvent) => void;
    onRemove?: () => void;
    /** Opens the module's settings (modules that have some). */
    onSettings?: () => void;
    /** Reports the height (px) the module needs to show all its content, as it changes. */
    onnaturalheight?: (height: number) => void;
    /** Tasks modules: the category, shown with its icon instead of the plain title. */
    category?: ComponentProps<typeof CategoryHeading>;
    /** The module's own colour (a task category's), instead of the widget's. */
    accent?: string;
    children?: Snippet;
  } = $props();

  const id = $props.id();

  /** More content below what the module shows: the bottom fades out. */
  let more = $state(false);

  let section = $state<HTMLElement | null>(null);

  /**
   * The height the module needs: its frame (title, padding) plus its content's own
   * height, whatever height the grid gives it now.
   */
  function watchNatural(content: HTMLElement) {
    const report = () => {
      const inner = content.firstElementChild as HTMLElement | null;
      if (!section || !inner || !onnaturalheight) return;
      onnaturalheight(section.offsetHeight - content.clientHeight + inner.offsetHeight);
    };
    const observer = new ResizeObserver(report);
    observer.observe(content);
    for (const child of content.children) observer.observe(child);
    report();
    return { destroy: () => observer.disconnect() };
  }

  function watchMore(node: HTMLElement) {
    const update = () => {
      more = node.scrollTop + node.clientHeight < node.scrollHeight - 1;
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(node);
    for (const child of node.children) observer.observe(child);
    node.addEventListener('scroll', update, { passive: true });
    return {
      destroy() {
        observer.disconnect();
        node.removeEventListener('scroll', update);
      },
    };
  }
</script>

<section
  bind:this={section}
  class="module"
  class:editing
  class:dragging
  class:resizing
  class:bare
  aria-labelledby={bare ? undefined : id}
  aria-label={bare ? title : undefined}
  data-module={moduleId}
  data-kind={kind}
  style:--color-accent={accent || undefined}
>
  {#if !bare || editing}
    <header class="head">
      {#if editing}
        <button
          type="button"
          class="grip"
          aria-label={t('Déplacer le module {name}', { name: title })}
          title={t('Déplacer le module {name}', { name: title })}
          onpointerdown={onGripDown}
        >
          <Papicon name="dots" size="0.75rem" />
        </button>
      {/if}
      {#if !bare}<h2 {id} title={category?.name ?? title}>
          {#if category}<CategoryHeading {...category} />{:else}{title}{/if}
        </h2>{/if}
      {#if editing}
        {#if onSettings}
          <button
            type="button"
            class="settings"
            aria-label={t('Réglages du module {name}', { name: title })}
            title={t('Réglages du module {name}', { name: title })}
            onclick={onSettings}
          >
            <Papicon name="gears" size="0.75rem" />
          </button>
        {/if}
        <button
          type="button"
          class="remove"
          aria-label={t('Retirer le module {name}', { name: title })}
          title={t('Retirer le module {name}', { name: title })}
          onclick={onRemove}
        >
          <Papicon name="cross" size="0.75rem" />
        </button>
      {/if}
    </header>
  {/if}
  <div class="content" class:more data-scroll use:watchMore use:watchNatural>
    {#if empty}
      <p class="empty">
        <span class="empty-text" title={empty}>{empty}</span>
        {#if action && !editing}
          <button type="button" class="empty-action" onclick={action.run}>{action.label}</button>
        {/if}
      </p>
    {:else}
      {@render children?.()}
    {/if}
  </div>
  {#if editing && onResizeDown}
    <div
      class="resize"
      title={t('Tirer pour redimensionner')}
      aria-hidden="true"
      onpointerdown={onResizeDown}
    ></div>
  {/if}
</section>

<style>
  .module {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    min-height: 0;
    padding: var(--space-2);
    background: var(--glass-panel);
    border: var(--border-width) solid var(--glass-panel-border);
    border-radius: var(--radius-lg);
    box-shadow: inset 0 1px 0 var(--glass-panel-border);
    transition:
      opacity var(--duration-fast) var(--easing-standard),
      transform var(--duration-fast) var(--easing-standard);
  }

  .module {
    position: relative;
  }

  .module.bare {
    justify-content: center;
    padding-block: var(--space-1);
  }

  .bare .head {
    position: absolute;
    top: var(--space-1);
    right: var(--space-1);
    z-index: 1;
  }

  .bare .content {
    flex: none;
    overflow: visible;
  }

  /* Unlocked, the strip's grip, gear and cross sit on its right: keep its text clear. */
  .bare.editing .content {
    padding-right: 4.5rem;
  }

  .module.resizing {
    outline: var(--focus-ring-width) solid var(--color-accent-muted);
  }

  /* Bottom-right corner: an arc along the rounded corner, like the widget's own grip. */
  .resize {
    position: absolute;
    right: 0;
    bottom: 0;
    width: var(--space-4);
    height: var(--space-4);
    cursor: nwse-resize;
    touch-action: none;
  }

  .resize::after {
    content: '';
    position: absolute;
    right: calc(var(--space-1) / 2);
    bottom: calc(var(--space-1) / 2);
    width: var(--space-2);
    height: var(--space-2);
    border-right: var(--focus-ring-width) solid var(--color-text-muted);
    border-bottom: var(--focus-ring-width) solid var(--color-text-muted);
    border-bottom-right-radius: var(--radius-lg);
  }

  .module.dragging {
    opacity: 0.6;
    transform: scale(0.97);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }

  h2 {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-family: var(--font-ui);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--color-text-muted);
  }

  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .content.more {
    mask-image: linear-gradient(to bottom, black calc(100% - var(--space-4)), transparent);
  }

  .grip,
  .settings,
  .remove {
    display: grid;
    place-items: center;
    flex: none;
    width: 1.125rem;
    height: 1.125rem;
    padding: 0;
    color: var(--color-text-muted);
    background: none;
    border: 0;
    border-radius: 50%;
  }

  .grip {
    cursor: grab;
    touch-action: none;
  }

  .settings,
  .remove {
    cursor: pointer;
  }

  .grip:hover,
  .settings:hover,
  .remove:hover {
    color: var(--color-text);
    background: var(--glass-panel);
  }

  .empty {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .empty-text {
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .empty-action {
    flex: none;
    padding: 0;
    font: inherit;
    color: var(--color-accent-strong);
    background: none;
    border: 0;
    cursor: pointer;
  }

  .empty-action:hover {
    text-decoration: underline;
  }
</style>
