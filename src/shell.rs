//! App root, navigation (rail on desktop, bar on mobile), right sidebar and the compose dialog.

use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::composer::Composer;
use crate::data::{ME, Store, TRENDS, ThemePrefs, USERS, user};
use crate::pages::*;
use crate::state::{Booted, COMPOSE_DIALOG, Clock, ComposeMode, ComposeState};
use crate::ui::{Avatar, BASE, Verified, app_path, listen, snackbar};

#[component]
pub fn App() -> impl IntoView {
    let theme = ThemePrefs::load();
    provide_context(theme);
    provide_context(Store::new());
    provide_context(Clock::start());
    provide_context(ComposeState::new());
    let booted = Booted(RwSignal::new(false));
    provide_context(booted);
    set_timeout(move || booted.0.set(true), std::time::Duration::from_millis(1100));

    view! {
        <m3e-theme
            color=move || theme.seed.get()
            scheme=move || theme.scheme.get()
            variant=move || theme.variant.get()
            motion=move || theme.motion.get()
        >
            <Router base=BASE>
                <Shell />
            </Router>
        </m3e-theme>
    }
}

struct NavDest {
    path: &'static str,
    label: &'static str,
    icon: &'static str,
    mobile: bool,
}

const DESTS: &[NavDest] = &[
    NavDest {
        path: "/",
        label: "Home",
        icon: "home",
        mobile: true,
    },
    NavDest {
        path: "/explore",
        label: "Explore",
        icon: "search",
        mobile: true,
    },
    NavDest {
        path: "/notifications",
        label: "Notifications",
        icon: "notifications",
        mobile: true,
    },
    NavDest {
        path: "/messages",
        label: "Messages",
        icon: "mail",
        mobile: true,
    },
    NavDest {
        path: "/bookmarks",
        label: "Bookmarks",
        icon: "bookmark",
        mobile: false,
    },
    NavDest {
        path: "/plumedev",
        label: "Profile",
        icon: "person",
        mobile: true,
    },
    NavDest {
        path: "/settings",
        label: "Settings",
        icon: "settings",
        mobile: false,
    },
];

#[component]
fn Shell() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let compose = expect_context::<ComposeState>();

    let pathname = location.pathname;
    let active = move |p: &'static str| {
        pathname.with(|full| {
            let cur = app_path(full);
            if p == "/" {
                cur == "/"
            } else {
                cur == p || cur.starts_with(&format!("{p}/"))
            }
        })
    };

    // Scroll to top on navigation.
    Effect::new(move |prev: Option<String>| {
        let cur = pathname.get();
        if prev.is_some_and(|p| p != cur) {
            window().scroll_to_with_x_and_y(0.0, 0.0);
        }
        cur
    });

    let nav_item = {
        let navigate = navigate.clone();
        move |d: &'static NavDest| {
            let navigate = navigate.clone();
            view! {
                <m3e-nav-item selected=move || active(d.path) on:click=move |_| navigate(d.path, Default::default())>
                    <m3e-icon slot="icon" name=d.icon></m3e-icon>
                    <m3e-icon slot="selected-icon" name=d.icon filled></m3e-icon>
                    {d.label}
                </m3e-nav-item>
            }
        }
    };

    let rail_items = DESTS.iter().map(nav_item.clone()).collect_view();
    let bar_items = DESTS.iter().filter(|d| d.mobile).map(nav_item).collect_view();

    view! {
        <div class="shell">
            <div class="rail-slot">
                <m3e-nav-rail id="rail" class="rail" mode="auto">
                    <m3e-icon-button toggle aria-label="Toggle navigation">
                        <m3e-icon name="menu"></m3e-icon>
                        <m3e-icon slot="selected" name="menu_open"></m3e-icon>
                        <m3e-nav-rail-toggle for="rail"></m3e-nav-rail-toggle>
                    </m3e-icon-button>
                    <m3e-fab variant="primary-container" size="small" on:click=move |_| compose.open(ComposeMode::New)>
                        <m3e-icon name="edit"></m3e-icon>
                        <span slot="label">"Post"</span>
                    </m3e-fab>
                    {rail_items}
                </m3e-nav-rail>
            </div>

            <main class="column">
                <Routes fallback=|| view! { <NotFound /> }>
                    <Route path=path!("/") view=Home />
                    <Route path=path!("/explore") view=Explore />
                    <Route path=path!("/notifications") view=Notifications />
                    <Route path=path!("/messages") view=Messages />
                    <Route path=path!("/bookmarks") view=Bookmarks />
                    <Route path=path!("/settings") view=Settings />
                    <Route path=path!("/:handle") view=Profile />
                    <Route path=path!("/:handle/status/:id") view=PostPage />
                </Routes>
            </main>

            <Sidebar />
        </div>

        <m3e-fab class="mobile-fab" variant="primary-container" aria-label="New post" on:click=move |_| compose.open(ComposeMode::New)>
            <m3e-icon name="edit"></m3e-icon>
        </m3e-fab>
        <m3e-nav-bar class="bottom-nav" mode="compact">
            {bar_items}
        </m3e-nav-bar>

        <ComposeDialog />
    }
}

