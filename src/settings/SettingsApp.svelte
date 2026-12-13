<script lang="ts">
  import Select from '$lib/ui/Select.svelte';
  import { onMount } from 'svelte';
  import type { AppError } from '$lib/bindings/AppError';
  import type { Config } from '$lib/bindings/Config';
  import type { Language } from '$lib/bindings/Language';
  import type { Settings } from '$lib/bindings/Settings';
  import type { GlassMode } from '$lib/bindings/GlassMode';
  import type { Theme } from '$lib/bindings/Theme';
  import {
    MAX_CELL,
    MAX_LINEAR_REFRESH_MINUTES,
    MIN_CELL,
    MIN_LINEAR_REFRESH_MINUTES,
  } from '$lib/config/limits';
  import { errorMessage, toDeskboardError } from '$lib/errors';
  import { setLanguage, t } from '$lib/i18n';
  import { plainText } from '$lib/markdown/inline';
  import { deleteWidget, duplicateWidget, createWidget, updateSettings } from '$lib/ipc/config';
  import { onConfigChanged } from '$lib/ipc/events';
  import GithubToken from './GithubToken.svelte';
  import ClaudeMcp from './ClaudeMcp.svelte';
  import LinearKey from './LinearKey.svelte';
  import Papicon from '$lib/icons/Papicon.svelte';
  import type { PapiconName } from '$lib/icons/papicons';
  import Switch from '$lib/ui/Switch.svelte';

  let { initialConfig, notice = null }: { initialConfig: Config | null; notice?: AppError | null } =
    $props();

  let config = $state<Config | null>(null);
  const current = $derived(config ?? initialConfig);
  let error = $state<string | null>(null);
  let confirmingDelete = $state<string | null>(null);

  type Tab = 'general' | 'widgets' | 'linear' | 'tickets' | 'claude';
  const TABS: readonly { id: Tab; icon: PapiconName }[] = [
    { id: 'general', icon: 'gears' },
    { id: 'widgets', icon: 'grid' },
    { id: 'linear', icon: 'pie' },
    { id: 'tickets', icon: 'link' },
    { id: 'claude', icon: 'sparkles' },
  ];

  function tabName(tab: Tab): string {
    switch (tab) {
      case 'general':
        return t('Général');
      case 'widgets':
        return t('Widgets');
      case 'linear':
        return 'Linear';
      case 'tickets':
        return t('Tickets');
      case 'claude':
        return 'Claude';
    }
  }

  /** One section at a time. Without any widget, the window opens on the widgets. */
  // svelte-ignore state_referenced_locally
  let tab = $state<Tab>(
    initialConfig && initialConfig.widgets.length === 0 ? 'widgets' : 'general',
  );

  /** Up and Down move between sections, like a list (the tabs are vertical). */
  function onTabKey(event: KeyboardEvent) {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    const edge = event.key === 'Home' ? 0 : event.key === 'End' ? TABS.length - 1 : -1;
    if (!step && edge < 0) return;
    event.preventDefault();
    const index = TABS.findIndex((x) => x.id === tab);
    const next = edge >= 0 ? edge : (index + step + TABS.length) % TABS.length;
    tab = TABS[next]!.id;
    document.getElementById(`tab-${tab}`)?.focus();
  }

  /** Language names are shown in their own language, as is customary. */
  const LANGUAGE_NAMES: Record<Language, string> = { fr: 'Français', en: 'English' };

  function apply(next: Config) {
    config = next;
    setLanguage(next.settings.language);
    document.documentElement.dataset.theme = next.settings.theme;
  }

  async function run(action: () => Promise<Config>) {
    error = null;
    try {
      apply(await action());
    } catch (e) {
      error = toDeskboardError(e).userMessage;
    }
  }

  function patchSettings(patch: Partial<Settings>) {
    if (!current) return;
    const settings = { ...current.settings, ...patch };
    void run(() => updateSettings(settings));
  }

  function onRefreshChange(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const value = Math.round(Number(input.value));
    if (!Number.isFinite(value)) return;
    const clamped = Math.min(
      Math.max(value, MIN_LINEAR_REFRESH_MINUTES),
      MAX_LINEAR_REFRESH_MINUTES,
    );
    input.value = String(clamped);
    patchSettings({ linearRefreshMinutes: clamped });
  }

  function onCellChange(event: Event, axis: 'cellWidth' | 'cellHeight') {
    if (!current) return;
    const value = Math.round(Number((event.currentTarget as HTMLInputElement).value));
    if (!Number.isFinite(value)) return;
    patchSettings({ grid: { ...current.settings.grid, [axis]: value } });
  }

  function onGridModeChange(mode: string) {
    if (!current) return;
    const auto = mode === 'auto';
    patchSettings({ grid: { ...current.settings.grid, auto } });
  }

  onMount(() => {
    const unlisten = onConfigChanged(apply);
    return () => {
      void unlisten.then((stop) => stop());
    };
  });
</script>

