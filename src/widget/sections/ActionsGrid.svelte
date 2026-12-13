<script lang="ts">
  import type { Action } from '$lib/bindings/Action';
  import { actionIcon } from '$lib/actions/icons';
  import { toDeskboardError } from '$lib/errors';
  import { runAction } from '$lib/ipc/actions';

  let { widgetId, actions }: { widgetId: string; actions: readonly Action[] } = $props();

  let running = $state<string | null>(null);
  let error = $state<string | null>(null);

  async function run(action: Action) {
    running = action.id;
    error = null;
    try {
      await runAction(widgetId, action.id);
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    } finally {
      running = null;
    }
  }
</script>

<div class="host">
  <ul class="actions">
    {#each actions as action (action.id)}
      {@const Icon = actionIcon(action.icon, action.type)}
      <li>
        <button
          type="button"
          title={action.label}
          aria-label={action.label}
          aria-busy={running === action.id}
          disabled={running === action.id}
          onclick={() => run(action)}
        >
          <span class="icon"
            ><Icon
              aria-hidden="true"
              style="width: var(--icon-size); height: var(--icon-size)"
            /></span
          >
          <span class="label">{action.label}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>
{#if error}
  <p class="error" role="alert" title={error}>{error}</p>
{/if}

<style>
  /* The module's own width decides, not the widget's: see the query below. */
  .host {
    container-type: inline-size;
  }

  .actions {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--action-tile), 1fr));
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    width: 100%;
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--glass-panel);
    border: var(--border-width) solid var(--glass-panel-border);
    box-shadow: inset 0 1px 0 var(--glass-panel-border);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  button:hover {
    border-color: var(--color-accent-muted);
  }

  button[aria-busy='true'] {
    cursor: progress;
    opacity: 0.6;
  }

  /* Long labels must not squeeze the icon. */
  .icon {
    display: flex;
    flex: none;
  }

  .label {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  /* A narrow module (about one icon cell): icons only, the name stays in the tooltip. */
  @container (max-width: 8rem) {
    .actions {
      grid-template-columns: repeat(auto-fill, minmax(var(--control-height), 1fr));
    }

    button {
      justify-content: center;
      padding: 0;
    }

    .label {
      display: none;
    }
  }

  .error {
    margin: 0;
    overflow: hidden;
    font-size: var(--text-xs);
    color: var(--color-danger);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
