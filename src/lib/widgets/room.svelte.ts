import { getContext, setContext } from 'svelte';

/**
 * Room a popover needs inside a widget window. A folded widget is only as large as its
 * grid slot, so a menu opening in it would be cut: it asks for room here and the widget
 * unfolds (and widens) until the menu fits. Logical pixels from the window's top-left.
 */
export class Room {
  width = $state(0);
  height = $state(0);

  ask(width: number, height: number) {
    this.width = Math.ceil(width);
    this.height = Math.ceil(height);
  }

  release() {
    this.width = 0;
    this.height = 0;
  }

  get asked(): boolean {
    return this.width > 0 || this.height > 0;
  }
}

const KEY = Symbol('room');

export function provideRoom(): Room {
  return setContext(KEY, new Room());
}

/** The widget's room, or `null` outside a widget window (previews, tests). */
export function useRoom(): Room | null {
  return getContext<Room | undefined>(KEY) ?? null;
}

/**
 * Svelte action for the body of a menu that opens below `trigger()`: asks the room
 * for it, measured from the trigger and the menu's own size (the menu may not be placed
 * yet), again whenever the menu changes size.
 */
export function roomBelow(
  node: HTMLElement,
  options: { room: Room | null; trigger: () => HTMLElement | null; offset?: number },
) {
  // The action sits on the menu's body: measure the whole menu, padding included.
  const menu = node.parentElement ?? node;
  const measure = () => {
    const anchor = options.trigger();
    if (!anchor || !options.room) return;
    const rect = anchor.getBoundingClientRect();
    const offset = options.offset ?? 6;
    options.room.ask(
      rect.left + menu.offsetWidth + 8,
      rect.bottom + offset + menu.offsetHeight + 8,
    );
  };
  measure();
  const observer = new ResizeObserver(measure);
  observer.observe(menu);
  return { destroy: () => observer.disconnect() };
}