<div class="settings">
  <nav class="sidebar" aria-label={t('Paramètres')}>
    <h1>{t('Paramètres')}</h1>
    <div class="tabs" role="tablist" aria-orientation="vertical" tabindex="-1">
      {#each TABS as item (item.id)}
        <button
          id="tab-{item.id}"
          type="button"
          role="tab"
          class="tab"
          aria-selected={tab === item.id}
          aria-controls="panel"
          tabindex={tab === item.id ? 0 : -1}
          onclick={() => (tab = item.id)}
          onkeydown={onTabKey}
        >
          <span class="tab-icon"><Papicon name={item.icon} size="0.875rem" /></span>
          {tabName(item.id)}
        </button>
      {/each}
    </div>
  </nav>

  <main class="panel">
    <div id="panel" class="panel-body" role="tabpanel" aria-labelledby="tab-{tab}" tabindex="-1">
      <h2>{tabName(tab)}</h2>

      {#if notice}
        <p class="banner" role="status" title={notice.detail ?? undefined}>
          {errorMessage(notice.code)}
        </p>
      {/if}
      {#if error}
        <p class="banner error" role="alert">{error}</p>
      {/if}

      {#if current}
        {#if tab === 'general'}
          <section class="group" aria-label={t('Apparence')}>
            <div class="field">
              <label for="theme">{t('Thème')}</label>
              <Select
                id="theme"
                value={current.settings.theme}
                items={[
                  { value: 'dark', label: t('Sombre') },
                  { value: 'light', label: t('Clair') },
                ]}
                onchange={(theme: Theme) => patchSettings({ theme })}
              />
            </div>
            <div class="field">
              <label for="language">{t('Langue')}</label>
              <Select
                id="language"
                value={current.settings.language}
                items={Object.entries(LANGUAGE_NAMES).map(([code, name]) => ({
                  value: code as Language,
                  label: name,
                  lang: code,
                }))}
                onchange={(language: Language) => patchSettings({ language })}
              />
            </div>
          </section>

          <section class="group" aria-label={t('Verre')}>
            <div class="field">
              <label for="vibrancy">{t('Effet verre derrière les widgets (Windows 11)')}</label>
              <span class="end">
                <Switch
                  id="vibrancy"
                  checked={current.settings.vibrancy}
                  onchange={(vibrancy) => patchSettings({ vibrancy })}
                />
              </span>
            </div>
            {#if current.settings.vibrancy}
              <div class="field">
                <label for="glass">{t('Verre')}</label>
                <Select
                  id="glass"
                  value={current.settings.glass}
                  items={[
                    { value: 'blur', label: t('Flou (suit un fond animé)') },
                    { value: 'clear', label: t('Net, sans flou (suit un fond animé)') },
                    { value: 'wallpaper', label: t('Fond d’écran réfracté (image fixe)') },
                  ]}
                  onchange={(glass: GlassMode) => patchSettings({ glass })}
                />
              </div>
            {/if}
          </section>
        {:else if tab === 'widgets'}
          <section class="group" aria-label={t('Widgets')}>
            <div class="group-head">
              <span class="count"
                >{current.widgets.length === 1
                  ? t('1 widget')
                  : t('{count} widgets', { count: current.widgets.length })}</span
              >
              <button type="button" class="primary" onclick={() => run(createWidget)}
                >{t('Nouveau widget')}</button
              >
            </div>
            {#if current.widgets.length === 0}
              <p class="empty">{t('Aucun widget. Crée le premier avec « Nouveau widget ».')}</p>
            {:else}
              <ul class="widgets">
                {#each current.widgets as widget (widget.id)}
                  <li class="widget-row">
                    <span class="swatch" style:background={widget.accent} aria-hidden="true"></span>
                    <span class="widget-name" title={plainText(widget.name)}
                      >{plainText(widget.name)}</span
                    >
                    {#if confirmingDelete === widget.id}
                      <span class="confirm" role="group" aria-label={t('Confirmer la suppression')}>
                        <button
                          type="button"
                          class="danger"
                          onclick={() => {
                            confirmingDelete = null;
                            void run(() => deleteWidget(widget.id));
                          }}>{t('Supprimer')}</button
                        >
                        <button type="button" onclick={() => (confirmingDelete = null)}
                          >{t('Annuler')}</button
                        >
                      </span>
                    {:else}
                      <button type="button" onclick={() => run(() => duplicateWidget(widget.id))}
                        >{t('Dupliquer')}</button
                      >
                      <button type="button" onclick={() => (confirmingDelete = widget.id)}
                        >{t('Supprimer…')}</button
                      >
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}
          </section>

          <section class="group" aria-label={t('Grille')}>
            <div class="field">
              <label for="grid-auto">{t('Taille des cellules')}</label>
              <Select
                id="grid-auto"
                value={current.settings.grid.auto ? 'auto' : 'manual'}
                items={[
                  { value: 'auto', label: t('Icônes du bureau (automatique)') },
                  { value: 'manual', label: t('Manuelle') },
                ]}
                onchange={onGridModeChange}
              />
            </div>
            {#if !current.settings.grid.auto}
              <div class="field">
                <label for="cell-width">{t('Largeur d’une cellule (px)')}</label>
                <input
                  id="cell-width"
                  type="number"
                  min={MIN_CELL}
                  max={MAX_CELL}
                  value={current.settings.grid.cellWidth}
                  onchange={(e) => onCellChange(e, 'cellWidth')}
                />
              </div>
              <div class="field">
                <label for="cell-height">{t('Hauteur d’une cellule (px)')}</label>
                <input
                  id="cell-height"
                  type="number"
                  min={MIN_CELL}
                  max={MAX_CELL}
                  value={current.settings.grid.cellHeight}
                  onchange={(e) => onCellChange(e, 'cellHeight')}
                />
              </div>
            {/if}
          </section>
          <p class="hint">
            {t('Pour modifier un widget, ouvre son cadenas sur le bureau puis son crayon.')}
          </p>
        {:else if tab === 'linear'}
          <section class="group" aria-label="Linear">
            <LinearKey />
            <div class="field">
              <label for="refresh">{t('Rafraîchissement (minutes)')}</label>
              <input
                id="refresh"
                type="number"
                inputmode="numeric"
                min={MIN_LINEAR_REFRESH_MINUTES}
                max={MAX_LINEAR_REFRESH_MINUTES}
                step="1"
                value={current.settings.linearRefreshMinutes}
                onchange={onRefreshChange}
              />
            </div>
          </section>
        {:else if tab === 'tickets'}
          <section class="group" aria-label={t('Tickets créés depuis les tâches')}>
            <GithubToken />
            <div class="field">
              <label for="ticket-prefix">{t('Préfixe du titre')}</label>
              <input
                id="ticket-prefix"
                type="text"
                spellcheck="false"
                value={current.settings.ticketPrefix}
                onchange={(e) => patchSettings({ ticketPrefix: e.currentTarget.value.trim() })}
              />
            </div>
          </section>
          <p class="hint">
            {t('Choisis où va chaque catégorie de tâches avec son engrenage, en mode édition.')}
          </p>
        {:else}
          <section class="group" aria-label="Claude (MCP)">
            <ClaudeMcp />
          </section>
        {/if}
      {/if}
    </div>
  </main>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 11.5rem minmax(0, 1fr);
    height: 100vh;
  }

  .sidebar {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5) var(--space-2) var(--space-3);
    background: var(--color-surface-raised);
    border-right: var(--border-width) solid var(--color-border);
  }

  h1 {
    padding: 0 var(--space-2);
    font-size: var(--text-lg);
  }

  .tabs {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    color: var(--color-text);
    text-align: left;
    background: none;
    border: none;
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  .tab:hover {
    background: var(--color-menu-item-hover);
  }

  .tab[aria-selected='true'] {
    background: var(--color-accent-soft, color-mix(in srgb, var(--color-accent) 18%, transparent));
  }

  .tab-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 1.5rem;
    height: 1.5rem;
    color: white;
    background: var(--color-accent);
    border-radius: var(--radius-sm);
  }

  .panel {
    min-width: 0;
    padding: var(--space-5) var(--space-5) var(--space-6);
    overflow-y: auto;
  }

  .panel-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    max-width: var(--page-max-width);
    outline: none;
  }

  h2 {
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }

  /* A card of settings, one per line, separated by thin rules. */
  .group {
    display: flex;
    flex-direction: column;
    padding: 0 var(--space-3);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
  }

  .group > :global(*) {
    padding: var(--space-3) 0;
  }

  .group > :global(* + *) {
    border-top: var(--border-width) solid var(--color-border);
  }

  .field {
    display: grid;
    grid-template-columns: minmax(var(--field-label-min), 1fr) minmax(0, var(--field-control-max));
    align-items: center;
    gap: var(--space-3);
  }

  .end {
    display: flex;
    justify-content: flex-end;
  }

  .group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .count {
    color: var(--color-text-muted);
  }

  input,
  button:not(.tab) {
    min-height: var(--control-height);
    padding: 0 var(--space-2);
    font: inherit;
    color: var(--color-text);
    background: var(--color-surface-raised);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  button:not(.tab) {
    cursor: pointer;
    white-space: nowrap;
  }

  button:not(.tab):hover {
    border-color: var(--color-text-muted);
  }

  button.primary {
    color: white;
    background: var(--color-accent);
    border-color: var(--color-accent);
  }

  button.danger {
    color: var(--color-danger);
    border-color: var(--color-danger);
  }

  .banner {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
  }

  .banner.error {
    color: var(--color-danger);
    border-color: var(--color-danger);
  }

  .empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  .hint {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .widgets {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .widget-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) 0;
  }

  .widget-row + .widget-row {
    border-top: var(--border-width) solid var(--color-border);
  }

  .swatch {
    flex: none;
    width: var(--space-3);
    height: var(--space-3);
    border-radius: 50%;
  }

  .widget-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .confirm {
    display: flex;
    gap: var(--space-2);
  }
</style>
