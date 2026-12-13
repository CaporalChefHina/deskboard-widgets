<script lang="ts" module>
  export type SelectItem<V extends string> = { value: V; label: string; lang?: string };
</script>

<script lang="ts" generics="T extends string">
  import { Select } from 'bits-ui';
  import Papicon from '$lib/icons/Papicon.svelte';

  /**
   * A drop-down list in the app's style (bits-ui: keyboard, typeahead, focus handled).
   * Labelled by a `<label for={id}>` like a native select.
   */
  let {
    id,
    value,
    items,
    placeholder = '',
    label,
    onchange,
  }: {
    id?: string;
    /** Accessible name when no `<label for={id}>` names it. */
    label?: string;
    value: T;
    items: readonly SelectItem<T>[];
    placeholder?: string;
    onchange: (value: T) => void;
  } = $props();

  const selected = $derived(items.find((i) => i.value === value));
  let open = $state(false);
</script>

<!-- A click outside the window (desktop, another window or widget) only blurs it. -->
<svelte:window onblur={() => (open = false)} />

<Select.Root
  type="single"
  bind:open
  {value}
  items={items.map((i) => ({ value: i.value, label: i.label }))}
  onValueChange={(v) => {
    if (v !== value) onchange(v as T);
  }}
>
  <Select.Trigger {id} class="select-trigger" aria-label={label}>
    <span
      class="value"
      class:placeholder={!selected}
      lang={selected?.lang}
      title={selected?.label ?? placeholder}>{selected?.label ?? placeholder}</span
    >
    <Papicon name="chevron-down" size="0.75rem" />
  </Select.Trigger>
  <Select.Portal>
    <Select.Content class="select-content" sideOffset={4} collisionPadding={4}>
      <Select.Viewport>
        {#each items as item (item.value)}
          <Select.Item value={item.value} label={item.label} class="select-item">
            {#snippet children({ selected: isSelected })}
              <span lang={item.lang}>{item.label}</span>
              {#if isSelected}<Papicon name="check" size="0.75rem" />{/if}
            {/snippet}
          </Select.Item>
        {/each}
      </Select.Viewport>
    </Select.Content>
  </Select.Portal>
</Select.Root>

<style>
  :global(.select-trigger) {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-width: 0;
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  :global(.select-trigger:hover) {
    border-color: var(--color-accent-muted, var(--color-border));
  }

  :global(.select-trigger[data-state='open']) {
    border-color: var(--color-accent);
  }

  .value {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .placeholder {
    color: var(--color-text-muted);
  }

  :global(.select-content) {
    z-index: 50;
    min-width: var(--bits-select-anchor-width);
    max-height: var(--bits-select-content-available-height);
    padding: var(--space-1);
    overflow-y: auto;
    background: var(--color-menu);
    border-radius: var(--radius-md);
    box-shadow: var(--menu-shadow);
    animation: menu-in var(--duration-fast) ease-out;
  }

  :global(.select-item) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font-size: var(--text-sm);
    color: var(--color-text);
    border-radius: var(--radius-sm);
    cursor: pointer;
    user-select: none;
  }

  :global(.select-item[data-highlighted]) {
    background: var(--color-menu-item-hover);
  }

  @keyframes -global-menu-in {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
  }
</style>
