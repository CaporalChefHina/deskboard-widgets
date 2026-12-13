import { mount } from 'svelte';
import '$lib/styles/base.css';
import { loadStartupConfig } from '$lib/startup';
import WidgetApp from './WidgetApp.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('Missing #app root element');

const snapshot = await loadStartupConfig();

export default mount(WidgetApp, { target, props: { initialConfig: snapshot?.config ?? null } });
