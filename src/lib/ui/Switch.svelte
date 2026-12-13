<script lang="ts">
  /**
   * An on/off switch (`role="switch"`): a pill whose knob slides to the right and fills
   * with the accent colour when on. Named by `label`, or by a `<label for={id}>`.
   */
  let {
    id,
    checked,
    label,
    disabled = false,
    onchange,
  }: {
    id?: string;
    checked: boolean;
    label?: string;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  } = $props();
</script>

<button
  {id}
  type="button"
  role="switch"
  class="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={() => onchange(!checked)}
>
  <span class="knob" aria-hidden="true"></span>
</button>

<style>
  .switch {
    position: relative;
    flex: none;
    width: 2.125rem;
    height: 1.25rem;
    padding: 0;
    background: var(--color-border);
    border: none;
    border-radius: 999px;
    cursor: pointer;
    transition: background var(--duration-fast) ease-out;
  }

  .switch[aria-checked='true'] {
    background: var(--color-accent);
  }

  .switch:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .knob {
    position: absolute;
    top: 2px;
    left: 2px;
    width: calc(1.25rem - 4px);
    height: calc(1.25rem - 4px);
    background: white;
    border-radius: 50%;
    box-shadow: 0 1px 3px rgb(0 0 0 / 35%);
    transition: transform var(--duration-fast) ease-out;
  }

  .switch[aria-checked='true'] .knob {
    transform: translateX(0.875rem);
  }
</style>
