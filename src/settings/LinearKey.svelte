<script lang="ts">
  import { onMount } from 'svelte';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { deleteLinearKey, linearStatus, setLinearKey, type LinearStatus } from '$lib/ipc/linear';

  /** The Linear API key: typed once, checked against Linear, then kept by Windows. */
  let status = $state<LinearStatus | null>(null);
  let key = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function run(action: () => Promise<LinearStatus>) {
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
    if (key.trim()) void run(() => setLinearKey(key));
  }

  onMount(() => {
    linearStatus()
      .then((s) => (status = s))
      .catch((e) => (error = toDeskboardError(e).userMessage));
  });
</script>

<form class="key" onsubmit={save}>
  <label for="linear-key">{t('Clé API Linear')}</label>
  <div class="row">
    <input
      id="linear-key"
      type="password"
      autocomplete="off"
      spellcheck="false"
      placeholder={status?.configured ? '••••••••' : 'lin_api_…'}
      bind:value={key}
      disabled={busy}
    />
    <button type="submit" disabled={busy || !key.trim()}>{t('Enregistrer')}</button>
    {#if status?.configured}
      <button type="button" class="danger" disabled={busy} onclick={() => run(deleteLinearKey)}
        >{t('Retirer')}</button
      >
    {/if}
  </div>
  <p class="state" role="status">
    {#if busy}
      {t('Vérification auprès de Linear…')}
    {:else if status?.viewer}
      {t('Clé valide pour {name}.', { name: status.viewer })}
    {:else if status?.configured}
      {t('Une clé est enregistrée dans le Gestionnaire d’identifiants Windows.')}
    {:else}
      {t('Aucune clé. Crée-la dans Linear : Settings › Account › Security & access.')}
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
