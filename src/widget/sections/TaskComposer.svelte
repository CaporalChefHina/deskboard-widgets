<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { readAsDataUrl, saveImage } from '$lib/ipc/images';
  import { imageMarkdown } from '$lib/tasks/images';
  import type { TicketService } from '$lib/bindings/TicketService';
  import Switch from '$lib/ui/Switch.svelte';

  /**
   * Writing a task, as on a Trello card: a title, then a description in markdown. An
   * image pasted (Ctrl+V) or dropped into the description is saved next to the config and
   * inserted where the cursor is. Enter in the title or « Ajouter » saves; Escape cancels.
   */
  let {
    title: initialTitle = '',
    description: initialDescription = '',
    submitLabel,
    ticketService = 'none',
    onsubmit,
    oncancel,
  }: {
    title?: string;
    description?: string;
    submitLabel: string;
    /** A new task in a category that sends tickets: a switch says whether this one does. */
    ticketService?: TicketService;
    onsubmit: (task: { title: string; description: string; ticket: boolean }) => void;
    oncancel: () => void;
  } = $props();

  /** Create the ticket of this task: on by default where the category sends tickets. */
  let withTicket = $state(true);

  // The card starts from the task as it was; the props are not followed afterwards.
  // svelte-ignore state_referenced_locally
  let title = $state(initialTitle);
  // svelte-ignore state_referenced_locally
  let description = $state(initialDescription);
  let titleField = $state<HTMLInputElement | null>(null);
  let descriptionField = $state<HTMLTextAreaElement | null>(null);
  let saving = $state(0);
  let error = $state<string | null>(null);
  const valid = $derived(title.trim() !== '' && saving === 0);

  onMount(() => {
    titleField?.focus();
  });

  function submit(event?: Event) {
    event?.preventDefault();
    if (!valid) return;
    onsubmit({
      title: title.trim(),
      description: description.trim(),
      ticket: ticketService !== 'none' && withTicket,
    });
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.stopPropagation();
      oncancel();
    }
  }

  /** Inserts `text` at the cursor of the description. */
  async function insert(text: string) {
    const field = descriptionField;
    const start = field?.selectionStart ?? description.length;
    const end = field?.selectionEnd ?? description.length;
    const before = description.slice(0, start);
    const spacer = before === '' || before.endsWith('\n') ? '' : '\n';
    description = `${before}${spacer}${text}\n${description.slice(end)}`;
    await tick();
    const caret = before.length + spacer.length + text.length + 1;
    field?.setSelectionRange(caret, caret);
  }

  async function addImages(files: File[]) {
    error = null;
    for (const file of files.filter((f) => f.type.startsWith('image/'))) {
      saving++;
      try {
        const name = await saveImage(await readAsDataUrl(file));
        await insert(imageMarkdown(name));
      } catch (e) {
        error = toDeskboardError(e).userMessage;
      } finally {
        saving--;
      }
    }
  }

  function onPaste(event: ClipboardEvent) {
    const files = [...(event.clipboardData?.files ?? [])];
    if (files.some((f) => f.type.startsWith('image/'))) {
      event.preventDefault();
      void addImages(files);
    }
  }

  function onDrop(event: DragEvent) {
    const files = [...(event.dataTransfer?.files ?? [])];
    if (files.length === 0) return;
    event.preventDefault();
    void addImages(files);
  }
</script>

<form class="composer" novalidate onsubmit={submit}>
  <input
    class="title"
    type="text"
    placeholder={t('Titre de la tâche')}
    aria-label={t('Titre de la tâche')}
    bind:this={titleField}
    bind:value={title}
    onkeydown={onKeydown}
  />
  <textarea
    class="description"
    rows="3"
    placeholder={t('Description (markdown, liens, images collées ou déposées)')}
    aria-label={t('Description de la tâche')}
    bind:this={descriptionField}
    bind:value={description}
    onkeydown={onKeydown}
    onpaste={onPaste}
    ondrop={onDrop}
    ondragover={(e) => e.preventDefault()}></textarea>
  {#if saving > 0}
    <p class="note" role="status">{t('Enregistrement de l’image…')}</p>
  {/if}
  {#if error}
    <p class="note error" role="alert">{error}</p>
  {/if}
  {#if ticketService !== 'none'}
    <div class="ticket">
      <label for="task-ticket"
        >{ticketService === 'github'
          ? t('Créer un ticket GitHub')
          : t('Créer un ticket Linear')}</label
      >
      <Switch id="task-ticket" checked={withTicket} onchange={(on) => (withTicket = on)} />
    </div>
  {/if}
  <div class="buttons">
    <button type="button" class="cancel" onclick={oncancel}>{t('Annuler')}</button>
    <button type="submit" class="submit" disabled={!valid}>{submitLabel}</button>
  </div>
</form>

<style>
  .ticket {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .composer {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2);
    background: var(--color-menu);
    border-radius: var(--radius-md);
    box-shadow: var(--menu-shadow);
    animation: composer-in var(--duration-normal) ease-out;
  }

  input,
  textarea {
    min-width: 0;
    padding: var(--space-1) var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  .title {
    font-weight: var(--weight-semibold);
  }

  textarea {
    resize: vertical;
  }

  .note {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-danger);
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  button {
    min-height: var(--control-compact);
    padding: 0 var(--space-3);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: none;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .submit {
    font-weight: var(--weight-semibold);
    background: var(--color-accent-soft);
    border-color: var(--color-accent-muted);
  }

  .submit:disabled {
    opacity: 0.5;
    cursor: default;
  }

  @keyframes composer-in {
    from {
      opacity: 0;
      transform: translateY(calc(-1 * var(--space-1)));
    }
  }
</style>
