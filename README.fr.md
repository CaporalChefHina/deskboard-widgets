# Deskboard

Des widgets de bureau Windows pour suivre ses projets, à la manière des widgets iOS et macOS. Un widget par projet, posé sur le bureau avec les icônes : sa progression, ses tâches, ses liens et ses boutons d’action.

[English version](README.md)

![Six widgets Deskboard à droite d’un bureau Windows, sur un fond d’écran nuageux](docs/images/screenshot.jpg)

## Fonctionnalités

- **Un widget par projet**, dimensionné en cases d’icônes du bureau (de 2×2 à 16×12) et aimanté à leur grille. Les icônes du bureau s’écartent du widget. Les widgets restent sur le bureau après Win+D.
- **Modules** placés librement dans le widget : progression générale, progression par palier, tâches, actions.
- **Progression** tirée d’un projet Linear (issues terminées, par palier) ou saisie à la main.
- **Tâches** en cartes, rangées en catégories avec un nom, une icône et une couleur. Une carte a un titre et une description en markdown, avec des images collées ou déposées.
- **Tickets depuis les tâches** : une catégorie peut transformer chaque nouvelle tâche en issue Linear ou GitHub.
- **Liens** dans l’en-tête, avec une icône détectée d’après l’adresse (GitHub, Linear, Notion, Figma…).
- **Actions** : ouvrir un dossier, une URL, un terminal avec Claude Code, ou n’importe quel programme.
- **Claude (MCP)** : Claude peut lire et modifier les tâches par un serveur MCP local.
- **Liquid glass** : le widget réfracte le fond d’écran derrière lui (acrylique de Windows 11 en secours).
- **Dépliage au survol** : un widget s’agrandit pour montrer tout son contenu sous le pointeur.
- Interface en français et en anglais.

## Installation

1. Récupère l’installeur `Deskboard_<version>_x64-setup.exe` sur la page **Releases**, ou construis-le toi-même (voir [Développement](#développement)).
2. Lance-le. L’installation se fait pour ton utilisateur, sans droits administrateur, avec un raccourci dans le menu Démarrer.
3. Pour désinstaller : Paramètres Windows › Applications › Deskboard.

Prérequis : Windows 10 ou 11 avec WebView2 (déjà présent sur Windows 11).

## Utilisation

- Deskboard vit dans la **zone de notification**, près de l’horloge (parfois derrière la flèche `^`). Son menu : nouveau widget, afficher/masquer les widgets, modifier les widgets, paramètres, lancer au démarrage, quitter.
- **Modifier un widget** : déverrouille-le avec son cadenas, ou passe par « Modifier les widgets » dans le menu. Tu peux alors le déplacer, le recadrer par ses bords et ses coins, ajouter, déplacer et redimensionner ses modules, et ouvrir les réglages de chaque module avec son engrenage.
- Les **Paramètres** ont cinq rubriques : Général, Widgets, Linear, Tickets, Claude.
- Tout est enregistré aussitôt dans `%APPDATA%\com.caporalchefhina.deskboard\config.json`, avec une copie `.bak`. Les données Linear sont en cache dans `cache.json`, au même endroit.

## Linear

1. Dans Linear : **Settings › Account › Security & access › Personal API keys**, crée une clé.
2. Dans Deskboard : Paramètres › Linear, colle la clé et enregistre. Deskboard la vérifie auprès de Linear.
3. Dans un widget, ouvre les réglages d’un module de progression et choisis le projet Linear.

La clé est gardée dans le **Gestionnaire d’identifiants Windows**. Elle n’est jamais écrite dans `config.json`, ni envoyée à l’interface, ni journalisée.

Rafraîchissement : toutes les 10 minutes par défaut (2 minutes au minimum), une seule série de requêtes par projet quel que soit le nombre de widgets qui l’affichent, attente automatique quand Linear limite le débit. Cela fait environ 12 requêtes par heure et par projet, plus une par tranche de 100 issues.

## Tickets

Dans les réglages d’un module de tâches, active les tickets et choisis Linear (un projet) ou GitHub (un dépôt), avec un préfixe de titre comme `[Deskboard]`. À l’ajout d’une tâche, un interrupteur décide si elle devient un ticket. GitHub demande un jeton autorisé à créer des issues dans le dépôt, gardé comme la clé Linear (Paramètres › Tickets).

## Claude (MCP)

Claude peut lister les widgets et leurs catégories, et ajouter, modifier, cocher ou supprimer une tâche. Le widget se met à jour tout de suite.

1. Paramètres › Claude › « Copier ».
2. Colle la commande dans un terminal, une seule fois. Elle ressemble à :
   `claude mcp add --scope user deskboard -- "C:\…\deskboard.exe" --mcp`
3. Pour Claude Desktop, ajoute dans `claude_desktop_config.json` un serveur `deskboard` dont la commande est le chemin de `deskboard.exe` avec l’argument `--mcp`.

Deskboard doit être ouvert. Le serveur ne passe pas par le réseau : il parle à l’app par un canal local réservé à ton compte Windows. Il n’a accès qu’aux tâches, jamais aux clés ni aux actions.

## Limites connues

- Le liquid glass utilise un seul fond d’écran pour tous les écrans. Les fenêtres derrière un widget ne sont pas réfractées.
- La grille suit la taille des icônes du bureau au démarrage : relance Deskboard après avoir changé la taille des icônes ou l’échelle d’affichage.
- Les icônes du bureau ne bougent pas si « Réorganisation automatique » est active.
- « Lancer au démarrage » enregistre le chemin de l’exe : décoche puis recoche après avoir déplacé ou réinstallé Deskboard.

## Développement

Tauri 2 (Rust) avec Svelte 5, TypeScript et Vite. Prérequis : Node 24, Rust stable (MSVC), les Build Tools C++ de Visual Studio et WebView2.

```powershell
npm install
npm run dev:app      # lance l’app en développement (identifiant et config séparés de la version installée)
npm run verify       # typecheck, lint, format, traductions, tests front et Rust
npm run test:visual  # vérifications visuelles Playwright avec IPC Tauri simulée
npm run tauri build  # installeur NSIS dans src-tauri\target\release\bundle\nsis\
```

Vocabulaire : `GLOSSARY.md`. Règles d’interface : `docs/regles-front.md`.

## Crédits

Icônes [Papicons](https://www.npmjs.com/package/@getpapillon/papicons) (MIT, © Association Papillon).
