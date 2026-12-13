<script lang="ts">
  import Select from '$lib/ui/Select.svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import type { Action } from '$lib/bindings/Action';
  import type { ActionType } from '$lib/bindings/ActionType';
  import { ACTION_ICONS, DEFAULT_ACTION_ICON, actionIcon } from '$lib/actions/icons';
  import { reorder } from '$lib/actions/reorder';
  import { t } from '$lib/i18n';
  import { isAllowedUrl } from '$lib/links/schemes';

  let { actions, onchange }: { actions: Action[]; onchange: (actions: Action[]) => void } =
    $props();

  const TYPES: ActionType[] = ['openFolder', 'claudeTerminal', 'openUrl', 'command'];
  let dragging = $state<number | null>(null);

  function typeLabel(type: ActionType): string {
    switch (type) {
      case 'openFolder':
        return t('Ouvrir un dossier');
      case 'claudeTerminal':
        return t('Terminal avec Claude Code');
      case 'openUrl':
        return t('Ouvrir une adresse');
      case 'command':
        return t('Lancer un programme');
    }
  }

  function add(type: ActionType) {
    onchange([
      ...actions,
      {
        id: crypto.randomUUID(),
        label: typeLabel(type),
        icon: DEFAULT_ACTION_ICON[type],
        type,
        path: null,
        url: null,
        command: null,
        args: [],
      },
    ]);
  }

  function update(index: number, changes: Partial<Action>) {
    onchange(actions.map((a, i) => (i === index ? { ...a, ...changes } : a)));
  }

  async function browse(index: number) {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked === 'string') update(index, { path: picked });
  }

  function onDrop(index: number) {
    if (dragging !== null && dragging !== index) onchange(reorder(actions, dragging, index));
    dragging = null;
  }
</script>

<div class="add" role="group" aria-label={t('Ajouter une action')}>
  {#each TYPES as type (type)}
    {@const Icon = ACTION_ICONS[DEFAULT_ACTION_ICON[type]]}
    <button type="button" onclick={() => add(type)}>
      <Icon aria-hidden="true" style="width: var(--icon-size); height: var(--icon-size)" />
      {typeLabel(type)}
    </button>
  {/each}
</div>

{#if actions.length === 0}
  <p class="hint">{t('Aucune action. Choisis un type ci-dessus.')}</p>
{:else}
  <ol class="list">
    {#each actions as action, i (action.id)}
      {@const Icon = actionIcon(action.icon, action.type)}
      <li
        class="row"
        class:dragging={dragging === i}
        draggable="true"
        ondragstart={() => (dragging = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={() => onDrop(i)}
        ondragend={() => (dragging = null)}
      >
        <span class="handle" aria-hidden="true" title={t('Glisser pour réordonner')}>⋮⋮</span>
        <span class="icon"
          ><Icon
            aria-hidden="true"
            style="width: var(--icon-size); height: var(--icon-size)"
          /></span
        >
        <div class="fields">
          <input
            type="text"
            aria-label={t('Libellé')}
            value={action.label}
            onchange={(e) => update(i, { label: e.currentTarget.value.trim() || action.label })}
          />
          <Select
            label={t('Icône')}
            value={action.icon}
            items={Object.keys(ACTION_ICONS).map((icon) => ({ value: icon, label: icon }))}
            onchange={(icon: string) => update(i, { icon })}
          />
          <span class="type">{typeLabel(action.type)}</span>

          {#if action.type === 'openUrl'}
            <input
              class="wide"
              type="url"
              aria-label={t('Adresse')}
              placeholder="https://…"
              value={action.url ?? ''}
              aria-invalid={!!action.url && !isAllowedUrl(action.url)}
              onchange={(e) => update(i, { url: e.currentTarget.value.trim() || null })}
            />
          {:else}
            <div class="wide path">
              <input
                type="text"
                aria-label={action.type === 'command'
                  ? t('Dossier de travail (facultatif)')
                  : t('Dossier')}
                placeholder={action.type === 'command'
                  ? t('Dossier de travail (facultatif)')
                  : 'C:\\…'}
                value={action.path ?? ''}
                onchange={(e) => update(i, { path: e.currentTarget.value.trim() || null })}
              />
              <button type="button" onclick={() => browse(i)}>{t('Parcourir…')}</button>
            </div>
          {/if}

          {#if action.type === 'command' || action.type === 'claudeTerminal'}
            <input
              class="wide"
              type="text"
              aria-label={action.type === 'command'
                ? t('Programme')
                : t('Commande (vide = réglage global)')}
              placeholder={action.type === 'command'
                ? 'C:\\…\\programme.exe'
                : t('Commande (vide = réglage global)')}
              value={action.command ?? ''}
              onchange={(e) => update(i, { command: e.currentTarget.value.trim() || null })}
            />
            <textarea
              class="wide"
              rows="2"
              aria-label={t('Arguments (un par ligne)')}
              placeholder={t('Arguments (un par ligne)')}
              value={action.args.join('\n')}
              onchange={(e) =>
                update(i, {
                  args: e.currentTarget.value
                    .split(/\r?\n/)
                    .map((a) => a.trim())
                    .filter(Boolean),
                })}></textarea>
          {/if}
        </div>
        <div class="row-actions">
          <button
            type="button"
            aria-label={t('Monter')}
            title={t('Monter')}
            disabled={i === 0}
            onclick={() => onchange(reorder(actions, i, i - 1))}>↑</button
          >
          <button
            type="button"
            aria-label={t('Descendre')}
            title={t('Descendre')}
            disabled={i === actions.length - 1}
            onclick={() => onchange(reorder(actions, i, i + 1))}>↓</button
          >
          <button
            type="button"
            class="danger"
            aria-label={t('Supprimer')}
            title={t('Supprimer')}
            onclick={() => onchange(actions.filter((_, j) => j !== i))}>×</button
          >
        </div>
      </li>
    {/each}
  </ol>
{/if}

<style>
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  input,
  textarea,
  button {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  textarea {
    padding: var(--space-1) var(--space-2);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    resize: vertical;
  }

  input[aria-invalid='true'] {
    border-color: var(--color-danger);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .danger {
    color: var(--color-danger);
  }

  .hint {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .list {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
    border-top: var(--border-width) solid var(--color-border);
  }

  .row {
    display: grid;
    grid-template-columns: auto auto minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--space-2);
    padding: var(--space-2) 0;
    border-bottom: var(--border-width) solid var(--color-border);
  }

  .row.dragging {
    opacity: 0.5;
  }

  .handle {
    align-self: center;
    color: var(--color-text-muted);
    cursor: grab;
  }

  .icon {
    display: grid;
    place-items: center;
    height: var(--control-height);
  }

  .fields {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }

  .type {
    overflow: hidden;
    font-size: var(--text-xs);
    color: var(--color-text-muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .wide {
    grid-column: 1 / -1;
  }

  .path {
    display: flex;
    gap: var(--space-1);
  }

  .path input {
    flex: 1;
    min-width: 0;
  }

  .row-actions {
    display: flex;
    gap: var(--space-1);
  }

  .row-actions button {
    justify-content: center;
    width: var(--control-height);
    padding: 0;
  }
</style>
