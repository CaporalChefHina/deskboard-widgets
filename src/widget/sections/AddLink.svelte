<script lang="ts">
  import type { Link } from '$lib/bindings/Link';
  import { t } from '$lib/i18n';
  import Papicon from '$lib/icons/Papicon.svelte';
  import { isAllowedUrl } from '$lib/links/schemes';
  import LazyPopover from '$lib/ui/LazyPopover.svelte';
  import { roomBelow, useRoom } from '$lib/widgets/room.svelte';

  /**
   * « + » after the links in edit mode: opens a small box (it grows out of the button)
   * to type a link and, optionally, its name. Enter adds it.
   */
  let { onadd }: { onadd: (link: Link) => void } = $props();

  let open = $state(false);
  let url = $state('');
  let label = $state('');
  let trigger = $state<HTMLElement | null>(null);
  const room = useRoom();
  /** A bare domain gets https:// in front. */
  const normalized = $derived(
    /^[a-z][a-z0-9+.-]*:/i.test(url.trim()) ? url.trim() : `https://${url.trim()}`,
  );
  const valid = $derived(url.trim() !== '' && isAllowedUrl(normalized));

  // Closing empties the box and gives the room back.
  $effect(() => {
    if (!open) {
      url = '';
      label = '';
      room?.release();
    }
  });

  function add(event: SubmitEvent) {
    event.preventDefault();
    if (!valid) return;
    onadd({
      id: crypto.randomUUID(),
      url: normalized,
      label: label.trim() || null,
      iconOverride: null,
    });
    open = false;
  }
</script>

<button
  bind:this={trigger}
  type="button"
  class="add-link"
  aria-haspopup="dialog"
  aria-expanded={open}
  data-state={open ? 'open' : 'closed'}
  aria-label={t('Ajouter un lien')}
  title={t('Ajouter un lien')}
  onclick={() => (open = !open)}
>
  <Papicon name="add" size="0.75rem" />
</button>
<LazyPopover
  bind:open
  anchor={trigger}
  contentClass="add-link-box"
  sideOffset={6}
  closeOnBlur={url.trim() === '' && label.trim() === ''}
>
  <form class="form" novalidate onsubmit={add} use:roomBelow={{ room, trigger: () => trigger }}>
    <input
      type="url"
      inputmode="url"
      placeholder="https://…"
      aria-label={t('Adresse du lien')}
      aria-invalid={url.trim() !== '' && !valid}
      bind:value={url}
    />
    <input
      type="text"
      placeholder={t('Nom (facultatif)')}
      aria-label={t('Nom du lien')}
      bind:value={label}
    />
    <button type="submit" disabled={!valid}>{t('Ajouter le lien')}</button>
  </form>
</LazyPopover>

<style>
  :global(.add-link) {
    display: grid;
    place-items: center;
    width: var(--control-compact);
    height: var(--control-compact);
    padding: 0;
    color: var(--color-text-muted);
    background: transparent;
    border: var(--border-width) dashed var(--color-border);
    border-radius: 50%;
    cursor: pointer;
  }

  :global(.add-link:hover),
  :global(.add-link[data-state='open']) {
    color: var(--color-accent-strong);
    border-color: var(--color-accent-muted);
  }

  /* Grows out of the « + »: from its corner, scaled down and transparent. */
  :global(.add-link-box) {
    z-index: 50;
    width: 15rem;
    padding: var(--space-2);
    color: var(--color-text);
    background: var(--color-menu);
    border-radius: var(--radius-md);
    box-shadow: var(--menu-shadow);
    transform-origin: top left;
    animation: grow-in var(--duration-normal) cubic-bezier(0.2, 0.9, 0.3, 1.2);
  }

  @keyframes -global-grow-in {
    from {
      opacity: 0;
      transform: scale(0.4);
    }
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  input {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  input[aria-invalid='true'] {
    border-color: var(--color-danger);
  }

  .form button {
    align-self: flex-end;
    min-height: var(--control-compact);
    padding: 0 var(--space-3);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
    color: var(--color-text);
    background: var(--color-accent-soft);
    border: var(--border-width) solid var(--color-accent-muted);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .form button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
