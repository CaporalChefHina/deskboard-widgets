<script lang="ts">
  import type { Widget } from '$lib/bindings/Widget';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { plainText } from '$lib/markdown/inline';
  import type { ModuleKind } from '$lib/bindings/ModuleKind';
  import { deleteWidget, updateWidget } from '$lib/ipc/config';
  import { addModule, missingModules } from '$lib/widgets/modules';

  /**
   * Toolbar of an unlocked widget, at its bottom edge: remove the widget, add a module.
   * Moving is done by the title bar, resizing by the edges, configuring by the pen,
   * leaving by the padlock.
   */
  let { widget }: { widget: Widget } = $props();

  let confirming = $state(false);
  let adding = $state(false);
  const missing = $derived(missingModules(widget.modules));

  function moduleName(kind: ModuleKind): string {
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

  function add(kind: ModuleKind) {
    adding = false;
    void attempt(() =>
      updateWidget({ ...widget, modules: addModule(widget.modules, kind, widget.size.cols) }),
    );
  }
  let error = $state<string | null>(null);

  async function attempt(action: () => Promise<unknown>) {
    error = null;
    try {
      await action();
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    }
  }
</script>

<div class="toolbar">
  {#if confirming}
    <div class="confirm" role="group" aria-label={t('Retirer ce widget ?')}>
      <button type="button" class="danger" onclick={() => attempt(() => deleteWidget(widget.id))}
        >{t('Retirer')}</button
      >
      <button type="button" onclick={() => (confirming = false)}>{t('Annuler')}</button>
    </div>
  {:else}
    <button
      type="button"
      class="remove"
      aria-label={t('Retirer {name}', { name: plainText(widget.name) })}
      title={t('Retirer {name}', { name: plainText(widget.name) })}
      onclick={() => (confirming = true)}>−</button
    >
  {/if}

  {#if missing.length > 0}
    <div class="add">
      <button
        type="button"
        aria-expanded={adding}
        aria-haspopup="menu"
        onclick={() => (adding = !adding)}>{t('+ Module')}</button
      >
      {#if adding}
        <div class="menu" role="menu" aria-label={t('Ajouter un module')}>
          {#each missing as kind (kind)}
            <button type="button" role="menuitem" onclick={() => add(kind)}
              >{moduleName(kind)}</button
            >
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  {#if error}
    <p class="error" role="alert" title={error}>{error}</p>
  {/if}
</div>

<style>
  /* Below the modules, in the flow: it never covers content. */
  .toolbar {
    position: relative;
    z-index: 1;
    display: flex;
    flex: none;
    margin: 0 var(--space-2) var(--space-2);
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1);
    background: color-mix(in srgb, var(--color-surface-solid) 80%, transparent);
    border: var(--border-width) solid var(--glass-panel-border);
    border-radius: calc(var(--widget-radius) - var(--space-1));
    box-shadow: inset 0 1px 0 var(--glass-panel-border);
  }

  button {
    min-width: var(--control-compact);
    min-height: var(--control-compact);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--glass-panel);
    border: var(--border-width) solid var(--glass-panel-border);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  .add {
    position: relative;
  }

  .menu {
    position: absolute;
    bottom: calc(100% + var(--space-1));
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 8rem;
    padding: var(--space-1);
    background: var(--color-surface-solid);
    border: var(--border-width) solid var(--glass-panel-border);
    border-radius: var(--radius-md);
  }

  .menu button {
    text-align: left;
    background: none;
    border-color: transparent;
  }

  .menu button:hover {
    background: var(--glass-panel);
  }

  .remove {
    padding: 0;
    font-size: var(--text-lg);
    line-height: 1;
    border-radius: 50%;
  }

  .danger {
    color: var(--color-danger);
    border-color: var(--color-danger);
  }

  .confirm {
    display: flex;
    gap: var(--space-1);
  }

  .error {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: var(--text-xs);
    color: var(--color-danger);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
