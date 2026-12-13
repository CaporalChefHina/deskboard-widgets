<script lang="ts">
  import { percent } from '$lib/progress/summary';
  import type { Segment } from '$lib/progress/segments';

  /** One progress line per milestone (Linear) or segment (manual): the "Progressions" module. */
  let { segments }: { segments: readonly Segment[] } = $props();

  function ratio(s: Segment): number {
    return s.total === 0 ? 0 : s.done / s.total;
  }
</script>

<ul class="milestones">
  {#each segments as s (s.key)}
    {@const label = `${s.name} — ${s.done}/${s.total} (${percent(ratio(s))} %)`}
    <li style:--segment-color={s.color} title={label}>
      <span class="name">{s.name}</span>
      <span class="count">{s.done}/{s.total}</span>
      <span
        class="bar"
        role="progressbar"
        aria-label={s.name}
        aria-valuemin={0}
        aria-valuemax={s.total}
        aria-valuenow={s.done}
      >
        <span class="fill" style:inline-size="{percent(ratio(s))}%"></span>
      </span>
    </li>
  {/each}
</ul>

<style>
  .milestones {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 2px var(--space-2);
  }

  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .count {
    color: var(--color-text-muted);
  }

  .bar {
    grid-column: 1 / -1;
    display: block;
    height: var(--bar-height);
    overflow: hidden;
    border-radius: var(--bar-height);
    background: color-mix(in srgb, var(--segment-color) 25%, transparent);
  }

  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--segment-color);
  }
</style>
