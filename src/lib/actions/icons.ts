// One file per icon: importing from the package root pulls every icon in.
import BookOpen from '@lucide/svelte/icons/book-open';
import Bot from '@lucide/svelte/icons/bot';
import Bug from '@lucide/svelte/icons/bug';
import Code from '@lucide/svelte/icons/code';
import Database from '@lucide/svelte/icons/database';
import FileText from '@lucide/svelte/icons/file-text';
import Folder from '@lucide/svelte/icons/folder';
import Gamepad2 from '@lucide/svelte/icons/gamepad-2';
import Globe from '@lucide/svelte/icons/globe';
import Hammer from '@lucide/svelte/icons/hammer';
import Package from '@lucide/svelte/icons/package';
import Play from '@lucide/svelte/icons/play';
import Rocket from '@lucide/svelte/icons/rocket';
import Server from '@lucide/svelte/icons/server';
import Settings from '@lucide/svelte/icons/settings';
import Terminal from '@lucide/svelte/icons/terminal';
import Zap from '@lucide/svelte/icons/zap';
import type { Component } from 'svelte';
import type { ActionType } from '$lib/bindings/ActionType';

/** Icons offered for action buttons (lucide names). Add one here to offer it. */
export const ACTION_ICONS = {
  folder: Folder,
  terminal: Terminal,
  globe: Globe,
  play: Play,
  rocket: Rocket,
  code: Code,
  'file-text': FileText,
  'book-open': BookOpen,
  bug: Bug,
  settings: Settings,
  package: Package,
  'gamepad-2': Gamepad2,
  database: Database,
  server: Server,
  bot: Bot,
  hammer: Hammer,
  zap: Zap,
} as const satisfies Record<string, Component>;

export type ActionIcon = keyof typeof ACTION_ICONS;

/** Icon a new action of each type starts with. */
export const DEFAULT_ACTION_ICON: Record<ActionType, ActionIcon> = {
  openFolder: 'folder',
  claudeTerminal: 'terminal',
  openUrl: 'globe',
  command: 'play',
};

export function actionIcon(name: string, type: ActionType): Component {
  return Object.hasOwn(ACTION_ICONS, name)
    ? ACTION_ICONS[name as ActionIcon]
    : ACTION_ICONS[DEFAULT_ACTION_ICON[type]];
}
