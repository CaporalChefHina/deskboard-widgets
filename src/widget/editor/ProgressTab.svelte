<script lang="ts">
  import ColorPicker from '$lib/ui/ColorPicker.svelte';
  import Select from '$lib/ui/Select.svelte';
  import { onMount } from 'svelte';
  import type { ManualSegment } from '$lib/bindings/ManualSegment';
  import type { Progress } from '$lib/bindings/Progress';
  import type { ProgressSource } from '$lib/bindings/ProgressSource';
  import { reorder } from '$lib/actions/reorder';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import {
    linearSnapshot,
    listLinearProjects,
    type LinearSnapshot,
    type ProjectSummary,
  } from '$lib/ipc/linear-data';

  let {
    progress,
    palette = [],
    onchange,
  }: { progress: Progress; palette?: string[]; onchange: (progress: Progress) => void } = $props();

  let projects = $state<ProjectSummary[] | null>(null);
  let projectsError = $state<string | null>(null);
  let snapshot = $state<LinearSnapshot | null>(null);

  const SOURCES: ProgressSource[] = ['none', 'linear', 'manual'];
  const milestones = $derived(
    (progress.linearProjectId &&
      snapshot?.entries[progress.linearProjectId]?.progress.milestones) ||
      [],
  );

  function sourceLabel(source: ProgressSource): string {
    if (source === 'linear') return t('Projet Linear');
    if (source === 'manual') return t('Saisie manuelle');
    return t('Aucune');
  }

  function patch(changes: Partial<Progress>) {
    onchange({ ...progress, ...changes });
  }

  function patchSegment(index: number, changes: Partial<ManualSegment>) {
    patch({
      manualSegments: progress.manualSegments.map((s, i) =>
        i === index ? { ...s, ...changes } : s,
      ),
    });
  }

  function addSegment() {
    const color =
      palette[progress.manualSegments.length % Math.max(palette.length, 1)] ?? '#4ea7fc';
    patch({
      manualSegments: [
        ...progress.manualSegments,
        {
          id: crypto.randomUUID(),
          name: `V${progress.manualSegments.length + 1}`,
          done: 0,
          total: 10,
          color,
        },
      ],
    });
  }

  function count(event: Event): number {
    const value = Math.round(Number((event.currentTarget as HTMLInputElement).value));
    return Number.isFinite(value) ? Math.max(0, value) : 0;
  }

  async function loadProjects() {
    projectsError = null;
    try {
      projects = await listLinearProjects();
    } catch (e) {
      projectsError = toDeskboardError(e).userMessage;
    }
  }

  onMount(() => {
    if (progress.source === 'linear') void loadProjects();
    linearSnapshot()
      .then((s) => (snapshot = s))
      .catch(() => (snapshot = null));
  });
</script>

