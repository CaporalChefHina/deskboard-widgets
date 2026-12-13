import { mount } from 'svelte';
import '$lib/styles/base.css';
import { loadStartupConfig } from '$lib/startup';
import SettingsApp from './SettingsApp.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('Missing #app root element');

const snapshot = await loadStartupConfig();

export default mount(SettingsApp, {
  target,
  props: { initialConfig: snapshot?.config ?? null, notice: snapshot?.notice ?? null },
});
