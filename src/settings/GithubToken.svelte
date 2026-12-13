<script lang="ts">
  import { onMount } from 'svelte';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import {
    deleteGithubToken,
    githubStatus,
    setGithubToken,
    type GithubStatus,
  } from '$lib/ipc/tickets';

  /**
   * The GitHub token, for tasks sent as GitHub issues: typed once, checked against GitHub,
   * then kept by Windows.
   */
  let status = $state<GithubStatus | null>(null);
  let key = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function run(action: () => Promise<GithubStatus>) {
    busy = true;
    error = null;
    try {
      status = await action();
      key = '';
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    } finally {
      busy = false;
    }
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    if (key.trim()) void run(() => setGithubToken(key));
  }

  onMount(() => {
    githubStatus()
      .then((s) => (status = s))
      .catch((e) => (error = toDeskboardError(e).userMessage));
  });
</script>

<form class="key" onsubmit={save}>
  <label for="github-token">{t('Jeton GitHub')}</label>
  <div class="row">
    <input
      id="github-token"
      type="password"
      autocomplete="off"
      spellcheck="false"
      placeholder={status?.configured ? '••••••••' : 'github_pat_…'}
      bind:value={key}
      disabled={busy}
    />
    <button type="submit" disabled={busy || !key.trim()}>{t('Enregistrer')}</button>
    {#if status?.configured}
      <button type="button" class="danger" disabled={busy} onclick={() => run(deleteGithubToken)}
        >{t('Retirer')}</button
      >
    {/if}
  </div>
  <p class="state" role="status">
    {#if busy}
      {t('Vérification auprès de GitHub…')}
    {:else if status?.viewer}
      {t('Jeton valide pour {name}.', { name: status.viewer })}
    {:else if status?.configured}
      {t('Un jeton est enregistré dans le Gestionnaire d’identifiants Windows.')}
    {:else}
      {t(
        'Aucun jeton. Crée un jeton à accès limité sur GitHub (Settings › Developer settings), avec le droit Issues en écriture.',
      )}
    {/if}
  </p>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
</form>

<style>
  .key {
    display: grid;
    grid-template-columns: minmax(var(--field-label-min), 1fr) minmax(0, var(--field-control-max));
    align-items: center;
    gap: var(--space-1) var(--space-3);
  }

  .row {
    display: flex;
    gap: var(--space-1);
    min-width: 0;
  }

  input {
    flex: 1;
    min-width: 0;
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

  button {
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .danger {
    color: var(--color-danger);
  }

  .state,
  .error {
    grid-column: 1 / -1;
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-danger);
  }
</style>
