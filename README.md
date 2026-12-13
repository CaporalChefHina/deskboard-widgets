# Deskboard

Desktop widgets for Windows to keep an eye on your projects, in the spirit of iOS and macOS widgets. One widget per project, sitting on the desktop with your icons: its progress, its tasks, its links and its action buttons.

[Version française](README.fr.md)

![Six Deskboard widgets on the right of a Windows desktop, over a cloudy wallpaper](docs/images/screenshot.jpg)

## Features

- **One widget per project**, sized in desktop icon cells (from 2×2 to 16×12) and snapped to the icon grid. Desktop icons move out of the way of a widget. Widgets stay on the desktop after Win+D.
- **Modules** placed freely inside the widget: overall progress, progress per milestone, tasks, actions.
- **Progress** from a Linear project (completed issues, per milestone) or entered by hand.
- **Tasks** as cards, grouped in categories with a name, an icon and a color. A card has a title and a markdown description, with pasted or dropped images.
- **Tickets from tasks**: a category can turn each new task into a Linear issue or a GitHub issue.
- **Links** in the header, with an icon detected from the address (GitHub, Linear, Notion, Figma…).
- **Actions**: open a folder, a URL, a terminal running Claude Code, or any program.
- **Claude (MCP)**: Claude can read and change your tasks through a local MCP server.
- **Liquid glass**: the widget refracts the wallpaper behind it (Windows 11 acrylic as a fallback).
- **Hover to unfold**: a widget grows to show all its content while the pointer is over it.
- English and French interface.

## Install

1. Get the installer `Deskboard_<version>_x64-setup.exe` from the **Releases** page, or build it yourself (see [Development](#development)).
2. Run it. It installs for your user only, without administrator rights, with a Start menu shortcut.
3. To uninstall: Windows Settings › Apps › Deskboard.

Requires Windows 10 or 11 with WebView2 (built into Windows 11).

## Use

- Deskboard lives in the **notification area**, next to the clock (sometimes behind the `^` arrow). Its menu: new widget, show or hide widgets, edit widgets, settings, launch at startup, quit.
- **Edit a widget**: unlock it with its padlock, or use « Edit widgets » in the tray menu. You can then drag it, resize it by its edges and corners, add, move and resize its modules, and open the settings of each module with its gear.
- **Settings** has five sections: General, Widgets, Linear, Tickets, Claude.
- Everything is saved at once in `%APPDATA%\com.caporalchefhina.deskboard\config.json`, with a `.bak` copy. Linear data is cached in `cache.json` next to it.

## Linear

1. In Linear: **Settings › Account › Security & access › Personal API keys**, create a key.
2. In Deskboard: Settings › Linear, paste the key and save. Deskboard checks it with Linear.
3. In a widget, open the settings of a progress module and pick the Linear project.

The key is kept in the **Windows Credential Manager**. It is never written to `config.json`, sent to the interface or logged.

Refresh: every 10 minutes by default (2 minutes at least), one request set per project however many widgets show it, automatic back-off when Linear limits the rate. That is about 12 requests per hour per project, plus one per 100 issues.

## Tickets

In the settings of a tasks module, turn on tickets and choose Linear (a project) or GitHub (a repository), with a title prefix such as `[Deskboard]`. When adding a task, a switch decides whether it becomes a ticket. GitHub needs a token allowed to create issues in the repository, stored like the Linear key (Settings › Tickets).

## Claude (MCP)

Claude can list your widgets and categories, and add, change, check or delete tasks. The widget updates at once.

1. Settings › Claude › « Copy ».
2. Paste the command in a terminal, once. It looks like:
   `claude mcp add --scope user deskboard -- "C:\…\deskboard.exe" --mcp`
3. For Claude Desktop, add to `claude_desktop_config.json` a `deskboard` server whose command is the path of `deskboard.exe` with the `--mcp` argument.

Deskboard must be running. The server does not use the network: it talks to the app through a local pipe reserved for your Windows account. It only reaches tasks, never keys or actions.

## Known limits

- Liquid glass uses a single wallpaper for every screen. Windows behind a widget are not refracted.
- The grid follows the size of desktop icons at startup: restart Deskboard after changing the icon size or the display scale.
- Desktop icons are not moved when « Auto arrange icons » is on.
- « Launch at startup » stores the path of the exe: turn it off and on again after moving or reinstalling Deskboard.

## Development

Tauri 2 (Rust) with Svelte 5, TypeScript and Vite. Requires Node 24, stable Rust (MSVC), the Visual Studio C++ Build Tools and WebView2.

```powershell
npm install
npm run dev:app      # run the app in development (its own identifier and config, apart from the installed app)
npm run verify       # typecheck, lint, format, translations, front and Rust tests
npm run test:visual  # Playwright visual checks with a mocked Tauri IPC
npm run tauri build  # NSIS installer in src-tauri\target\release\bundle\nsis\
```

Vocabulary is in `GLOSSARY.md` and interface rules in `docs/regles-front.md` (both in French).

## Credits

Icons from [Papicons](https://www.npmjs.com/package/@getpapillon/papicons) (MIT, © Association Papillon).
