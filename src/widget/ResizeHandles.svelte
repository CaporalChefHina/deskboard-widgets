<script lang="ts" module>
  import type { Edges } from '$lib/bindings/Edges';

  type Handle = { name: string; edges: Edges };

  const edges = (left: boolean, right: boolean, top: boolean, bottom: boolean): Edges => ({
    left,
    right,
    top,
    bottom,
  });

  /** Corners last, so they sit above the edges they join. */
  export const HANDLES: readonly Handle[] = [
    { name: 'top', edges: edges(false, false, true, false) },
    { name: 'bottom', edges: edges(false, false, false, true) },
    { name: 'left', edges: edges(true, false, false, false) },
    { name: 'right', edges: edges(false, true, false, false) },
    { name: 'top-left', edges: edges(true, false, true, false) },
    { name: 'top-right', edges: edges(false, true, true, false) },
    { name: 'bottom-left', edges: edges(true, false, false, true) },
    { name: 'bottom-right', edges: edges(false, true, false, true) },
  ];
</script>

<script lang="ts">
  import { t } from '$lib/i18n';
  import { startResize } from '$lib/ipc/editMode';

  /**
   * Edges and corners of an unlocked widget: pressing one starts a resize, which Rust
   * follows until the button is released and then snaps to the icon grid. A grip marks
   * the bottom-right corner.
   */
  let { id }: { id: string } = $props();

  function onPointerDown(event: PointerEvent, handle: Handle) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    void startResize(id, handle.edges).catch(() => undefined);
  }
</script>

<div class="handles" aria-hidden="true">
  {#each HANDLES as handle (handle.name)}
    <div
      class="handle {handle.name}"
      role="presentation"
      data-handle={handle.name}
      title={t('Tirer pour redimensionner')}
      onpointerdown={(e) => onPointerDown(e, handle)}
    ></div>
  {/each}
  <span class="grip"></span>
</div>

<style>
  /* Over the whole window, which is the widget's frame; only the handles take the pointer. */
  .handles {
    --edge: var(--space-1);
    --corner: var(--space-2);
    position: fixed;
    inset: 0;
    z-index: 2;
    pointer-events: none;
  }

  .handle {
    position: absolute;
    pointer-events: auto;
  }

  .top,
  .bottom {
    right: var(--corner);
    left: var(--corner);
    height: var(--edge);
    cursor: ns-resize;
  }

  .left,
  .right {
    top: var(--corner);
    bottom: var(--corner);
    width: var(--edge);
    cursor: ew-resize;
  }

  .top {
    top: 0;
  }

  .bottom {
    bottom: 0;
  }

  .left {
    left: 0;
  }

  .right {
    right: 0;
  }

  .top-left,
  .top-right,
  .bottom-left,
  .bottom-right {
    width: var(--corner);
    height: var(--corner);
  }

  .top-left {
    top: 0;
    left: 0;
    cursor: nwse-resize;
  }

  .top-right {
    top: 0;
    right: 0;
    cursor: nesw-resize;
  }

  .bottom-left {
    bottom: 0;
    left: 0;
    cursor: nesw-resize;
  }

  .bottom-right {
    right: 0;
    bottom: 0;
    cursor: nwse-resize;
  }

  /* An arc along the rounded corner, like the macOS widget resize grip. */
  .grip {
    position: absolute;
    right: calc(var(--space-1) / 2);
    bottom: calc(var(--space-1) / 2);
    width: var(--space-4);
    height: var(--space-4);
    border-right: var(--focus-ring-width) solid var(--color-text-muted);
    border-bottom: var(--focus-ring-width) solid var(--color-text-muted);
    border-bottom-right-radius: var(--widget-radius);
  }
</style>