#[component]
fn ComposeDialog() -> impl IntoView {
    let compose = expect_context::<ComposeState>();
    let store = expect_context::<Store>();

    // When the dialog closes by any route (backdrop, Esc, X, posting), forget the mode.
    Effect::new(move |_| listen(COMPOSE_DIALOG, "closed", move |_| compose.mode.set(None)));

    let header = move || match compose.mode.get() {
        Some(ComposeMode::Reply(id)) => store
            .get(id)
            .and_then(|p| user(p.author))
            .map(|u| format!("Reply to @{}", u.handle))
            .unwrap_or_else(|| "Reply".into()),
        Some(ComposeMode::Quote(_)) => "Quote post".into(),
        _ => "New post".into(),
    };

    view! {
        <m3e-dialog id=COMPOSE_DIALOG dismissible close-label="Close">
            <span slot="header">{header}</span>
            <div class="dialog-body">
                {move || {
                    let on_posted = Callback::new(move |_| compose.close());
                    match compose.mode.get() {
                        Some(ComposeMode::New) => view! { <Composer autofocus=true in_dialog=true on_posted=on_posted /> }.into_any(),
                        Some(ComposeMode::Reply(id)) => view! {
                            {store.get(id).map(|p| view! { <div class="dialog-context no-open"><crate::post::QuoteCard post=p /></div> })}
                            <Composer reply_to=id autofocus=true in_dialog=true on_posted=on_posted />
                        }.into_any(),
                        Some(ComposeMode::Quote(id)) => view! { <Composer quote_of=id autofocus=true in_dialog=true on_posted=on_posted /> }.into_any(),
                        None => ().into_any(),
                    }
                }}
            </div>
        </m3e-dialog>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let store = expect_context::<Store>();
    let navigate = use_navigate();
    let query = RwSignal::new(String::new());
    let search = {
        let navigate = navigate.clone();
        move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            let q = query.get_untracked();
            navigate(&format!("/explore?q={}", js_sys::encode_uri_component(&q)), Default::default());
        }
    };
    let suggestions: Vec<_> = USERS
        .iter()
        .filter(|u| u.handle != ME)
        .filter(|u| !["gbj", "materialdesign", "niri_tips"].contains(&u.handle))
        .take(3)
        .collect();

    view! {
        <aside class="sidebar">
            <form class="search-pill" on:submit=search role="search">
                <m3e-icon name="search"></m3e-icon>
                <input
                    type="search"
                    placeholder="Search"
                    aria-label="Search"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
            </form>

            <section class="side-card">
                <h2>"What's happening"</h2>
                {TRENDS
                    .iter()
                    .take(4)
                    .map(|(ctx, name, count)| {
                        let href = format!("/explore?q={}", js_sys::encode_uri_component(name));
                        view! {
                            <A href=crate::ui::href(&href) attr:class="trend">
                                <span class="muted small">{*ctx}</span>
                                <span class="trend-name">{*name}</span>
                                <span class="muted small">{*count}</span>
                            </A>
                        }
                    })
                    .collect_view()}
                <A href=crate::ui::href("/explore") attr:class="side-more">"Show more"</A>
            </section>

            <section class="side-card">
                <h2>"Who to follow"</h2>
                {suggestions
                    .into_iter()
                    .map(|u| {
                        let handle = u.handle;
                        let following = move || store.is_following(handle);
                        view! {
                            <div class="who">
                                <A href=crate::ui::href(&format!("/{handle}")) attr:class="who-link">
                                    <Avatar user=u size=40 />
                                    <span class="who-text">
                                        <span class="name-row"><span class="name">{u.name}</span><Verified user=u /></span>
                                        <span class="muted">"@" {handle}</span>
                                    </span>
                                </A>
                                <m3e-button
                                    size="small"
                                    variant=move || if following() { "outlined" } else { "filled" }
                                    on:click=move |_| {
                                        let now = store.toggle_follow(handle);
                                        if now { snackbar(&format!("You followed @{handle}")); }
                                    }
                                >
                                    {move || if following() { "Following" } else { "Follow" }}
                                </m3e-button>
                            </div>
                        }
                    })
                    .collect_view()}
            </section>

            <footer class="side-footer muted small">
                "Plume · built with Leptos + M3E · a demo, not affiliated with X"
            </footer>
        </aside>
    }
}