<div class="field">
  <span class="label" id="source-label">{t('Source')}</span>
  <div class="choices" role="radiogroup" aria-labelledby="source-label">
    {#each SOURCES as source (source)}
      <button
        type="button"
        role="radio"
        aria-checked={progress.source === source}
        onclick={() => {
          patch({ source });
          if (source === 'linear' && projects === null) void loadProjects();
        }}>{sourceLabel(source)}</button
      >
    {/each}
  </div>
</div>

{#if progress.source !== 'none'}
  <div class="field">
    <label for="display">{t('Affichage')}</label>
    <Select
      id="display"
      value={progress.display}
      items={[
        { value: 'global', label: t('Barre globale') },
        { value: 'milestones', label: t('Barre segmentée par palier') },
      ]}
      onchange={(display: Progress['display']) => patch({ display })}
    />
  </div>
  <div class="field">
    <label for="width">{t('Largeur des segments')}</label>
    <Select
      id="width"
      value={progress.segmentWidth}
      items={[
        { value: 'byIssueCount', label: t('Selon le nombre de tâches') },
        { value: 'equal', label: t('Égale') },
      ]}
      onchange={(segmentWidth: Progress['segmentWidth']) => patch({ segmentWidth })}
    />
  </div>
{/if}

{#if progress.source === 'linear'}
  <div class="field">
    <label for="project">{t('Projet')}</label>
    {#if projects}
      <Select
        id="project"
        value={progress.linearProjectId ?? ''}
        placeholder={t('Choisir un projet…')}
        items={projects.map((project) => ({ value: project.id, label: project.name }))}
        onchange={(id: string) => patch({ linearProjectId: id || null })}
      />
    {:else if projectsError}
      <p class="error" role="alert">
        {projectsError}
        <button type="button" onclick={loadProjects}>{t('Réessayer')}</button>
      </p>
    {:else}
      <p class="hint">{t('Chargement des projets…')}</p>
    {/if}
  </div>
  <label class="check">
    <input
      type="checkbox"
      checked={progress.includeNoMilestone}
      onchange={(e) => patch({ includeNoMilestone: e.currentTarget.checked })}
    />
    {t('Afficher les tâches sans palier')}
  </label>
  {#if milestones.some((m) => m.id !== null)}
    <fieldset>
      <legend>{t('Couleurs des paliers')}</legend>
      {#each milestones as m, index (m.id ?? 'none')}
        {#if m.id !== null}
          {@const id = m.id}
          <div class="color-row">
            <span title={m.name}>{m.name}</span>
            <ColorPicker
              label={t('Couleur de {name}', { name: m.name })}
              value={progress.milestoneColors[id] ??
                palette[index % Math.max(palette.length, 1)] ??
                '#4ea7fc'}
              {palette}
              onchange={(color) =>
                patch({ milestoneColors: { ...progress.milestoneColors, [id]: color } })}
            />
          </div>
        {/if}
      {/each}
    </fieldset>
  {/if}
{/if}

{#if progress.source === 'manual'}
  <div class="segments-head">
    <span class="label">{t('Paliers')}</span>
    <button type="button" onclick={addSegment}>{t('+ Ajouter un palier')}</button>
  </div>
  {#if progress.manualSegments.length === 0}
    <p class="hint">{t('Aucun palier. Ajoute le premier.')}</p>
  {:else}
    <ol class="segments">
      {#each progress.manualSegments as segment, i (segment.id)}
        <li>
          <ColorPicker
            label={t('Couleur')}
            value={segment.color}
            {palette}
            onchange={(color) => patchSegment(i, { color })}
          />
          <input
            type="text"
            aria-label={t('Nom du palier')}
            value={segment.name}
            onchange={(e) =>
              patchSegment(i, { name: e.currentTarget.value.trim() || segment.name })}
          />
          <input
            type="number"
            min="0"
            aria-label={t('Fait')}
            value={segment.done}
            onchange={(e) => patchSegment(i, { done: count(e) })}
          />
          <span aria-hidden="true">/</span>
          <input
            type="number"
            min="0"
            aria-label={t('Total')}
            value={segment.total}
            onchange={(e) => patchSegment(i, { total: count(e) })}
          />
          <button
            type="button"
            aria-label={t('Monter')}
            title={t('Monter')}
            disabled={i === 0}
            onclick={() => patch({ manualSegments: reorder(progress.manualSegments, i, i - 1) })}
            >↑</button
          >
          <button
            type="button"
            class="danger"
            aria-label={t('Supprimer')}
            title={t('Supprimer')}
            onclick={() =>
              patch({ manualSegments: progress.manualSegments.filter((_, j) => j !== i) })}
            >×</button
          >
        </li>
      {/each}
    </ol>
  {/if}
{/if}

<style>
  .field {
    display: grid;
    grid-template-columns: minmax(var(--field-label-min), 1fr) minmax(0, 2fr);
    align-items: center;
    gap: var(--space-3);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  input,
  button {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  input[type='checkbox'] {
    min-height: 0;
  }

  input[type='number'] {
    width: var(--number-field);
  }

  button {
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  button[aria-checked='true'] {
    border-color: var(--color-accent);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-accent);
  }

  .danger {
    color: var(--color-danger);
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  legend {
    padding: 0 var(--space-1);
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .color-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .color-row span {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .segments-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .segments {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .segments li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .segments input[type='text'] {
    flex: 1;
    min-width: 0;
  }

  .hint,
  .error {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-danger);
  }
</style>
