<script lang="ts">
  import Papicon from '$lib/icons/Papicon.svelte';
  import { t } from '$lib/i18n';
  import { setEditMode } from '$lib/ipc/editMode';

  /**
   * Padlock at the top right of a widget: opens edit mode for this widget. Hovering it
   * slides out a pen that does the same: in edit mode everything is edited in place
   * (title, icon and colour, links, modules and their settings).
   */
  let { id, name, editing }: { id: string; name: string; editing: boolean } = $props();
</script>

<div class="lock-controls" class:editing>
  <button
    type="button"
    class="pen"
    aria-label={t('Modifier {name}', { name })}
    title={t('Modifier {name}', { name })}
    aria-pressed={editing}
    onclick={() => void setEditMode(id, !editing).catch(() => undefined)}
  >
    <Papicon name="pen-alt" size="0.875rem" />
  </button>
  <button
    type="button"
    class="lock"
    aria-pressed={editing}
    aria-label={editing ? t('Verrouiller {name}', { name }) : t('Déverrouiller {name}', { name })}
    title={editing ? t('Verrouiller {name}', { name }) : t('Déverrouiller {name}', { name })}
    onclick={() => void setEditMode(id, !editing).catch(() => undefined)}
  >
    {#if editing}
      <Papicon name="unlock" size="0.875rem" />
    {:else}
      <Papicon name="lock" size="0.875rem" />
    {/if}
  </button>
</div>

<style>
  .lock-controls {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin-left: auto;
  }

  button {
    display: grid;
    place-items: center;
    width: var(--control-compact);
    height: var(--control-compact);
    padding: 0;
    color: var(--color-text-muted);
    background: transparent;
    border: var(--border-width) solid transparent;
    border-radius: 50%;
    cursor: pointer;
    transition:
      color var(--duration-fast) var(--easing-standard),
      background var(--duration-fast) var(--easing-standard),
      opacity var(--duration-normal) var(--easing-spring),
      transform var(--duration-normal) var(--easing-spring);
  }

  button:hover {
    color: var(--color-text);
    background: var(--glass-panel);
    border-color: var(--glass-panel-border);
  }

  /* The pen hides behind the padlock until the padlock area is hovered or focused. */
  .pen {
    opacity: 0;
    transform: translateX(calc(var(--control-compact) * 0.6)) scale(0.6);
    pointer-events: none;
  }

  .lock-controls:hover .pen,
  .lock-controls:focus-within .pen,
  .lock-controls.editing .pen {
    opacity: 1;
    transform: none;
    pointer-events: auto;
  }

  .lock[aria-pressed='true'] {
    color: var(--color-accent-strong);
    background: var(--color-accent-soft);
  }
</style>
