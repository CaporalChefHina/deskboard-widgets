<script lang="ts">
  import type { Link } from '$lib/bindings/Link';
  import type { LinkIconRule } from '$lib/bindings/LinkIconRule';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import Papicon from '$lib/icons/Papicon.svelte';
  import { openUrl } from '$lib/ipc/links';
  import LinkIcon from '$lib/links/LinkIcon.svelte';
  import { detectIcon } from '$lib/links/icons';
  import { linkLabel } from '$lib/links/label';
  import AddLink from './AddLink.svelte';

  /**
   * The project's links, next to the title. In edit mode a « + » after them adds one, and
   * a link under the pointer turns red with a bin: clicking it removes the link.
   */
  let {
    links,
    rules = [],
    editing = false,
    onchange,
  }: {
    links: readonly Link[];
    rules?: readonly LinkIconRule[];
    editing?: boolean;
    /** Saves the links (edit mode only). */
    onchange?: (links: Link[]) => void;
  } = $props();

  let error = $state<string | null>(null);

  async function open(url: string) {
    error = null;
    try {
      await openUrl(url);
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    }
  }

  function remove(id: string) {
    onchange?.(links.filter((l) => l.id !== id));
  }
</script>

<ul class="links" class:editing>
  {#each links as link (link.id)}
    {@const label = linkLabel(link)}
    <li>
      {#if editing}
        <button
          type="button"
          class="link remove"
          aria-label={t('Retirer le lien {name}', { name: label })}
          title={t('Retirer le lien {name}', { name: label })}
          onclick={() => remove(link.id)}
        >
          <span class="icon"
            ><LinkIcon icon={detectIcon(link.url, { override: link.iconOverride, rules })} /></span
          >
          <span class="bin"><Papicon name="trash" size="0.875rem" /></span>
        </button>
      {:else}
        <button
          type="button"
          class="link"
          aria-label={label}
          title={label}
          onclick={() => open(link.url)}
        >
          <LinkIcon icon={detectIcon(link.url, { override: link.iconOverride, rules })} />
        </button>
      {/if}
    </li>
  {/each}
  {#if editing && onchange}
    <li>
      <AddLink onadd={(link) => onchange([...links, link])} />
    </li>
  {/if}
</ul>
{#if error}
  <p class="error" role="alert" title={error}>{error}</p>
{/if}

<style>
  /* In the title bar, next to the name: small round icons, like window controls. */
  .links {
    display: flex;
    flex: none;
    gap: calc(var(--space-1) / 2);
    min-width: 0;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .link {
    position: relative;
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
      background var(--duration-fast) var(--easing-standard);
  }

  .link:hover {
    color: var(--color-accent-strong);
    background: var(--glass-panel);
    border-color: var(--glass-panel-border);
  }

  /* Edit mode: under the pointer, the icon gives way to a red bin. */
  .icon,
  .bin {
    display: grid;
    place-items: center;
    grid-area: 1 / 1;
    transition: opacity var(--duration-fast) var(--easing-standard);
  }

  .bin {
    opacity: 0;
  }

  .remove:hover,
  .remove:focus-visible {
    color: var(--color-surface-solid);
    background: var(--color-danger);
    border-color: var(--color-danger);
  }

  .remove:hover .icon,
  .remove:focus-visible .icon {
    opacity: 0;
  }

  .remove:hover .bin,
  .remove:focus-visible .bin {
    opacity: 1;
  }

  .error {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: var(--text-xs);
    color: var(--color-danger);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>
