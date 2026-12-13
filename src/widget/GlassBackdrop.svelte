<script lang="ts">
  import type { Fit } from '$lib/bindings/Fit';
  import type { WallpaperInfo } from '$lib/bindings/WallpaperInfo';
  import { displacementPixels } from '$lib/glass/map';
  import { onWindowMoved, wallpaperInfo } from '$lib/ipc/wallpaper';

  /**
   * Liquid glass behind a widget. The window cannot see the desktop, so this draws the
   * wallpaper itself, exactly where the widget sits on its screen, and bends it like a
   * convex lens towards the edges (an SVG displacement map made for the widget's size),
   * slightly blurred and saturated. Without a wallpaper image nothing is drawn and the
   * native acrylic shows instead.
   */
  let { onavailable }: { onavailable?: (available: boolean) => void } = $props();

  /** Strongest shift at the rim, in CSS pixels. */
  const MAX_SHIFT = 22;
  /** How far in from the edge the glass bends. */
  const BEZEL = 26;
  /** Matches `--widget-radius`. */
  const RADIUS = 12;
  /** The wallpaper is read again this often (slideshows, a new wallpaper). */
  const REFRESH_MS = 60_000;

  const uid = $props.id();
  const filterId = `liquid-glass-${uid}`;
  let info = $state<WallpaperInfo | null>(null);
  /** The window's top-left corner, physical pixels: follows every move. */
  let position = $state<{ x: number; y: number } | null>(null);
  let size = $state({ width: 0, height: 0 });
  let map = $state<{ url: string; width: number; height: number } | null>(null);

  const ratio = typeof window !== 'undefined' ? window.devicePixelRatio || 1 : 1;
  /** The screen (or every screen, for Span) the wallpaper covers, relative to the window. */
  const layer = $derived.by(() => {
    if (!info?.url || !position) return null;
    const area = info.fit === 'span' ? info.desktop : info.monitor;
    return {
      left: (area.x - position.x) / ratio,
      top: (area.y - position.y) / ratio,
      width: area.width / ratio,
      height: area.height / ratio,
    };
  });

  const BACKGROUND: Record<Fit, string> = {
    fill: 'center / cover no-repeat',
    span: 'center / cover no-repeat',
    fit: 'center / contain no-repeat',
    stretch: '0 0 / 100% 100% no-repeat',
    center: 'center / auto no-repeat',
    tile: '0 0 / auto repeat',
  };

  async function load() {
    const next = await wallpaperInfo().catch(() => null);
    info = next;
    if (next) position = { x: next.window.x, y: next.window.y };
    onavailable?.(Boolean(next?.url));
  }

  $effect(() => {
    void load();
    const timer = setInterval(() => void load(), REFRESH_MS);
    let stop: (() => void) | undefined;
    let settle: ReturnType<typeof setTimeout> | undefined;
    void onWindowMoved((p) => {
      position = p;
      // Once the window stops, check which screen it is on now.
      clearTimeout(settle);
      settle = setTimeout(() => void load(), 400);
    })
      .then((unlisten) => (stop = unlisten))
      .catch(() => undefined);
    return () => {
      clearInterval(timer);
      clearTimeout(settle);
      stop?.();
    };
  });

  /** The map is drawn for the pane's size, once it has settled (unfolding resizes it). */
  $effect(() => {
    const { width, height } = size;
    if (width < 1 || height < 1) return;
    const timer = setTimeout(() => {
      const w = Math.round(width);
      const h = Math.round(height);
      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const context = canvas.getContext('2d');
      if (!context) return;
      const pixels = displacementPixels({ width: w, height: h, radius: RADIUS, bezel: BEZEL });
      const image = context.createImageData(w, h);
      image.data.set(pixels);
      context.putImageData(image, 0, 0);
      map = { url: canvas.toDataURL('image/png'), width: w, height: h };
    }, 80);
    return () => clearTimeout(timer);
  });
</script>

{#if layer && info?.url}
  <svg class="defs" aria-hidden="true" color-interpolation-filters="sRGB">
    <filter id={filterId} x="0" y="0" width="100%" height="100%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="1.2" result="soft" />
      {#if map}
        <feImage
          href={map.url}
          x="0"
          y="0"
          width={size.width}
          height={size.height}
          preserveAspectRatio="none"
          result="lens"
        />
        <feDisplacementMap
          in="soft"
          in2="lens"
          scale={MAX_SHIFT * 2}
          xChannelSelector="R"
          yChannelSelector="G"
          result="bent"
        />
      {/if}
      <feColorMatrix type="saturate" values="1.45" />
    </filter>
  </svg>
  <div
    class="glass-backdrop"
    aria-hidden="true"
    bind:clientWidth={size.width}
    bind:clientHeight={size.height}
    style:filter="url(#{filterId}) brightness(1.06)"
  >
    <div
      class="wallpaper"
      style:left="{layer.left}px"
      style:top="{layer.top}px"
      style:width="{layer.width}px"
      style:height="{layer.height}px"
      style:background="{info.color} url('{info.url}') {BACKGROUND[info.fit]}"
    ></div>
  </div>
{/if}

<style>
  .defs {
    position: absolute;
    width: 0;
    height: 0;
  }

  /* Exactly the widget's rounded pane, behind it. */
  .glass-backdrop {
    position: fixed;
    inset: 0;
    z-index: 0;
    overflow: hidden;
    border-radius: var(--widget-radius);
    pointer-events: none;
  }

  .wallpaper {
    position: absolute;
  }
</style>
