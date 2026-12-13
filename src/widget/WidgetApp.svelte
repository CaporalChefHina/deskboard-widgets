<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { setExpanded } from '$lib/ipc/expand';
  import type { Config } from '$lib/bindings/Config';
  import { setLanguage } from '$lib/i18n';
  import { getEditMode, onEditModeChanged, setEditMode, startDrag } from '$lib/ipc/editMode';
  import { gridCell, takeEditorRequest, updateWidget } from '$lib/ipc/config';
  import type { Cell } from '$lib/bindings/Cell';
  import { provideRoom } from '$lib/widgets/room.svelte';
  import { plainText } from '$lib/markdown/inline';
  import ProjectIcon from './ProjectIcon.svelte';
  import GlassBackdrop from './GlassBackdrop.svelte';
  import { onConfigChanged, onOpenEditor } from '$lib/ipc/events';
  import type { LinearSnapshot } from '$lib/bindings/LinearSnapshot';
  import { linearSnapshot, onLinearUpdated } from '$lib/ipc/linear-data';
  import { vibrancySupported } from '$lib/ipc/vibrancy';
  import { findWidget, widgetIdFromUrl } from '$lib/widgets/find';
  import { stableValue } from '$lib/widgets/stable';
  import EditControls from './EditControls.svelte';
  import type ModuleSettingsType from './editor/ModuleSettings.svelte';
  import { settingsFor, type SettingsKind } from './editor/tabs';
  import LockControls from './LockControls.svelte';
  import ResizeHandles from './ResizeHandles.svelte';
  import { t } from '$lib/i18n';
  import WidgetView from './WidgetView.svelte';

  let { initialConfig }: { initialConfig: Config | null } = $props();

  const id = widgetIdFromUrl(window.location.search);
  let config = $state<Config | null>(null);
  const current = $derived(config ?? initialConfig);
  // Saves elsewhere (another widget's geometry or tasks) keep these references, so
  // this widget does not re-render.
  const keepWidget = stableValue<ReturnType<typeof findWidget>>();
  const keepLinkRules = stableValue<NonNullable<typeof current>['settings']['linkIcons']>();
  const keepPalette = stableValue<string[]>();
  const widget = $derived(keepWidget(findWidget(current, id)));
  const linkRules = $derived(keepLinkRules(current?.settings.linkIcons ?? []));
  const palette = $derived(keepPalette(current?.settings.palette ?? []));
  /** Unlocked widgets (padlock open): only they can be moved, resized or removed. */
  let unlocked = $state<string[]>([]);
  const editing = $derived(id !== null && unlocked.includes(id));
  /** Cached Linear progress, refreshed by the Rust timeline loop. */
  let linear = $state<LinearSnapshot | null>(null);
  /** The settings panel (with its drop-down lists), loaded the first time it opens. */
  let ModuleSettings = $state<typeof ModuleSettingsType | null>(null);
  $effect(() => {
    if (editor !== null && !ModuleSettings) {
      void import('./editor/ModuleSettings.svelte').then((m) => (ModuleSettings = m.default));
    }
  });
  /** Settings of one module, shown in place of the content, or null. */
  let editor = $state<SettingsKind | null>(null);
  /** The module whose settings are open, for per-module settings (a task category). */
  let editorModule = $state<string | null>(null);
  /** The settings need more room than a small widget: the window widens to this. */
  const EDITOR_WIDTH = 440;
  /** Desktop icon cell (from Rust): the module grid is measured in it. */
  let cell = $state<Cell | undefined>(undefined);
  let glassSupported = $state(false);
  /** The wallpaper is drawn and refracted behind the widget (liquid glass). */
  let liquid = $state(false);
  const glassMode = $derived(current?.settings.vibrancy ? current.settings.glass : null);
  /** Native acrylic behind the window (blur); clear and wallpaper have none. */
  const glass = $derived(glassSupported && glassMode === 'blur');
  const clear = $derived(glassMode === 'clear');

  /** Unfolding is instant; a short delay on leaving keeps a pass over the edge from folding it. */
  const LEAVE_DELAY = 350;
  let hovering = $state(false);
  let hoverTimer: ReturnType<typeof setTimeout> | undefined;
  /** Every row laid out: true while expanded, and while folding back. */
  let unfolded = $state(false);
  /** Room asked by an open menu (icon picker…): the widget unfolds until it fits. */
  const room = provideRoom();
  const wantOpen = $derived(
    (hovering || editing || editor !== null || room.asked) && widget !== null,
  );
  const wantWidth = $derived(Math.max(editor !== null ? EDITOR_WIDTH : 0, room.width) || undefined);
  /** Height to unfold to: the content, or more when a menu needs it. */
  const wanted = (contentHeight: number) => Math.max(contentHeight, room.height);

  function onPointerEnter() {
    clearTimeout(hoverTimer); // back before the fold: stay open
    hovering = true;
  }

  function onPointerLeave() {
    clearTimeout(hoverTimer);
    hoverTimer = setTimeout(() => (hovering = false), LEAVE_DELAY);
  }

  function sheet(): HTMLElement | null {
    return document.querySelector<HTMLElement>('.widget');
  }

  /** Latest request wins: Rust cancels the running unfold when a new one comes. */
  let request = 0;

  async function unfold() {
    if (!id) return;
    const mine = ++request;
    const collapsedHeight = window.innerHeight;
    unfolded = true;
    await tick();
    const element = sheet();
    const height = element?.offsetHeight ?? 0;
    if (mine !== request) return;
    // Nothing more to show than the margin under the modules: stay folded (unless
    // unlocked or editing).
    const margin = element ? parseFloat(getComputedStyle(element).paddingBottom) || 0 : 0;
    if (height - margin <= collapsedHeight + 1 && !editing && editor === null && !room.asked) {
      unfolded = false;
      return;
    }
    await setExpanded(id, true, wanted(height), wantWidth).catch(() => undefined);
  }

  async function fold() {
    if (!id) return;
    const mine = ++request;
    await setExpanded(id, false).catch(() => undefined);
    if (mine === request) unfolded = false;
  }

  $effect(() => {
    void wantWidth; // opening or closing the editor resizes an unfolded widget
    void room.height; // so does a menu asking for more room
    if (wantOpen) void unfold();
    else void fold();
  });

  /** Content that grows or shrinks while expanded (module added, task checked…). */
  $effect(() => {
    const element = unfolded ? sheet() : null;
    if (!element || !id) return;
    let last = element.offsetHeight;
    const observer = new ResizeObserver(() => {
      const height = element.offsetHeight;
      if (Math.abs(height - last) < 1 || !wantOpen) return;
      last = height;
      void setExpanded(id, true, wanted(height), wantWidth).catch(() => undefined);
    });
    observer.observe(element);
    return () => observer.disconnect();
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape' || !id) return;
    if (editor !== null) editor = null;
    else if (editing) void setEditMode(id, false);
  }

  /**
   * A request held by Rust for this widget (a new widget, the tray…): enters edit mode,
   * and opens a module's settings when the request names one.
   */
  async function readEditorRequest() {
    if (!id) return;
    const tab = await takeEditorRequest(id).catch(() => undefined);
    if (tab === undefined) return;
    openSettings(settingsFor(tab));
  }

  function openSettings(kind: SettingsKind | null, moduleId: string | null = null) {
    if (!id) return;
    if (!editing) void setEditMode(id, true).catch(() => undefined);
    if (kind) {
      editor = kind;
      editorModule = moduleId;
    }
  }

  function save(patch: Partial<NonNullable<typeof widget>>) {
    if (!widget) return;
    void updateWidget({ ...widget, ...patch })
      .then((next) => (config = next))
      .catch(() => undefined);
  }

  /** In edit mode the title bar is the handle; its buttons keep working. */
  function onHeaderPointerDown(event: PointerEvent) {
    if (!editing || !id || event.button !== 0) return;
    if (event.target instanceof Element && event.target.closest('button, a, input')) return;
    event.preventDefault();
    void startDrag(id).catch(() => undefined);
  }

  onMount(() => {
    void vibrancySupported()
      .then((value) => (glassSupported = value))
      .catch(() => (glassSupported = false));
    void gridCell()
      .then((c) => (cell = c))
      .catch(() => undefined);
    void linearSnapshot()
      .then((snapshot) => (linear = snapshot))
      .catch(() => (linear = null));
    void getEditMode()
      .then((ids) => (unlocked = ids))
      .catch(() => (unlocked = []));
    const root = document.documentElement;
    root.addEventListener('pointerleave', onPointerLeave);
    void readEditorRequest();
    const stops = [
      onOpenEditor(() => void readEditorRequest()),
      onConfigChanged((next) => {
        config = next;
        void gridCell()
          .then((c) => (cell = c))
          .catch(() => undefined);
        setLanguage(next.settings.language);
        document.documentElement.dataset.theme = next.settings.theme;
      }),
      onEditModeChanged((ids) => (unlocked = ids)),
      onLinearUpdated((snapshot) => (linear = snapshot)),
    ];
    return () => {
      root.removeEventListener('pointerleave', onPointerLeave);
      clearTimeout(hoverTimer);
      for (const stop of stops) void stop.then((unlisten) => unlisten());
    };
  });
</script>

<!-- Any move over the window counts as entering (the window may open under the pointer). -->
<svelte:window onkeydown={onKeydown} onpointermove={onPointerEnter} />

{#if widget}
  <main
    class="window"
    class:glass
    class:clear
    class:liquid={liquid && glassMode === 'wallpaper'}
    class:editor={editor !== null}
  >
    {#if glassMode === 'wallpaper'}
      <GlassBackdrop onavailable={(available) => (liquid = available)} />
    {/if}
    <WidgetView
      {widget}
      {editing}
      {unfolded}
      {cell}
      active={wantOpen}
      {linear}
      {linkRules}
      {palette}
      {onHeaderPointerDown}
      onrename={(name) => save({ name })}
      onlinks={(links) => save({ links })}
      onsettings={(kind, moduleId) => openSettings(kind, moduleId)}
      body={editor !== null ? editorBody : undefined}
    >
      {#snippet headerStart()}
        <ProjectIcon
          name={plainText(widget.name)}
          icon={widget.icon}
          accent={widget.accent}
          opacity={widget.window.opacity}
          {palette}
          onchange={({ opacity, ...patch }) =>
            save(
              opacity === undefined ? patch : { ...patch, window: { ...widget.window, opacity } },
            )}
        />
      {/snippet}
      {#snippet headerEnd()}
        <LockControls id={widget.id} name={plainText(widget.name)} {editing} />
      {/snippet}
      {#if editing && editor === null}
        <EditControls {widget} />
      {/if}
    </WidgetView>
    {#if editing && editor === null}
      <ResizeHandles id={widget.id} />
    {/if}
  </main>
  {#snippet editorBody()}
    {#if widget && editor !== null && ModuleSettings}
      <ModuleSettings
        {widget}
        kind={editor}
        moduleId={editorModule}
        {palette}
        onclose={() => (editor = null)}
        onsaved={(next) => (config = next)}
      />
    {/if}
  {/snippet}
{:else}
  <main class="window">
    <p class="unavailable" role="alert">
      {current
        ? t('Ce widget n’existe plus.')
        : t('Configuration illisible : ouvre les Paramètres.')}
    </p>
  </main>
{/if}

<style>
  .window {
    height: 100vh;
  }

  /* Over the refracted wallpaper: the widget's own tint, at its full share. */
  .window.liquid :global(.widget) {
    position: relative;
    z-index: 1;
    --glass-tint: 100%;
  }

  /* The editor is laid out at its own width before the window has widened, and scrolls
     when the screen is too short for it. */
  .window.editor {
    overflow-y: auto;
  }

  .window.editor :global(.widget) {
    width: max(100%, 440px);
  }

  .unavailable {
    display: grid;
    place-items: center;
    height: 100%;
    margin: 0;
    padding: var(--space-3);
    text-align: center;
    color: var(--color-text-muted);
    background: var(--color-surface);
    border-radius: var(--widget-radius);
  }
</style>
