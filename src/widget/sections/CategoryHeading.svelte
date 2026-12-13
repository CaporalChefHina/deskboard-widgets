<script lang="ts">
  import { tick } from 'svelte';
  import { t } from '$lib/i18n';
  import ProjectBadge from '../ProjectBadge.svelte';
  import ProjectIcon from '../ProjectIcon.svelte';

  /**
   * Title of a tasks module (a category): its icon in its colour, then its name. In edit
   * mode the icon opens the icon and colour menu and the name can be renamed in place.
   */
  let {
    name,
    icon,
    color,
    editing = false,
    palette = [],
    onchange,
  }: {
    /** Shown name: the category's, or « Tâches ». */
    name: string;
    icon: string;
    /** The category's colour, or the widget's when it has none. */
    color: string;
    editing?: boolean;
    palette?: readonly string[];
    onchange?: (patch: { title?: string; icon?: string; color?: string }) => void;
  } = $props();

  let renaming = $state(false);
  let draft = $state('');
  let field = $state<HTMLInputElement | null>(null);

  async function startRename() {
    draft = name;
    renaming = true;
    await tick();
    field?.select();
  }

  function finish(save: boolean) {
    if (!renaming) return;
    renaming = false;
    const next = draft.trim();
    if (save && next && next !== name) onchange?.({ title: next });
  }
</script>

<span class="heading" style:--color-accent={color}>
  {#if editing && onchange}
    <ProjectIcon
      {name}
      {icon}
      accent={color}
      {palette}
      onchange={(patch) => onchange({ icon: patch.icon, color: patch.accent })}
    />
  {:else if icon}
    <ProjectBadge {icon} />
  {/if}
  {#if renaming}
    <input
      class="rename-field"
      type="text"
      aria-label={t('Nom de la catégorie')}
      bind:this={field}
      bind:value={draft}
      onkeydown={(e) => {
        if (e.key === 'Enter') finish(true);
        if (e.key === 'Escape') {
          e.stopPropagation();
          finish(false);
        }
      }}
      onblur={() => finish(true)}
    />
  {:else if editing && onchange}
    <button
      type="button"
      class="rename"
      aria-label={t('Renommer la catégorie {name}', { name })}
      title={name}
      onclick={startRename}>{name}</button
    >
  {:else}
    <span class="name" title={name}>{name}</span>
  {/if}
</span>

<style>
  .heading {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    max-width: 100%;
    color: var(--color-accent);
  }

  .heading :global(.project-trigger) {
    width: 1.125rem;
    height: 1.125rem;
    margin: 0;
  }

  .name,
  .rename {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .rename {
    padding: 0;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
    background: none;
    border: 0;
    border-radius: var(--radius-sm);
    cursor: text;
  }

  .rename:hover {
    background: var(--color-menu-item-hover);
  }

  .rename-field {
    min-width: 0;
    width: 100%;
    padding: 0 var(--space-1);
    font: inherit;
    color: var(--color-text);
    text-transform: none;
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-sm);
    outline: none;
  }
</style>
