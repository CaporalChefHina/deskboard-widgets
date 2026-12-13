<script lang="ts">
  import type { AppError } from '$lib/bindings/AppError';
  import type { CacheEntry } from '$lib/bindings/CacheEntry';
  import type { Widget } from '$lib/bindings/Widget';
  import { errorMessage } from '$lib/errors';
  import { t } from '$lib/i18n';
  import { refreshLinear } from '$lib/ipc/linear-data';
  import { percent } from '$lib/progress/summary';
  import { ageOf, totalsOf, widgetSegments, type Segment } from '$lib/progress/segments';

  let {
    widget,
    entry = null,
    error = null,
    palette = [],
    big = false,
    overall = false,
  }: {
    widget: Widget;
    entry?: CacheEntry | null;
    error?: AppError | null;
    palette?: string[];
    /** Small widgets: one big number and a global bar only. */
    big?: boolean;
    /** Under the title bar: one global bar on a single line (milestones have a module). */
    overall?: boolean;
  } = $props();

  let now = $state(Date.now());
  let refreshing = $state(false);

  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(timer);
  });

  const p = $derived(widget.progress);
  const segments: Segment[] = $derived(widgetSegments(p, entry, palette, t('Sans palier')));
  const totals = $derived(totalsOf(segments));
  const segmented = $derived(!big && !overall && p.display === 'milestones' && segments.length > 0);

  function age(fetchedAt: number): string {
    const { unit, value } = ageOf(fetchedAt, now);
    switch (unit) {
      case 'now':
        return t('mis à jour à l’instant');
      case 'minutes':
        return t('mis à jour il y a {n} min', { n: value });
      case 'hours':
        return t('mis à jour il y a {n} h', { n: value });
      case 'days':
        return t('mis à jour il y a {n} j', { n: value });
    }
  }

  function tooltip(s: Segment): string {
    const ratio = s.total === 0 ? 0 : s.done / s.total;
    return `${s.name} — ${s.done}/${s.total} (${percent(ratio)} %)`;
  }

  async function refresh() {
    if (!p.linearProjectId) return;
    refreshing = true;
    try {
      await refreshLinear(p.linearProjectId);
    } finally {
      refreshing = false;
    }
  }
</script>

<div
  class="progress"
  class:big
  class:overall
  style:--done={`${Math.round(Math.pow(totals.ratio, 2) * 100)}%`}
>
  <div class="line">
    {#if segmented}
      <div class="bar segmented" role="img" aria-label={t('Progression par palier')}>
        {#each segments as s (s.key)}
          <span
            class="segment"
            title={tooltip(s)}
            style:flex-grow={s.width}
            style:--segment-color={s.color}
          >
            <span class="fill" style:inline-size="{s.total ? (s.done / s.total) * 100 : 0}%"></span>
          </span>
        {/each}
      </div>
    {:else}
      <div
        class="bar"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={totals.total}
        aria-valuenow={totals.done}
        aria-label={t('Progression')}
      >
        <span class="global-fill" style:inline-size="{percent(totals.ratio)}%"></span>
      </div>
    {/if}
    <span class="percent">{percent(totals.ratio)} %</span>
    {#if !segmented && !big}
      <span class="count">{totals.done}/{totals.total}</span>
    {/if}
  </div>

  {#if segmented}
    <ul class="legend">
      {#each segments as s (s.key)}
        <li title={tooltip(s)} style:--segment-color={s.color}>
          <span class="dot" aria-hidden="true"></span>{s.name}
          <span class="count">{s.done}/{s.total}</span>
        </li>
      {/each}
    </ul>
  {:else if big}
    <span class="count">{totals.done}/{totals.total}</span>
  {/if}

  {#if p.source === 'linear'}
    <div class="meta">
      {#if error}
        <span class="error" title={error.detail ?? undefined}>{errorMessage(error.code)}</span>
      {:else if entry}
        <span class="age" title={age(entry.fetchedAt)}>{age(entry.fetchedAt)}</span>
      {/if}
      <button
        type="button"
        class="refresh"
        aria-label={t('Rafraîchir')}
        title={t('Rafraîchir')}
        disabled={refreshing}
        onclick={refresh}>↻</button
      >
    </div>
  {/if}
</div>

<style>
  .progress {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    font-variant-numeric: tabular-nums;
  }

  .overall {
    flex-direction: row;
    align-items: center;
    gap: var(--space-2);
  }

  .overall .line {
    flex: 1;
    min-width: 0;
  }

  .overall .age {
    display: none;
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .bar {
    display: flex;
    flex: 1;
    gap: var(--segment-gap);
    height: var(--bar-height);
    overflow: hidden;
    border-radius: var(--bar-height);
    background: var(--color-accent-soft);
  }

  .bar.segmented {
    background: none;
  }

  /* Accent at the start, green at the end: the closer to done, the greener (ratio²). */
  .progress {
    --progress-color: color-mix(in oklch, var(--color-accent), var(--color-success) var(--done));
  }

  .global-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--progress-color);
    transition:
      inline-size var(--duration-normal) ease-out,
      background var(--duration-normal) ease-out;
  }

  .segment {
    position: relative;
    flex-basis: 0;
    min-width: var(--segment-min);
    overflow: hidden;
    background: color-mix(in srgb, var(--segment-color) 30%, transparent);
  }

  .fill {
    display: block;
    height: 100%;
    background: var(--segment-color);
  }

  .percent {
    font-weight: var(--weight-semibold);
  }

  .overall .percent,
  .big .percent {
    color: var(--progress-color);
  }

  .big .line {
    flex-direction: column-reverse;
    align-items: stretch;
  }

  /* In a column, flex: 1 would size the height: keep the bar's own height. */
  .big .bar {
    flex: none;
  }

  .big .percent {
    font-family: var(--font-display);
    font-size: var(--text-display);
    line-height: var(--leading-tight);
  }

  .count,
  .age,
  .meta {
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-xs);
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }

  .dot {
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--segment-color);
  }

  .meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .error {
    min-width: 0;
    overflow: hidden;
    color: var(--color-danger);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .refresh {
    padding: 0 var(--space-1);
    font: inherit;
    color: var(--color-text-muted);
    background: none;
    border: 0;
    cursor: pointer;
  }

  .refresh:hover {
    color: var(--color-text);
  }

  .refresh:disabled {
    cursor: progress;
    opacity: 0.5;
  }
</style>
