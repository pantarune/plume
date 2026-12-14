# Plume

An X-style social frontend written in **Rust** with **[Leptos](https://leptos.dev) 0.8** (compiled to WebAssembly) and styled with **[M3E](https://matraic.github.io/m3e/)**, a Material 3 Expressive web-component library.

No React, no virtual DOM, no backend: everything runs in the browser on mock data.

## Run it

```sh
rustup target add wasm32-unknown-unknown   # rust-toolchain.toml also asks for this
cargo install trunk                         # or: nix shell nixpkgs#trunk
trunk serve --open                          # http://localhost:8080
```

Trunk downloads the matching `wasm-bindgen` and `wasm-opt` on first run.

On NixOS without rustup, use a Rust toolchain that includes the `wasm32-unknown-unknown` target (for example from `rust-overlay` or `fenix`).

Production build:

```sh
trunk build --release      # output in dist/
```

### GitHub Pages

`.github/workflows/pages.yml` builds the site on every push to `main` and publishes it to the `gh-pages` branch. It's served at `https://<user>.github.io/<repo>/`.

- In the repo's **Settings → Pages**, set the source to "Deploy from a branch", branch `gh-pages`, folder `/`.
- The workflow builds with `PLUME_BASE=/<repo>` and `--public-url /<repo>/`, so routes and assets work under the sub-path. It also copies `index.html` to `404.html` so deep links like `/plume/ferris` load.

The app uses real URLs (`/explore`, `/ferris/status/3`). Any static host has to serve `index.html` for unknown paths; `trunk serve` already does.

## What's in it

| Page | What it does |
| --- | --- |
| Home | For you / Following tabs, inline composer, feed, "show older posts" pagination with the M3E loading indicator |
| Post | Thread view: parent, focused post, reply composer, replies |
| Explore | Search (#tags, @people, text), topic filter chips, trending list |
| Notifications | Likes, reposts, follows, mentions; All / Mentions tabs |
| Profile | Expressive banner, shape avatar, follow toggle, Posts / Replies / Media / Likes |
| Bookmarks, Messages | Bookmarked posts; inbox empty state |
| Settings | Seed colour (swatches morph into a "sunny" shape when picked, or pick any colour), light/dark/system, 8 palette styles, expressive vs standard motion. Saved to localStorage. |

Interactions: like, repost or quote, bookmark, share (copies the link), reply and compose in an M3E dialog, per-post overflow menu (follow, block, delete your own posts), snackbars with actions, and Ctrl/⌘+Enter to post.

Material 3 Expressive details:

- Avatars are initials inside M3E's expressive shapes (cookie, clover, flower, gem…).
- Post "media" is a composition of shapes. Tap a shape to morph it into the next one.
- Toggle buttons change shape when selected, counts roll in with a spring, and a like makes the heart pop.
- The navigation rail switches between expanded and compact. On phones a nav bar and FAB replace it.
- Every colour comes from `--md-sys-color-*` roles that `<m3e-theme>` generates from a single seed colour.

## Layout

```
src/
  main.rs      entry point
  shell.rs     App root, theme, router, nav rail / nav bar, sidebar, compose dialog
  pages.rs     Home, Explore, Notifications, Messages, Bookmarks, Profile, PostPage, Settings, 404
  post.rs      PostCard, ActionBar, QuoteCard, ArtMedia, Feed
  composer.rs  Composer (inline, reply, dialog)
  data.rs      mock users/posts, the reactive Store, theme prefs, formatting
  state.rs     Clock (live "4m" timestamps), ComposeState, Booted
  ui.rs        Avatar, rich text (#tags, @mentions, links), snackbar bridge, DOM helpers
style.css      layout + app styling on top of M3 tokens
web/m3e.js     entry for the vendored M3E bundle
vendor/        prebuilt M3E components + SVG icons + Roboto Flex (no CDN needed)
```

### Notes on the approach

- **Fine-grained updates:** each `Post` keeps its own `RwSignal`s (`likes`, `liked`, `bookmarked`…). A `<For>` keyed by id never re-renders the list, so liking a post updates one icon and one number.
- **Web components from Leptos:** M3E elements are used directly in `view!` (`<m3e-icon-button toggle selected=...>`). Toggle buttons flip their own state on click, so the app listens for their `change` event and reads `selected` back from the element instead of flipping it a second time.
- **Icons:** `@m3e/icons` registers SVGs for only the ~45 icons the app uses, so no icon font is loaded from Google.

### Rebuilding the vendor bundle

Only needed if you edit `web/m3e.js`, for example to add an icon or component:

```sh
npm install
npm run vendor
```

---

Not affiliated with X Corp. or Google. "Material Design" is a trademark of Google LLC. M3E is MIT-licensed.
