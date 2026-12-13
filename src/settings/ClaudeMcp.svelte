<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '$lib/i18n';
  import { claudeCodeCommand, mcpExePath } from '$lib/ipc/mcp';

  /**
   * How to let Claude read and write tasks: the command that adds Deskboard as an MCP
   * server to Claude Code. Nothing secret: the server only talks to this app, locally.
   */
  let command = $state<string | null>(null);
  let copied = $state(false);

  async function copy() {
    if (!command) return;
    await navigator.clipboard.writeText(command).catch(() => undefined);
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }

  onMount(() => {
    mcpExePath()
      .then((path) => (command = claudeCodeCommand(path)))
      .catch(() => (command = null));
  });
</script>

<div class="mcp">
  <label for="mcp-command">{t('Commande pour Claude Code')}</label>
  <div class="row">
    <input id="mcp-command" type="text" readonly spellcheck="false" value={command ?? ''} />
    <button type="button" disabled={!command} onclick={copy}>
      {copied ? t('Copié') : t('Copier')}
    </button>
  </div>
  <p class="hint">
    {t(
      'Lance cette commande une fois dans un terminal : Claude pourra lister tes widgets et lire, ajouter, cocher ou supprimer des tâches tant que Deskboard est ouvert.',
    )}
  </p>
</div>

<style>
  .mcp {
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
    font-family: var(--font-mono, monospace);
    font-size: var(--text-sm);
  }

  input,
  button {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  button {
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .hint {
    grid-column: 1 / -1;
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }
</style>
