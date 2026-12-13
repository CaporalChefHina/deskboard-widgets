<script lang="ts">
  import Select from '$lib/ui/Select.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import { onMount } from 'svelte';
  import type { TicketService } from '$lib/bindings/TicketService';
  import type { TicketTarget } from '$lib/bindings/TicketTarget';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { listLinearProjects, type ProjectSummary } from '$lib/ipc/linear-data';
  import { githubStatus, type GithubStatus } from '$lib/ipc/tickets';

  /**
   * Where a task category sends its new tasks, as tickets: nowhere, a Linear project or a
   * GitHub repository. Titles get the prefix set in the Settings.
   */
  let {
    target,
    /** The widget's Linear project, offered first when Linear is chosen. */
    widgetProject = null,
    onchange,
  }: {
    target: TicketTarget;
    widgetProject?: string | null;
    onchange: (target: TicketTarget) => void;
  } = $props();

  let projects = $state<ProjectSummary[] | null>(null);
  let projectsError = $state<string | null>(null);
  let github = $state<GithubStatus | null>(null);
  // The field follows what is typed; it is saved when left.
  // svelte-ignore state_referenced_locally
  let repo = $state(target.githubRepo);

  const SERVICES: TicketService[] = ['linear', 'github'];
  const REPO = /^[\w.-]+\/[\w.-]+$/;
  const repoValid = $derived(REPO.test(repo.trim()));

  function serviceLabel(service: TicketService): string {
    return service === 'github' ? 'GitHub' : 'Linear';
  }

  /**
   * Turning tickets back on picks the service set up before (its repository or project is
   * kept while off): GitHub when only a repository is known, else Linear.
   */
  function toggle(on: boolean) {
    if (!on) patch({ service: 'none' });
    else choose(target.githubRepo && !target.linearProjectId ? 'github' : 'linear');
  }

  function patch(changes: Partial<TicketTarget>) {
    onchange({ ...target, ...changes });
  }

  function choose(service: TicketService) {
    if (service === 'linear') {
      patch({ service, linearProjectId: target.linearProjectId || widgetProject || '' });
      if (projects === null) void loadProjects();
    } else {
      patch({ service });
    }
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
    if (target.service === 'linear') void loadProjects();
    githubStatus()
      .then((s) => (github = s))
      .catch(() => (github = null));
  });
</script>

<div class="toggle">
  <label for="ticket-switch">{t('Créer un ticket pour chaque nouvelle tâche')}</label>
  <Switch id="ticket-switch" checked={target.service !== 'none'} onchange={toggle} />
</div>

{#if target.service !== 'none'}
  <div class="field">
    <span class="label" id="service-label">{t('Service')}</span>
    <div class="choices" role="radiogroup" aria-labelledby="service-label">
      {#each SERVICES as service (service)}
        <button
          type="button"
          role="radio"
          aria-checked={target.service === service}
          onclick={() => choose(service)}>{serviceLabel(service)}</button
        >
      {/each}
    </div>
  </div>
{/if}

{#if target.service === 'linear'}
  <div class="field">
    <label for="ticket-project">{t('Projet')}</label>
    {#if projects}
      <Select
        id="ticket-project"
        value={target.linearProjectId}
        placeholder={t('Choisir un projet…')}
        items={projects.map((project) => ({ value: project.id, label: project.name }))}
        onchange={(id: string) => patch({ linearProjectId: id })}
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
  <p class="hint">{t('Le ticket est créé dans la première équipe du projet.')}</p>
{:else if target.service === 'github'}
  <div class="field">
    <label for="ticket-repo">{t('Dépôt')}</label>
    <input
      id="ticket-repo"
      type="text"
      spellcheck="false"
      placeholder="owner/repo"
      aria-invalid={repo.trim() !== '' && !repoValid}
      bind:value={repo}
      onchange={() => patch({ githubRepo: repo.trim() })}
    />
  </div>
  {#if repo.trim() !== '' && !repoValid}
    <p class="error" role="alert">{t('Écris le dépôt sous la forme propriétaire/nom.')}</p>
  {/if}
  {#if github && !github.configured}
    <p class="hint">{t('Ajoute d’abord un jeton GitHub dans les Paramètres.')}</p>
  {/if}
{/if}

{#if target.service !== 'none'}
  <p class="hint">
    {t('Chaque nouvelle tâche devient un ticket, avec le préfixe des Paramètres devant son titre.')}
  </p>
{/if}

<style>
  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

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
  .choices button,
  .error button {
    min-width: 0;
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  input[aria-invalid='true'] {
    border-color: var(--color-danger);
  }

  .choices button,
  .error button {
    cursor: pointer;
  }

  .choices button[aria-checked='true'] {
    border-color: var(--color-accent);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-accent);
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
