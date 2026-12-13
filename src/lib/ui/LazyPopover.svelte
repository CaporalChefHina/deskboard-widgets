<script lang="ts">
  import type { Component, ComponentProps, Snippet } from 'svelte';
  import type PopoverLayerType from './PopoverLayer.svelte';

  /**
   * A menu opened from a plain button (`anchor`): its machinery (bits-ui: focus, outside
   * clicks, Escape, placement) is loaded the first time it opens, not with every widget.
   */
  let {
    open = $bindable(),
    anchor,
    contentClass,
    side,
    align,
    sideOffset,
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
    /** Close when the window loses the focus (a click elsewhere on the screen). */
    closeOnBlur?: boolean;
    children: Snippet;
  } = $props();

  let Layer = $state<Component<ComponentProps<typeof PopoverLayerType>> | null>(null);

  $effect(() => {
    if (open && !Layer) {
      void import('./PopoverLayer.svelte').then(
        (m) => (Layer = m.default as typeof PopoverLayerType as never),
      );
    }
  });
</script>

{#if Layer}
  <Layer bind:open {anchor} {contentClass} {side} {align} {sideOffset} {style} {closeOnBlur}>
    {@render children()}
  </Layer>
{/if}
