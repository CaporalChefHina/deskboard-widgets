# Règles front

À suivre pour toute interface de Deskboard. Le skill `deskboard-visual-check` vérifie automatiquement les points marqués ✅.

## 1. Toutes les tailles de widget

- Le widget mesure un nombre entier de cellules d'icônes du bureau : **4×2 par défaut**, recadrable de 2×2 à 16×12. Les colonnes de modules dépendent de la largeur (une par 2 cases, 3 au plus), les rangées visibles repliées de la hauteur (une par 2 cases). Le rendu reste propre de 2×2 à 8×4 au moins ✅.
- **Aucun débordement horizontal** ✅. Le défilement est vertical et interne au widget (`overflow-y: auto` sur le corps, jamais sur `body`).
- Un texte long se coupe avec `text-overflow: ellipsis` et porte une infobulle (`title`) ✅, ou passe à la ligne si c'est du contenu (todos).
- Les grilles (liens, actions) utilisent `repeat(auto-fill, minmax(var(--…), 1fr))`, pas un nombre fixe de colonnes.
- Les mises en page qui changent selon la place utilisent des **container queries** (`container-type: inline-size` sur le widget), pas des media queries : c'est la taille du widget qui compte, pas celle de l'écran.

## 2. HTML sémantique

- `main` pour la racine, `header` pour l'en-tête, `section` + titre (`h2`) pour chaque section, `ul`/`li` pour les listes, `button` pour toute action (jamais un `div` cliquable), `a` seulement pour une vraie navigation.
- Les boutons icône ont un `aria-label` traduit. Les cases à cocher sont des `input type="checkbox"` avec un `label`.
- Les sections repliables utilisent `aria-expanded` sur le bouton et `hidden` sur le contenu.

## 3. CSS par variables

- **Toute valeur vient de `src/lib/styles/tokens.css`** : couleurs, espacements, tailles de police, rayons, durées. Pas de `#hex`, de `px` ni de `ms` dispersés dans les composants. Les seules exceptions sont `0`, `1px` pour une bordure fine, `100%` et les pourcentages de mise en page.
- Une nouvelle valeur récurrente devient un nouveau token, nommé par son rôle (`--color-text-muted`), pas par son apparence (`--grey-2`).
- La couleur d'accent d'un widget est injectée en `--color-accent` sur sa racine. Les dérivées sont calculées avec `color-mix()`.
- Thème clair et thème sombre ne changent que les tokens de couleur.

## 4. Focus et clavier

- **Focus toujours visible** ✅ : `:focus-visible` avec `--color-focus`, jamais `outline: none` sans remplacement.
- Tout se fait au clavier : ordre de tabulation logique, `Échap` ferme le panneau d'édition, `Entrée` valide un champ.
- Les éléments interactifs font au moins 24 × 24 px.

## 5. Pas d'air « généré par IA »

- Pas de dégradés violets génériques, pas de halos néon, pas de glassmorphism exagéré : l'effet verre vient de l'acrylique Windows, sobre.
- **Pas d'emojis décoratifs.** Les icônes viennent de `lucide` (interface) et `simple-icons` (marques), avec une taille cohérente.
- Pas de cartes ombrées identiques à l'infini : une section n'est pas une carte. On sépare par l'espacement et une bordure fine, pas par des ombres.
- **Hiérarchie typographique nette** : une taille et une graisse par niveau (nom du widget > titre de section > contenu > métadonnées), en Segoe UI Variable.
- **Densité d'information assumée** : c'est un outil de bureau consulté d'un coup d'œil. Marges compactes, pas de blancs décoratifs, chiffres alignés (`font-variant-numeric: tabular-nums`).
- Animations sobres (`--duration-fast`, `--duration-normal`), désactivées avec `prefers-reduced-motion`.

## 6. Texte

- Tout texte visible passe par `t()` (voir le skill `deskboard-i18n`), y compris `title`, `aria-label` et `placeholder`.
- Les états vides disent quoi faire (« Ajoute un lien depuis ⚙ »), pas juste « Vide ».
- Les erreurs sont discrètes (une ligne, couleur `--color-danger`, infobulle avec le détail) et ne bloquent jamais le reste du widget.
