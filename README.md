# Plume

An X-style social app written in **Rust** with **[Leptos](https://leptos.dev) 0.8** (compiled to WebAssembly) and styled with **[M3E](https://matraic.github.io/m3e/)**, a Material 3 Expressive web-component library.

One codebase, two builds:

| Build | What it is | Where |
| --- | --- | --- |
| **Demo** (default) | Frontend only, mock data in memory | GitHub Pages: https://pantarune.github.io/plume/ |
| **Backend** | Real accounts, posts, likes and follows stored in SQLite by an Axum server | Fly.io (see below) |

## Run the demo

```sh
rustup target add wasm32-unknown-unknown   # rust-toolchain.toml also asks for this
cargo install trunk                         # or: nix shell nixpkgs#trunk
trunk serve --open                          # http://localhost:8080
```

Trunk downloads the matching `wasm-bindgen` and `wasm-opt` on first run. On NixOS without rustup, use a Rust toolchain that includes the `wasm32-unknown-unknown` target (for example from `rust-overlay` or `fenix`).

## Run with the backend locally

```sh
PLUME_BACKEND=1 trunk build                 # client that talks to the server
cargo run --bin plume-server --no-default-features --features ssr
# → http://localhost:8080  (creates plume.db and seeds it on first run)
```

Server settings (environment variables):

| Variable | Default | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | `sqlite://plume.db` | SQLite file |
| `SITE_ROOT` | `dist` | Folder with the Trunk build |
| `PORT` | `8080` | Listen port |

The session cookie is marked `Secure`. Browsers accept that on `localhost`, but not over plain HTTP on other hosts.

## Deploy the backend to Fly.io

From the repo root, with [`flyctl`](https://fly.io/docs/flyctl/install/) installed (`nix shell nixpkgs#flyctl`):

```sh
fly auth login
fly launch --no-deploy        # reuses fly.toml; pick an app name and a region near you
fly deploy --ha=false         # one machine, because SQLite lives on one volume
```

`fly deploy` builds the Dockerfile on Fly's builders, so you don't need Docker locally. The first build takes a while. The `plume_data` volume is created on first deploy and holds `/data/plume.db`. The machine stops when idle and wakes on the next request.

Redeploy after changes with `fly deploy`.

## GitHub Pages (demo)

`.github/workflows/pages.yml` builds the demo on every push to `main` and publishes it to the `gh-pages` branch. It builds with `PLUME_BASE=/<repo>` and `--public-url /<repo>/` so routes and assets work under the sub-path, and copies `index.html` to `404.html` so deep links load.

## What's in it

| Page | What it does |
| --- | --- |
| Sign in | Create an account or sign in (backend build only) |
| Home | For you / Following tabs, inline composer, feed, "show older posts" pagination |
| Post | Thread view: parent, focused post, reply composer, replies |
| Explore | Search (#tags, @people, text), topic filter chips, trending list |
| Notifications | Likes, reposts, follows, replies; All / Mentions tabs |
| Profile | Expressive banner, shape avatar, follow toggle, Posts / Replies / Media / Likes |
| Bookmarks, Messages | Bookmarked posts; inbox empty state |
| Settings | Seed colour, light/dark/system, 8 palette styles, expressive motion, log out |

Material 3 Expressive details: avatars are initials inside M3E's shapes, post "media" is a shape composition you can tap to morph, toggle buttons change shape when selected, counts roll in with a spring, and every colour comes from `<m3e-theme>`'s generated palette.

## Layout

```
src/
  main.rs        client entry (feature `csr`)
  api.rs         shared: data types + Leptos server functions (the client/server boundary)
  seed.rs        shared: seed users and posts (demo data and first-run database seed)
  data.rs        client: reactive post cache, users, session, theme prefs
  shell.rs       client: app root, sign-in gate, router, nav rail / nav bar, sidebar, compose dialog
  pages.rs       client: Home, Explore, Notifications, Bookmarks, Profile, Post, Settings…
  auth.rs        client: sign in / create account
  post.rs        client: PostCard, ActionBar, QuoteCard, ArtMedia, Feed
  composer.rs    client: Composer (inline, reply, dialog)
  state.rs, ui.rs
  server/
    main.rs      Axum: /api/* server functions + static files with SPA fallback
    db.rs        SQLite schema & seed, accounts (Argon2), sessions, all queries
style.css        layout + app styling on top of M3 tokens
vendor/          prebuilt M3E components + SVG icons + Roboto Flex (no CDN)
Dockerfile, fly.toml
```

### How it works

- **Server functions:** every call (`list_posts`, `set_reaction`, `sign_up`…) is a `#[server]` function in `api.rs`. In the client build it compiles to a small `fetch` to `/api/<name>`. In the server build the body runs against SQLite. There's no hand-written REST layer.
- **Accounts:** passwords are hashed with Argon2. A random 256-bit session token is stored in SQLite and sent as an `HttpOnly; Secure; SameSite=Lax` cookie that lasts 30 days.
- **Client cache:** pages fetch from the server and merge into one reactive cache. Each `Post` keeps its own `RwSignal`s, so liking a post updates one icon and one number. Likes, reposts, bookmarks and follows update the UI immediately, then sync; if the server refuses, they roll back.
- **Demo vs backend:** `PLUME_BACKEND=1` at build time switches the client to the server. Without it, the same UI runs on the in-memory seed data.
- **M3E from Leptos:** web components are used directly in `view!`. M3E toggle buttons flip their own state, so the app reads `selected` back from their `change` event instead of flipping it a second time.

### Rebuilding the vendor bundle

Only needed if you edit `web/m3e.js`, for example to add an icon:

```sh
npm install && npm run vendor
```

---

Not affiliated with X Corp. or Google. "Material Design" is a trademark of Google LLC. M3E is MIT-licensed.
