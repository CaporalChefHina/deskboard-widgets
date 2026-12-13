<script lang="ts">
  import { Popover } from 'bits-ui';
  import type { Snippet } from 'svelte';

  /**
   * The bits-ui popover behind `LazyPopover`: in its own module so that bits-ui and
   * floating-ui load only when a menu first opens. Anchored to a plain button.
   */
  let {
    open = $bindable(),
    anchor,
    contentClass,
    side = 'bottom',
    align = 'start',
    sideOffset = 4,
    style,
    closeOnBlur = true,
    children,
  }: {
    open: boolean;
    anchor: HTMLElement | null;
    contentClass: string;
    side?: 'top' | 'bottom' | 'left' | 'right';
    align?: 'start' | 'center' | 'end';
    sideOffset?: number;
    style?: string;
    closeOnBlur?: boolean;
    children: Snippet;
  } = $props();

  /** Closed with the keyboard (Escape): the focus goes back to the anchor, ring and all. */
  let byKey = false;
</script>

<!-- A click outside the window (desktop, another window or widget) only blurs it. -->
<svelte:window
  onblur={() => {
    if (closeOnBlur) open = false;
  }}
/>

<Popover.Root bind:open>
  <Popover.Portal>
    <Popover.Content
      class={contentClass}
      customAnchor={anchor}
      {side}
      {align}
      {sideOffset}
      {style}
      avoidCollisions={false}
      onEscapeKeydown={() => (byKey = true)}
      onInteractOutside={(event) => {
        // The anchor toggles the menu itself: a press on it is not « outside ».
        if (anchor?.contains(event.target as Node)) event.preventDefault();
      }}
      onCloseAutoFocus={(event) => {
        event.preventDefault();
        // Closed by a click: no focus ring left on the button that opened it.
        if (byKey) anchor?.focus();
        else if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
        byKey = false;
      }}
    >
      {@render children()}
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>
