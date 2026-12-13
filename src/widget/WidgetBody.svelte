<script lang="ts">
  import { untrack } from 'svelte';
  import { flip } from 'svelte/animate';
  import type { Cell } from '$lib/bindings/Cell';
  import type { Module } from '$lib/bindings/Module';
  import type { ModuleKind } from '$lib/bindings/ModuleKind';
  import type { Widget } from '$lib/bindings/Widget';
  import type { LinearSnapshot } from '$lib/bindings/LinearSnapshot';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { updateWidget } from '$lib/ipc/config';
  import { createTaskTicket } from '$lib/ipc/tickets';
  import type { SettingsKind } from './editor/tabs';
  import { widgetSegments } from '$lib/progress/segments';
  import { moveModule, pack, removeModule, resizeModule } from '$lib/widgets/modules';
  import ActionsGrid from './sections/ActionsGrid.svelte';
  import MilestoneList from './sections/MilestoneList.svelte';
  import ModulePanel from './sections/ModulePanel.svelte';
  import ProgressBar from './sections/ProgressBar.svelte';
  import TaskList from './sections/TaskList.svelte';

  /** Used until Rust gives the real desktop cell (small icons at 100 %). */
  const FALLBACK_CELL: Cell = { width: 96, height: 84 };

  let {
    widget,
    linear = null,
    palette = [],
    editing = false,
    unfolded = false,
    cell = FALLBACK_CELL,
    onsettings,
  }: {
    widget: Widget;
    linear?: LinearSnapshot | null;
    palette?: string[];
    editing?: boolean;
    /** Expanded: every module is laid out, the window grows to show them. */
    unfolded?: boolean;
    /** Desktop icon cell: modules are sized in cells wide and half cells high. */
    cell?: Cell;
    /** Opens a module's settings (widget window only; enters edit mode if needed). */
    onsettings?: (kind: SettingsKind, moduleId?: string) => void;
  } = $props();

  const cols = $derived(widget.size.cols);
  const projectId = $derived(widget.progress.linearProjectId);
  const entry = $derived(projectId ? (linear?.entries[projectId] ?? null) : null);
  const linearError = $derived(projectId ? (linear?.errors[projectId] ?? null) : null);
  const segments = $derived(widgetSegments(widget.progress, entry, palette, t('Sans palier')));
  const tracked = $derived(
    widget.progress.source === 'manual' ||
      (widget.progress.source === 'linear' && projectId !== null),
  );

  /** Modules as shown while one is moved or resized; saved when the pointer is released. */
  let draft = $state<Module[] | null>(null);
  let moving = $state<string | null>(null);
  let resizing = $state<{ id: string; x: number; y: number; w: number; h: number } | null>(null);
  /** Module under the pointer during the last move. */
  let hovered: string | null = null;
  let error = $state<string | null>(null);
  const modules = $derived(draft ?? widget.modules);
  /**
   * Half-cell rows a milestones module needs for all its bars (measured): it takes that
   * height whatever its saved one, and is only resized in width.
   */
  let autoRows = $state<Record<string, number>>({});
  const sized = $derived(
    modules.map((m) =>
      m.kind === 'milestones' && autoRows[m.id] ? { ...m, h: autoRows[m.id]! } : m,
    ),
  );
  const placements = $derived(pack(sized, cols));

  function onNaturalHeight(id: string, height: number) {
    if (!grid) return;
    const style = getComputedStyle(grid);
    const gap = parseFloat(style.rowGap) || 0;
    const row = parseFloat(style.gridAutoRows) || cell.height / 2;
    const rows = Math.max(2, Math.ceil((height + gap - 1) / (row + gap)));
    if (autoRows[id] !== rows) autoRows = { ...autoRows, [id]: rows };
  }
  const placementOf = $derived(new Map(placements.map((p) => [p.id, p])));

  /**
   * Half-cell rows the folded widget has room for (a fraction: the last one may be cut),
   * measured while folded. Rows keep their natural height, half an icon cell; modules
   * below the fold stay drawn and fade out (`fading`), those entirely out of sight are
   * inert.
   */
  let grid = $state<HTMLElement | null>(null);
  let foldedRows = $state(Infinity);
  const fading = $derived(!unfolded && placements.some((p) => p.y + p.h > foldedRows + 0.05));
  $effect(() => {
    if (!grid || unfolded) return;
    const element = grid;
    const measure = () => {
      const style = getComputedStyle(element);
      const gap = parseFloat(style.rowGap) || 0;
      const row = parseFloat(style.gridAutoRows) || cell.height / 2;
      foldedRows = (element.clientHeight + gap) / (row + gap);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  });

  function title(kind: ModuleKind): string {
    switch (kind) {
      case 'overall':
        return t('Progression générale');
      case 'actions':
        return t('Actions');
      case 'todos':
        return t('Tâches');
      case 'milestones':
        return t('Progressions');
    }
  }

  function empty(module: Module): string | null {
    switch (module.kind) {
      case 'overall':
        return tracked ? null : t('Aucun suivi de progression.');
      case 'actions':
        return widget.actions.length > 0 ? null : t('Aucune action.');
      case 'todos':
        return null; // an empty category still offers « Ajouter une tâche »
      case 'milestones':
        if (widget.progress.source === 'none') return t('Aucun suivi de progression.');
        if (widget.progress.source === 'linear' && !projectId) {
          return t('Aucun projet Linear choisi.');
        }
        return segments.length > 0 ? null : t('Aucun palier saisi.');
    }
  }

  /** The settings that fill a module of `kind` (tasks are edited on the module). */
  function settingsOf(kind: ModuleKind): SettingsKind {
    if (kind === 'todos') return 'tasks';
    return kind === 'milestones' || kind === 'overall' ? 'progress' : kind;
  }

  /** Where to fix an empty module: its settings (a task category is never empty). */
  function action(kind: ModuleKind): { label: string; run: () => void } | null {
    const settings = kind === 'todos' ? null : settingsOf(kind);
    if (!onsettings || !settings) return null;
    return { label: t('Configurer'), run: () => onsettings(settings) };
  }

  /** Saves one module's own content (a category's name, icon, colour or tasks). */
  function saveModule(id: string, patch: Partial<Module>): Promise<void> {
    return save(widget.modules.map((m) => (m.id === id ? { ...m, ...patch } : m)));
  }

  async function save(next: Module[]) {
    error = null;
    try {
      await updateWidget({ ...widget, modules: next });
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    }
  }

  function onGripDown(id: string, event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    draft = [...widget.modules];
    moving = id;
    hovered = id;
  }

  function onResizeDown(module: Module, event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    draft = [...widget.modules];
    resizing = { id: module.id, x: event.clientX, y: event.clientY, w: module.w, h: module.h };
  }

  /** One step of the module grid, in pixels: a column, and a half-cell row. */
  function steps(): { col: number; row: number } {
    if (!grid) return { col: cell.width, row: cell.height / 2 };
    const style = getComputedStyle(grid);
    const gap = parseFloat(style.columnGap) || 0;
    const col = (grid.clientWidth - gap * (cols - 1)) / cols;
    const row = parseFloat(style.gridAutoRows) || cell.height / 2;
    return { col: col + gap, row: row + gap };
  }

  function onPointerMove(event: PointerEvent) {
    if (resizing && draft) {
      const step = steps();
      const w = resizing.w + (event.clientX - resizing.x) / step.col;
      const auto = draft.find((m) => m.id === resizing!.id)?.kind === 'milestones';
      const h = auto ? resizing.h : resizing.h + (event.clientY - resizing.y) / step.row;
      draft = resizeModule(draft, resizing.id, w, h, cols);
      return;
    }
    if (!moving || !draft) return;
    const over =
      document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('[data-module]')
        ?.dataset.module ?? null;
    // Swap once per module entered: while the swap animates, the old module is still
    // under the pointer and would swap straight back.
    if (over === hovered) return;
    hovered = over;
    if (!over || over === moving) return;
    const ids = draft.map((m) => m.id);
    draft = moveModule(draft, ids.indexOf(moving), ids.indexOf(over));
  }

  async function onPointerUp() {
    if (!draft || (!moving && !resizing)) return;
    const next = draft;
    moving = null;
    resizing = null;
    if (JSON.stringify(next) === JSON.stringify(widget.modules)) draft = null;
    else await save(next);
  }

  // The saved modules come back with the config: until then the draft stays on screen,
  // so a resized or moved module does not jump back for a moment.
  $effect(() => {
    void widget.modules;
    untrack(() => {
      if (!moving && !resizing) draft = null;
    });
  });
</script>

<svelte:window onpointermove={onPointerMove} onpointerup={onPointerUp} />

<div class="body">
  {#if modules.length === 0}
    <p class="no-modules">{t('Aucun module : déverrouille le widget pour en ajouter.')}</p>
  {:else}
    <div
      class="modules"
      class:unfolded
      class:fading
      bind:this={grid}
      style:--cols={cols}
      style:--cell-height="{cell.height}px"
    >
      {#each modules as module (module.id)}
        {@const place = placementOf.get(module.id)!}
        {@const outOfSight = !unfolded && place.y >= foldedRows}
        <div
          class="cell"
          inert={outOfSight}
          style:grid-column="{place.x + 1} / span {place.w}"
          style:grid-row="{place.y + 1} / span {place.h}"
          animate:flip={{ duration: 160 }}
        >
          <ModulePanel
            moduleId={module.id}
            kind={module.kind}
            title={title(module.kind)}
            empty={empty(module)}
            action={action(module.kind)}
            {editing}
            bare={module.kind === 'overall' && module.h < 2}
            dragging={moving === module.id}
            resizing={resizing?.id === module.id}
            onGripDown={(event) => onGripDown(module.id, event)}
            onResizeDown={(event) => onResizeDown(module, event)}
            onRemove={() => void save(removeModule(widget.modules, module.id))}
            onnaturalheight={module.kind === 'milestones'
              ? (height) => onNaturalHeight(module.id, height)
              : undefined}
            onSettings={onsettings
              ? () => onsettings(settingsOf(module.kind), module.id)
              : undefined}
            accent={module.kind === 'todos' ? module.color : undefined}
            category={module.kind === 'todos'
              ? {
                  name: module.title || t('Tâches'),
                  icon: module.icon,
                  color: module.color || widget.accent,
                  editing,
                  palette,
                  onchange: (patch) =>
                    saveModule(module.id, {
                      ...(patch.title !== undefined ? { title: patch.title } : {}),
                      ...(patch.icon !== undefined ? { icon: patch.icon } : {}),
                      ...(patch.color !== undefined ? { color: patch.color } : {}),
                    }),
                }
              : undefined}
          >
            {#if module.kind === 'overall'}
              <ProgressBar
                {widget}
                {entry}
                error={linearError}
                {palette}
                big={module.h >= 2 && module.w <= 2}
                overall
              />
            {:else if module.kind === 'actions'}
              <ActionsGrid widgetId={widget.id} actions={widget.actions} />
            {:else if module.kind === 'todos'}
              <TaskList
                tasks={module.tasks}
                sendsTickets={module.tickets.service !== 'none'}
                ticketService={module.tickets.service}
                onchange={(tasks) => saveModule(module.id, { tasks })}
                onticket={(taskId) => createTaskTicket(widget.id, module.id, taskId)}
              />
            {:else}
              <MilestoneList {segments} />
            {/if}
          </ModulePanel>
        </div>
      {/each}
    </div>
  {/if}

  {#if error}
    <p class="error" role="alert" title={error}>{error}</p>
  {/if}
</div>

<style>
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: 0 var(--space-2) var(--space-2);
    overflow: hidden;
    font-variant-numeric: tabular-nums;
  }

  /* Columns of one icon cell, rows of half a cell (gaps included). */
  .modules {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    grid-auto-rows: calc(var(--cell-height) / 2 - var(--space-2) / 2);
    align-content: start;
    gap: var(--space-2);
  }

  .modules:not(.unfolded) {
    overflow: hidden;
  }

  /* Folded with more below: the modules fade out towards the bottom edge. */
  .modules.fading {
    mask-image: linear-gradient(to bottom, black calc(100% - var(--fade-height)), transparent);
  }

  .modules.unfolded {
    flex: none;
  }

  :global(.widget.unfolded) .body {
    flex: none;
  }

  .cell {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .cell > :global(.module) {
    flex: 1;
  }

  .no-modules,
  .error {
    margin: 0;
    padding: 0 var(--space-1);
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .error {
    overflow: hidden;
    color: var(--color-danger);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
