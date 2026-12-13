<script lang="ts">
  import { t } from '$lib/i18n';
  import { hexToHsv, hsvToHex, normalizeHex, type Hsv } from './color';

  /**
   * Picking any colour, in the app's own style (instead of Windows' colour dialog): a
   * saturation × brightness square, a hue slider and the hex code. Arrow keys move the
   * square's handle. `onchange` gets every colour on the way; `oncommit` the chosen one.
   */
  let {
    value,
    onchange,
    oncommit,
  }: {
    value: string;
    onchange?: (hex: string) => void;
    /** End of a drag, Enter in the hex field, or a step with the keyboard. */
    oncommit: (hex: string) => void;
  } = $props();

  // Follows `value` until the user moves something; then the field keeps its own state so
  // that a grey (no hue) does not snap the hue slider back to red.
  let hsv = $state<Hsv>(hexToHsv('#000000'));
  let hexText = $state('');
  let lastValue = '';
  $effect(() => {
    if (value !== lastValue) {
      lastValue = value;
      hsv = hexToHsv(value);
      hexText = normalizeHex(value) ?? value;
    }
  });
  const hex = $derived(hsvToHex(hsv));
  const hueColour = $derived(hsvToHex({ h: hsv.h, s: 1, v: 1 }));

  function set(next: Hsv, commit: boolean) {
    hsv = next;
    const out = hsvToHex(next);
    hexText = out;
    lastValue = out;
    onchange?.(out);
    if (commit) oncommit(out);
  }

  let square = $state<HTMLElement | null>(null);

  function fromPointer(event: PointerEvent, commit: boolean) {
    if (!square) return;
    const rect = square.getBoundingClientRect();
    const s = Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width));
    const v = 1 - Math.min(1, Math.max(0, (event.clientY - rect.top) / rect.height));
    set({ ...hsv, s, v }, commit);
  }

  function onSquareDown(event: PointerEvent) {
    if (event.button !== 0) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    fromPointer(event, false);
  }

  function onSquareMove(event: PointerEvent) {
    if ((event.currentTarget as HTMLElement).hasPointerCapture(event.pointerId)) {
      fromPointer(event, false);
    }
  }

  function onSquareKey(event: KeyboardEvent) {
    const step = event.shiftKey ? 0.1 : 0.02;
    const moves: Record<string, Partial<Hsv>> = {
      ArrowLeft: { s: Math.max(0, hsv.s - step) },
      ArrowRight: { s: Math.min(1, hsv.s + step) },
      ArrowUp: { v: Math.min(1, hsv.v + step) },
      ArrowDown: { v: Math.max(0, hsv.v - step) },
    };
    const move = moves[event.key];
    if (!move) return;
    event.preventDefault();
    set({ ...hsv, ...move }, true);
  }

  function onHexCommit() {
    const normal = normalizeHex(hexText);
    if (normal) set(hexToHsv(normal), true);
    else hexText = hex;
  }
</script>

<div class="field">
  <div
    class="square"
    role="slider"
    tabindex="0"
    aria-label={t('Saturation et luminosité')}
    aria-valuetext={hex}
    aria-valuenow={Math.round(hsv.s * 100)}
    style:--hue={hueColour}
    bind:this={square}
    onpointerdown={onSquareDown}
    onpointermove={onSquareMove}
    onpointerup={(e) => fromPointer(e, true)}
    onkeydown={onSquareKey}
  >
    <span class="handle" style:left="{hsv.s * 100}%" style:top="{(1 - hsv.v) * 100}%"></span>
  </div>
  <input
    class="hue"
    type="range"
    min="0"
    max="359"
    aria-label={t('Teinte')}
    value={Math.round(hsv.h)}
    oninput={(e) => set({ ...hsv, h: Number(e.currentTarget.value) }, false)}
    onchange={(e) => set({ ...hsv, h: Number(e.currentTarget.value) }, true)}
  />
  <div class="row">
    <span class="preview" style:background={hex} aria-hidden="true"></span>
    <input
      class="hex"
      type="text"
      spellcheck="false"
      aria-label={t('Code de la couleur')}
      bind:value={hexText}
      onkeydown={(e) => {
        if (e.key === 'Enter') {
          e.preventDefault();
          onHexCommit();
        }
      }}
      onblur={onHexCommit}
    />
  </div>
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  /* Hue on the right, white on the left, black at the bottom. */
  .square {
    position: relative;
    height: 7rem;
    border-radius: var(--radius-sm);
    background:
      linear-gradient(to top, black, transparent), linear-gradient(to right, white, var(--hue));
    cursor: crosshair;
    touch-action: none;
  }

  .handle {
    position: absolute;
    width: var(--space-3);
    height: var(--space-3);
    border: var(--focus-ring-width) solid white;
    border-radius: 50%;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 40%);
    transform: translate(-50%, -50%);
    pointer-events: none;
  }

  .hue {
    width: 100%;
    height: var(--space-3);
    margin: 0;
    appearance: none;
    border-radius: var(--space-3);
    background: var(--hue-spectrum);
    cursor: pointer;
  }

  .hue::-webkit-slider-thumb {
    width: var(--space-3);
    height: var(--space-3);
    appearance: none;
    border: var(--focus-ring-width) solid white;
    border-radius: 50%;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 40%);
    background: transparent;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .preview {
    flex: none;
    width: var(--control-compact);
    height: var(--control-compact);
    border-radius: var(--radius-sm);
    box-shadow: inset 0 0 0 1px var(--color-border);
  }

  .hex {
    flex: 1;
    min-width: 0;
    min-height: var(--control-compact);
    padding: 0 var(--space-2);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }
</style>
