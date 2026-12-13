<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Cell } from '$lib/bindings/Cell';
  import type { Link } from '$lib/bindings/Link';
  import type { Widget } from '$lib/bindings/Widget';
  import type { SettingsKind } from './editor/tabs';
  import type { LinearSnapshot } from '$lib/bindings/LinearSnapshot';
  import LinksRow from './sections/LinksRow.svelte';
  import WidgetBody from './WidgetBody.svelte';
  import ProjectBadge from './ProjectBadge.svelte';
  import EditableTitle from './EditableTitle.svelte';
  import { isNarrow } from '$lib/widgets/sizes';

  /**
   * The project widget as drawn on the desktop: also used for previews,
   * so a preview is exactly what the user will get.
   */
  let {
    widget,
    linkRules = [],
    linear = null,
    palette = [],
    editing = false,
    unfolded = false,
    active = false,
    headingLevel = 1,
    headerStart,
    onrename,
    onlinks,
    onsettings,
    cell,
    headerEnd,
    onHeaderPointerDown,
    body,
    children,
  }: {
    widget: Widget;
    linkRules?: { domain: string; icon: string }[];
    linear?: LinearSnapshot | null;
    palette?: string[];
    editing?: boolean;
    /** Expanded on hover: as tall as its content, the window follows. */
    unfolded?: boolean;
    /** Under the pointer, unlocked or editing: the background darkens. */
    active?: boolean;
    /** 1 in a widget window; lower in pages that show several widgets. */
    headingLevel?: 1 | 2 | 3;
    /** Controls at the right end of the title bar (padlock and pen). */
    /** Replaces the project dot (the widget window makes it a menu button). */
    headerStart?: Snippet;
    /** Makes the title editable in place (widget window only). */
    onrename?: (name: string) => void;
    /** Saves the links added or removed in edit mode (widget window only). */
    onlinks?: (links: Link[]) => void;
    /** Opens a module's settings (widget window only). */
    onsettings?: (kind: SettingsKind, moduleId?: string) => void;
    /** Desktop icon cell, for the module grid (Rust's when known). */
    cell?: Cell;
    headerEnd?: Snippet;
    /** Pressing the title bar: starts a drag in edit mode. */
    onHeaderPointerDown?: (event: PointerEvent) => void;
    /** Replaces the modules under the title bar (the editor, while it is open). */
    body?: Snippet;
    /** Overlay drawn above the content (edit mode controls). */
    children?: Snippet;
  } = $props();
</script>

<article
  class="widget"
  class:editing
  class:unfolded
  class:active
  style:--color-accent={widget.accent}
  style:--widget-opacity={widget.window.opacity}
>
  <!-- In edit mode, pressing the title bar starts a drag; the padlock is the keyboard path. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header class="header" onpointerdown={onHeaderPointerDown}>
    {#if headerStart}
      {@render headerStart()}
    {:else}
      <ProjectBadge icon={widget.icon} />
    {/if}
    <EditableTitle value={widget.name} level={headingLevel} {onrename} />
    {#if editing && onlinks}
      <LinksRow links={widget.links} rules={linkRules} editing onchange={onlinks} />
    {:else if widget.links.length > 0 && !isNarrow(widget.size)}
      <LinksRow links={widget.links} rules={linkRules} />
    {/if}
    {@render headerEnd?.()}
  </header>

  {#if body}
    {@render body()}
  {:else}
    <WidgetBody {widget} {linear} {palette} {editing} {unfolded} {cell} {onsettings} />
  {/if}

  {@render children?.()}
</article>

<style>
  .widget {
    position: relative;
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
    border-radius: var(--widget-radius);
    background:
      var(--glass-sheen),
      color-mix(in srgb, var(--color-surface-solid) calc(var(--widget-fill) * 100%), transparent);
    box-shadow: var(--glass-inner);
    --widget-fill: var(--widget-opacity);
    transition: --widget-fill var(--duration-normal) ease-out;
  }

  /* Light at rest, the desktop showing through; dark and readable under the pointer. */
  .widget:not(.active) {
    text-shadow: var(--widget-rest-text-shadow);
  }

  .widget.active {
    --widget-fill: max(var(--widget-opacity), var(--widget-active-opacity));
  }

  /* Over acrylic too: the whole tint, not the share kept at rest. */
  :global(.glass) .widget.active {
    --glass-tint: 100%;
  }

  /* Liquid glass rim: a 1 px gradient border, brighter where the light hits. */
  .widget::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 2;
    padding: var(--border-width);
    border-radius: inherit;
    background: var(--glass-rim);
    mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    mask-composite: exclude;
    pointer-events: none;
  }

  /* Native acrylic is behind the window: let it show through, keep the text readable. */
  :global(.glass) .widget {
    background:
      var(--glass-sheen),
      color-mix(
        in srgb,
        var(--color-surface-solid) calc(var(--widget-fill) * var(--glass-tint)),
        transparent
      );
  }

  /* Measured as the unfolded height: the padding leaves room under the last module. */
  .widget.unfolded {
    height: auto;
    min-height: 100%;
    padding-bottom: var(--space-4);
  }

  .widget.editing {
    box-shadow:
      var(--glass-inner),
      inset 0 0 0 var(--focus-ring-width) var(--color-accent-muted);
  }

  /* Unlocked: the title bar is the handle. */
  .widget.editing .header {
    cursor: grab;
  }

  /* A narrow widget being edited: its links (and their +) get a line of their own
     under the title, rather than squeezing it. */
  @container (max-width: 15rem) {
    .widget.editing .header {
      flex-wrap: wrap;
    }

    /* The title shares the first line with the dot and the padlock. */
    .widget.editing .header :global(.name) {
      flex: 1 1 0;
    }

    .widget.editing .header :global(.links) {
      order: 1;
      flex-basis: 100%;
      padding-bottom: var(--space-1);
    }
  }

  .header {
    display: flex;
    align-items: center;
    gap: 0 var(--space-2);
    min-height: var(--widget-header-height);
    padding: 0 var(--space-2) 0 var(--space-3);
    user-select: none;
  }
</style>
