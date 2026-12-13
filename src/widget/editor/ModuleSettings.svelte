<script lang="ts">
  import type { Config } from '$lib/bindings/Config';
  import type { Widget } from '$lib/bindings/Widget';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { updateWidget } from '$lib/ipc/config';
  import type { SettingsKind } from './tabs';
  import ActionsTab from './ActionsTab.svelte';
  import ProgressTab from './ProgressTab.svelte';
  import TicketsTab from './TicketsTab.svelte';

  /**
   * The settings of one module, opened by its gear in edit mode and drawn in place of the
   * widget's content. Name, colour, icon and links are edited on the widget itself.
   * Every change is saved at once.
   */
  let {
    widget,
    kind,
    moduleId = null,
    palette = [],
    onclose,
    onsaved,
  }: {
    widget: Widget;
    kind: SettingsKind;
    /** The module whose settings these are, for a task category. */
    moduleId?: string | null;
    palette?: string[];
    onclose: () => void;
    /** The saved config, applied at once without waiting for `config-changed`. */
    onsaved?: (config: Config) => void;
  } = $props();

  let error = $state<string | null>(null);

  const category = $derived(
    kind === 'tasks' ? (widget.modules.find((m) => m.id === moduleId) ?? null) : null,
  );
  const heading = $derived(
    kind === 'actions'
      ? t('Réglages des actions')
      : kind === 'tasks'
        ? t('Réglages de {name}', { name: category?.title || t('Tâches') })
        : t('Réglages de la progression'),
  );

  async function patch(changes: Partial<Widget>) {
    error = null;
    try {
      const saved = await updateWidget({ ...widget, ...changes });
      onsaved?.(saved);
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    }
  }
</script>

<section class="settings" aria-label={heading}>
  <div class="toolbar">
    <h2>{heading}</h2>
    <button type="button" class="done" onclick={onclose}>{t('Terminé')}</button>
  </div>
  {#if error}
    <p class="banner error" role="alert">{error}</p>
  {/if}

  {#if kind === 'progress'}
    <ProgressTab
      progress={widget.progress}
      {palette}
      onchange={(progress) => void patch({ progress })}
    />
  {:else if kind === 'tasks'}
    {#if category}
      {@const id = category.id}
      <TicketsTab
        target={category.tickets}
        widgetProject={widget.progress.linearProjectId}
        onchange={(tickets) =>
          void patch({
            modules: widget.modules.map((m) => (m.id === id ? { ...m, tickets } : m)),
          })}
      />
    {:else}
      <p class="banner">{t('Cette catégorie n’existe plus.')}</p>
    {/if}
  {:else}
    <ActionsTab actions={widget.actions} onchange={(actions) => void patch({ actions })} />
  {/if}
</section>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: 0 var(--space-3) var(--space-3);
    animation: settings-in var(--duration-normal) ease-out;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-bottom: var(--space-1);
    border-bottom: var(--border-width) solid var(--color-border);
  }

  h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .done {
    flex: none;
    min-height: var(--control-compact);
    padding: 0 var(--space-3);
    font: inherit;
    font-weight: var(--weight-semibold);
    color: var(--color-text);
    background: var(--color-accent-soft);
    border: var(--border-width) solid var(--color-accent-muted);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .banner {
    margin: 0;
    font-size: var(--text-sm);
  }

  .error {
    color: var(--color-danger);
  }

  @keyframes settings-in {
    from {
      opacity: 0;
      transform: translateY(var(--space-1));
    }
  }
</style>
