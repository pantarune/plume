//! App root, navigation (rail on desktop, bar on mobile), right sidebar and the compose dialog.

use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::auth::AuthPage;
use crate::composer::Composer;
use crate::data::{BACKEND, Store, TRENDS, ThemePrefs, find_people, user};
use crate::pages::*;
use crate::state::{Booted, COMPOSE_DIALOG, Clock, ComposeMode, ComposeState};
use crate::ui::{Avatar, BASE, Verified, app_path, href, listen, snackbar};

#[component]
pub fn App() -> impl IntoView {
    let theme = ThemePrefs::load();
    provide_context(theme);
    let store = Store::new();
    provide_context(store);
    provide_context(Clock::start());
    provide_context(ComposeState::new());
    let booted = Booted(RwSignal::new(false));
    provide_context(booted);
    if !BACKEND {
        // Demo mode: pretend the timeline took a moment to load, to show the loading indicator.
        set_timeout(move || booted.0.set(true), std::time::Duration::from_millis(1100));
    }

    let session = store.session;
    view! {
        <m3e-theme
            color=move || theme.seed.get()
            scheme=move || theme.scheme.get()
            variant=move || theme.variant.get()
            motion=move || theme.motion.get()
        >
            <Router base=BASE>
                {move || {
                    if !session.ready.get() {
                        view! {
                            <div class="splash">
                                <m3e-loading-indicator variant="contained" aria-label="Loading Plume"></m3e-loading-indicator>
                            </div>
                        }
                            .into_any()
                    } else if session.user.with(Option::is_none) {
                        view! { <AuthPage /> }.into_any()
                    } else {
                        view! { <Shell /> }.into_any()
                    }
                }}
            </Router>
        </m3e-theme>
    }
}

struct NavDest {
    /// `None` = the signed-in user's profile.
    path: Option<&'static str>,
    label: &'static str,
    icon: &'static str,
    mobile: bool,
}

const DESTS: &[NavDest] = &[
    NavDest {
        path: Some("/"),
        label: "Home",
        icon: "home",
        mobile: true,
    },
    NavDest {
        path: Some("/explore"),
        label: "Explore",
        icon: "search",
        mobile: true,
    },
    NavDest {
        path: Some("/notifications"),
        label: "Notifications",
        icon: "notifications",
        mobile: true,
    },
    NavDest {
        path: Some("/messages"),
        label: "Messages",
        icon: "mail",
        mobile: true,
    },
    NavDest {
        path: Some("/bookmarks"),
        label: "Bookmarks",
        icon: "bookmark",
        mobile: false,
    },
    NavDest {
        path: None,
        label: "Profile",
        icon: "person",
        mobile: true,
    },
    NavDest {
        path: Some("/settings"),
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
    let store = expect_context::<Store>();

    let pathname = location.pathname;
    let dest_path = move |d: &NavDest| d.path.map(str::to_string).unwrap_or_else(|| format!("/{}", store.session.handle()));
    let active = move |p: String| {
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
                <m3e-nav-item
                    selected=move || active(dest_path(d))
                    on:click=move |_| navigate(&dest_path(d), Default::default())
                >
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
                        Some(ComposeMode::Reply(id)) => {
                            view! {
                                {store.get(id).map(|p| view! { <div class="dialog-context no-open"><crate::post::QuoteCard post=p /></div> })}
                                <Composer reply_to=id autofocus=true in_dialog=true on_posted=on_posted />
                            }
                                .into_any()
                        }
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
    // Captured once per session, so following someone doesn't make them vanish from the list.
    let suggestions = LocalResource::new(move || {
        store.session.user.track();
        find_people(String::new())
    });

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
                        let link = format!("/explore?q={}", js_sys::encode_uri_component(name));
                        view! {
                            <A href=href(&link) attr:class="trend">
                                <span class="muted small">{*ctx}</span>
                                <span class="trend-name">{*name}</span>
                                <span class="muted small">{*count}</span>
                            </A>
                        }
                    })
                    .collect_view()}
                <A href=href("/explore") attr:class="side-more">
                    "Show more"
                </A>
            </section>

            <section class="side-card">
                <h2>"Who to follow"</h2>
                <Suspense fallback=|| view! { <div class="side-loading"><m3e-loading-indicator></m3e-loading-indicator></div> }>
                    {move || {
                        suggestions
                            .get()
                            .map(|list| {
                                if list.is_empty() {
                                    return view! { <p class="muted side-empty">"You're following everyone. Nice."</p> }.into_any();
                                }
                                list.into_iter()
                                    .map(|u| {
                                        let handle = u.handle;
                                        let following = move || store.is_following(handle);
                                        view! {
                                            <div class="who">
                                                <A href=href(&format!("/{handle}")) attr:class="who-link">
                                                    <Avatar user=u size=40 />
                                                    <span class="who-text">
                                                        <span class="name-row">
                                                            <span class="name">{u.name}</span>
                                                            <Verified user=u />
                                                        </span>
                                                        <span class="muted">"@" {handle}</span>
                                                    </span>
                                                </A>
                                                <m3e-button
                                                    size="small"
                                                    variant=move || if following() { "outlined" } else { "filled" }
                                                    on:click=move |_| {
                                                        if store.toggle_follow(handle) {
                                                            snackbar(&format!("You followed @{handle}"));
                                                        }
                                                    }
                                                >
                                                    {move || if following() { "Following" } else { "Follow" }}
                                                </m3e-button>
                                            </div>
                                        }
                                    })
                                    .collect_view()
                                    .into_any()
                            })
                    }}
                </Suspense>
            </section>

            <footer class="side-footer muted small">"Plume · built with Leptos + M3E · not affiliated with X"</footer>
        </aside>
    }
}
