<script lang="ts">
  import { flip } from 'svelte/animate';
  import { fly } from 'svelte/transition';
  import type { TicketService } from '$lib/bindings/TicketService';
  import type { Task } from '$lib/bindings/Task';
  import { toDeskboardError } from '$lib/errors';
  import { t } from '$lib/i18n';
  import Papicon from '$lib/icons/Papicon.svelte';
  import { openUrl } from '$lib/ipc/links';
  import {
    addTask,
    newTask,
    removeTask,
    shownTasks,
    toggleTask,
    updateTask,
  } from '$lib/tasks/tasks';
  import LazyPopover from '$lib/ui/LazyPopover.svelte';
  import { roomBelow, useRoom } from '$lib/widgets/room.svelte';
  import TaskComposer from './TaskComposer.svelte';

  /**
   * The tasks of one category: the latest checked task on top, struck through, then the
   * open ones. A task's title opens its card (description, edit, delete); « + Ajouter une
   * tâche » opens an empty card to write one. When the category sends its tasks as
   * tickets, the new task's card has a switch (on by default): on, the task becomes a
   * Linear or GitHub ticket once saved, and shows its key.
   */
  let {
    tasks,
    sendsTickets = false,
    ticketService = 'linear',
    onchange,
    onticket,
  }: {
    tasks: readonly Task[];
    /** The category sends its new tasks to Linear or GitHub. */
    sendsTickets?: boolean;
    /** Where those tickets go, named on the new task's switch. */
    ticketService?: TicketService;
    /** Saves the tasks; resolves once saved. */
    onchange: (tasks: Task[]) => void | Promise<void>;
    /** Creates the ticket of a saved task. */
    onticket?: (taskId: string) => Promise<unknown>;
  } = $props();

  const shown = $derived(shownTasks(tasks));
  /** markdown-it and DOMPurify, loaded when a card first opens. */
  let renderDescription = $state<((source: string) => string) | null>(null);
  $effect(() => {
    if (open !== null && open !== 'new' && !renderDescription) {
      void import('$lib/tasks/description').then((m) => (renderDescription = m.renderDescription));
    }
  });
  /** On screen, in order: the latest checked task, then the open ones. */
  const ordered = $derived(shown.latestDone ? [shown.latestDone, ...shown.open] : shown.open);
  const reduced =
    typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** Striking a title through, then moving it up (none when motion is reduced). */
  const STRIKE_MS = reduced ? 0 : 420;
  const MOVE_MS = reduced ? 0 : 260;
  /** The task being struck through, before it is saved as done. */
  let striking = $state<string | null>(null);
  const room = useRoom();
  /** Card open: a task's id, `new` for the composer, or null. */
  let open = $state<string | null>(null);
  /** The open card is being edited (its composer is shown). */
  let editingCard = $state(false);
  /** The button a card opens from, so the widget grows until the card fits below it. */
  function anchor(key: string): HTMLElement | null {
    return document.querySelector<HTMLElement>(`[data-card-anchor="${CSS.escape(key)}"]`);
  }
  let error = $state<string | null>(null);
  /** The task whose ticket is being created. */
  let sending = $state<string | null>(null);

  async function add(title: string, description: string, ticket: boolean) {
    const task = newTask(title, description);
    setOpen(null);
    await onchange(addTask(tasks, task));
    if (ticket) await sendTicket(task.id);
  }

  async function sendTicket(id: string) {
    if (!onticket || sending) return;
    sending = id;
    error = null;
    try {
      await onticket(id);
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    } finally {
      sending = null;
    }
  }

  function openTicket(url: string) {
    openUrl(url).catch((e) => (error = toDeskboardError(e).userMessage));
  }

  function setOpen(id: string | null) {
    open = id;
    cardOpen = id !== null;
    editingCard = false;
    if (id === null) room?.release();
  }

  /** One card at a time, anchored to the task (or « Ajouter ») it opened from. */
  let cardOpen = $state(false);
  // Closed by the menu itself (Escape, a click outside).
  $effect(() => {
    if (!cardOpen && open !== null) setOpen(null);
  });
  const openTask = $derived(open && open !== 'new' ? tasks.find((t) => t.id === open) : undefined);

  /**
   * Checking a task: its title is struck through little by little, then it moves up to
   * the top, and the task checked before it leaves upwards. Unchecking is immediate.
   */
  async function check(task: Task) {
    if (task.done || striking) {
      onchange(toggleTask(tasks, task.id, Date.now()));
      return;
    }
    striking = task.id;
    await new Promise((resolve) => setTimeout(resolve, STRIKE_MS));
    striking = null;
    onchange(toggleTask(tasks, task.id, Date.now()));
  }

  function onDescriptionClick(event: MouseEvent) {
    const link = (event.target as HTMLElement).closest<HTMLAnchorElement>('a[data-external]');
    if (!link) return;
    event.preventDefault();
    openUrl(link.href).catch((e) => (error = toDeskboardError(e).userMessage));
  }
