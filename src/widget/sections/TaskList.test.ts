import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import type { Task } from '$lib/bindings/Task';
import { task } from '$lib/testing/fixtures';
import TaskList from './TaskList.svelte';

// The card asks the widget for room (`roomBelow`), measured with a ResizeObserver.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

// The card's popover (bits-ui) and the description renderer load on demand. Cold, under
// the load of the whole suite, that took the first test past its 5 s: load them once here.
beforeAll(async () => {
  await Promise.all([import('$lib/ui/PopoverLayer.svelte'), import('$lib/tasks/description')]);
}, 30_000);

afterEach(() => cleanup());

async function addTask(title: string, { ticket = true } = {}) {
  await fireEvent.click(screen.getByRole('button', { name: /Ajouter une tâche/ }));
  const field = await screen.findByLabelText('Titre de la tâche', {}, { timeout: 5000 });
  await fireEvent.input(field, { target: { value: title } });
  if (!ticket) await fireEvent.click(screen.getByRole('switch', { name: /Créer un ticket/ }));
  await fireEvent.submit(field.closest('form')!);
}

describe('TaskList tickets', () => {
  it('sends a new task as a ticket once it is saved', async () => {
    const order: string[] = [];
    let saved: Task[] = [];
    const onchange = vi.fn(async (tasks: Task[]) => {
      saved = tasks;
      order.push('saved');
    });
    const onticket = vi.fn(async (id: string) => {
      order.push(`ticket ${id}`);
    });
    render(TaskList, { tasks: [], sendsTickets: true, onchange, onticket });
    await addTask('Fix it');
    await vi.waitFor(() => expect(onticket).toHaveBeenCalled());
    expect(order).toEqual(['saved', `ticket ${saved[0]!.id}`]);
  });

  it('creates no ticket for a task whose switch was turned off', async () => {
    const onchange = vi.fn(async () => undefined);
    const onticket = vi.fn(async () => undefined);
    render(TaskList, {
      tasks: [],
      sendsTickets: true,
      ticketService: 'github',
      onchange,
      onticket,
    });
    await fireEvent.click(screen.getByRole('button', { name: /Ajouter une tâche/ }));
    const toggle = await screen.findByRole('switch', { name: 'Créer un ticket GitHub' });
    expect(toggle.getAttribute('aria-checked')).toBe('true');
    await fireEvent.click(toggle);
    const field = screen.getByLabelText('Titre de la tâche');
    await fireEvent.input(field, { target: { value: 'Local only' } });
    await fireEvent.submit(field.closest('form')!);
    await vi.waitFor(() => expect(onchange).toHaveBeenCalled());
    await new Promise((resolve) => setTimeout(resolve));
    expect(onticket).not.toHaveBeenCalled();
  });

  it('creates no ticket when the category sends none', async () => {
    const onticket = vi.fn(async () => undefined);
    render(TaskList, { tasks: [], onchange: vi.fn(), onticket });
    await fireEvent.click(screen.getByRole('button', { name: /Ajouter une tâche/ }));
    await screen.findByLabelText('Titre de la tâche');
    expect(screen.queryByRole('switch')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await addTask('Fix it');
    await new Promise((resolve) => setTimeout(resolve));
    expect(onticket).not.toHaveBeenCalled();
  });

  it('shows the ticket key of a task', () => {
    render(TaskList, {
      tasks: [task('Fix it', { ticket: { key: 'ENG-12', url: 'https://linear.app/x' } })],
      onchange: vi.fn(),
    });
    expect(screen.getByRole('button', { name: 'ENG-12' })).toBeTruthy();
  });

  it('says why a ticket could not be created', async () => {
    const onticket = vi.fn(async () => {
      throw { code: 'githubTokenMissing', detail: null };
    });
    render(TaskList, { tasks: [], sendsTickets: true, onchange: vi.fn(), onticket });
    await addTask('Fix it');
    expect((await screen.findByRole('alert')).textContent).toContain('Aucun jeton GitHub');
  });
});
