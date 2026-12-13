<script lang="ts">
  import { tick } from 'svelte';
  import { t } from '$lib/i18n';
  import { plainText, renderInline } from '$lib/markdown/inline';

  /**
   * A title written in inline markdown (**bold**, *italic*, ~~struck~~, `code`). With
   * `onrename`, a click turns it into a field: Enter or leaving it saves, Escape cancels.
   */
  let {
    value,
    level = 1,
    onrename,
  }: {
    value: string;
    level?: 1 | 2 | 3;
    onrename?: (next: string) => void;
  } = $props();

  let editing = $state(false);
  let draft = $state('');
  let field = $state<HTMLInputElement | null>(null);
  const html = $derived(renderInline(value));
  const plain = $derived(plainText(value));

  async function start() {
    draft = value;
    editing = true;
    await tick();
    field?.focus();
    field?.select();
  }

  function finish(save: boolean) {
    if (!editing) return;
    editing = false;
    const next = draft.trim();
    if (save && next && next !== value) onrename?.(next);
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') finish(true);
    else if (event.key === 'Escape') {
      event.stopPropagation(); // Escape here cancels the rename, not the edit mode
      finish(false);
    }
  }
</script>

{#if editing}
  <input
    class="name field"
    type="text"
    aria-label={t('Nom du widget')}
    bind:this={field}
    bind:value={draft}
    onkeydown={onKeydown}
    onblur={() => finish(true)}
  />
{:else}
  <svelte:element this={`h${level}`} class="name" title={plain}>
    {#if onrename}
      <button
        type="button"
        class="rename"
        aria-label={t('Renommer {name}', { name: plain })}
        onclick={start}
      >
        <!-- eslint-disable-next-line svelte/no-at-html-tags -- sanitised by DOMPurify in renderInline -->
        {@html html}
      </button>
    {:else}
      <!-- eslint-disable-next-line svelte/no-at-html-tags -- sanitised by DOMPurify in renderInline -->
      {@html html}
    {/if}
  </svelte:element>
{/if}

<style>
  .name {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-family: var(--font-display);
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-display);
    line-height: var(--leading-tight);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  /* The title is already semibold: bold has to stand out from it. */
  .name :global(strong) {
    font-weight: var(--weight-heavy);
  }

  .name :global(code) {
    font-family: var(--font-mono);
    font-size: 0.9em;
  }

  .rename {
    max-width: 100%;
    padding: 0;
    overflow: hidden;
    font: inherit;
    letter-spacing: inherit;
    color: inherit;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    cursor: text;
  }

  .rename:hover {
    background: var(--color-menu-item-hover);
  }

  .field {
    flex: 1;
    min-width: 0;
    padding: 0 var(--space-1);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-sm);
    outline: none;
  }
</style>