</script>

{#snippet row(task: Task)}
  <input
    type="checkbox"
    checked={task.done || striking === task.id}
    aria-label={task.done
      ? t('Rouvrir {name}', { name: task.title })
      : t('Terminer {name}', { name: task.title })}
    onchange={() => void check(task)}
  />
  <button
    type="button"
    class="task-title"
    title={task.title}
    data-card-anchor={task.id}
    aria-haspopup="dialog"
    aria-expanded={open === task.id}
    onclick={() => setOpen(open === task.id ? null : task.id)}
  >
    <span class="text">{task.title}</span>
    {#if task.description}
      <span class="has-description" aria-label={t('Avec une description')}>
        <Papicon name="text-bubble" size="0.625rem" />
      </span>
    {/if}
  </button>
  {#if task.ticket}
    {@const ticket = task.ticket}
    <button
      type="button"
      class="ticket"
      title={t('Ouvrir le ticket {key}', { key: ticket.key })}
      onclick={() => openTicket(ticket.url)}>{ticket.key}</button
    >
  {:else if sending === task.id}
    <span class="ticket pending" role="status">{t('Envoi…')}</span>
  {/if}
{/snippet}

<ul class="tasks">
  {#each ordered as task (task.id)}
    <li
      class="task"
      class:done={task.done}
      class:striking={striking === task.id}
      animate:flip={{ duration: MOVE_MS }}
      out:fly={{ y: -16, duration: MOVE_MS }}
    >
      {@render row(task)}
    </li>
  {/each}
  <li class="add-row">
    <button
      type="button"
      class="add-task"
      data-card-anchor="new"
      aria-haspopup="dialog"
      aria-expanded={open === 'new'}
      onclick={() => setOpen(open === 'new' ? null : 'new')}
    >
      <Papicon name="add" size="0.75rem" />
      {t('Ajouter une tâche')}
    </button>
  </li>
</ul>

<LazyPopover
  bind:open={cardOpen}
  anchor={open ? anchor(open) : null}
  contentClass="task-card"
  sideOffset={4}
  closeOnBlur={open !== 'new' && !editingCard}
>
  {#if open === 'new'}
    <div class="card" use:roomBelow={{ room, trigger: () => anchor('new') }}>
      <TaskComposer
        submitLabel={t('Ajouter')}
        ticketService={sendsTickets ? ticketService : 'none'}
        onsubmit={({ title, description, ticket }) => void add(title, description, ticket)}
        oncancel={() => setOpen(null)}
      />
    </div>
  {:else if openTask}
    {@const task = openTask}
    <div class="card" use:roomBelow={{ room, trigger: () => anchor(task.id) }}>
      {#if editingCard}
        <TaskComposer
          title={task.title}
          description={task.description}
          submitLabel={t('Enregistrer')}
          onsubmit={(patch) => {
            onchange(updateTask(tasks, task.id, patch));
            editingCard = false;
          }}
          oncancel={() => (editingCard = false)}
        />
      {:else}
        <h3 class="card-title">{task.title}</h3>
        {#if task.description}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="description" onclick={onDescriptionClick}>
            <!-- eslint-disable-next-line svelte/no-at-html-tags -- sanitised by DOMPurify in renderDescription -->
            {@html renderDescription?.(task.description) ?? ''}
          </div>
        {:else}
          <p class="empty">{t('Pas de description.')}</p>
        {/if}
        {#if task.ticket}
          {@const ticket = task.ticket}
          <button type="button" class="card-ticket" onclick={() => openTicket(ticket.url)}
            ><Papicon name="link" size="0.75rem" />
            {t('Ticket {key}', { key: ticket.key })}</button
          >
        {:else if sendsTickets}
          <button
            type="button"
            class="card-ticket"
            disabled={sending !== null}
            onclick={() => void sendTicket(task.id)}
            ><Papicon name="link" size="0.75rem" />
            {sending === task.id ? t('Envoi…') : t('Créer le ticket')}</button
          >
        {/if}
        <div class="card-actions">
          <button
            type="button"
            class="delete"
            onclick={() => {
              onchange(removeTask(tasks, task.id));
              setOpen(null);
            }}><Papicon name="trash" size="0.75rem" /> {t('Supprimer')}</button
          >
          <button type="button" onclick={() => (editingCard = true)}
            ><Papicon name="pen-alt" size="0.75rem" /> {t('Modifier')}</button
          >
        </div>
      {/if}
    </div>
  {/if}
</LazyPopover>
{#if error}
  <p class="error" role="alert" title={error}>{error}</p>
{/if}

<style>
  .tasks {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) / 2);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
  }

  .task {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }

  .task-title {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    padding: 0;
    font: inherit;
    color: var(--color-text);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }

  .task-title:hover .text {
    text-decoration: underline;
    text-decoration-color: var(--color-text-muted);
  }

  .text {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  /* The strike is a 1 px line drawn from left to right under the text's middle. */
  .text {
    background: linear-gradient(currentColor, currentColor) no-repeat 0 55% / 0 1px;
    transition:
      background-size var(--duration-strike) ease-in-out,
      color var(--duration-strike) ease-in-out;
  }

  .done .text,
  .striking .text {
    color: var(--color-text-muted);
    background-size: 100% 1px;
  }

  .has-description {
    display: inline-flex;
    flex: none;
    color: var(--color-text-muted);
  }

  .ticket {
    flex: none;
    padding: 0 var(--space-1);
    font: inherit;
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
    color: var(--color-text-muted);
    background: none;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .ticket:hover {
    color: var(--color-accent-strong);
    border-color: var(--color-accent-muted);
  }

  .ticket.pending {
    cursor: default;
    border-style: dashed;
  }

  .card-ticket {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    gap: var(--space-1);
    padding: 0;
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-accent-strong);
    background: none;
    border: 0;
    cursor: pointer;
  }

  .card-ticket:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .add-task {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0;
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
    background: none;
    border: 0;
    cursor: pointer;
  }

  .add-task:hover {
    color: var(--color-accent-strong);
  }

  :global(.task-card) {
    z-index: 50;
    width: 17rem;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2);
    color: var(--color-text);
    background: var(--color-menu);
    border-radius: var(--radius-md);
    box-shadow: var(--menu-shadow);
    animation: card-in var(--duration-fast) ease-out;
  }

  /* The composer brings its own card look. */
  .card:has(> :global(.composer)) {
    padding: 0;
    background: none;
    box-shadow: none;
  }

  .card-title {
    margin: 0;
    font-size: var(--text-base, var(--text-sm));
    font-weight: var(--weight-semibold);
    overflow-wrap: anywhere;
  }

  .description {
    max-height: 16rem;
    overflow-y: auto;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .description :global(p) {
    margin: 0 0 var(--space-1);
  }

  .description :global(img) {
    display: block;
    max-width: 100%;
    border-radius: var(--radius-sm);
  }

  .description :global(a) {
    color: var(--color-accent-strong);
  }

  .empty {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .card-actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  .card-actions button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--control-compact);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: none;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .card-actions .delete:hover {
    color: var(--color-danger);
    border-color: var(--color-danger);
  }

  .error {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--color-danger);
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(calc(-1 * var(--space-1)));
    }
  }
</style>
