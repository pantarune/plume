//! Routed pages.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};

use crate::composer::Composer;
use crate::data::{ME, NOTICES, Post, SEEDS, Store, TRENDS, ThemePrefs, USERS, compact, me, user};
use crate::post::{Feed, PostCard};
use crate::state::Booted;
use crate::ui::{Avatar, EmptyState, PageHeader, Verified, snackbar};

fn by_newest(mut v: Vec<Post>) -> Vec<Post> {
    v.sort_by(|a, b| b.created.total_cmp(&a.created));
    v
}

#[component]
fn Loading(#[prop(optional)] label: &'static str) -> impl IntoView {
    view! {
        <div class="loading">
            <m3e-loading-indicator variant="contained" aria-label=if label.is_empty() { "Loading" } else { label }></m3e-loading-indicator>
        </div>
    }
}

// ---------------- Home ----------------

#[component]
pub fn Home() -> impl IntoView {
    let store = expect_context::<Store>();
    let booted = expect_context::<Booted>();
    let tab = RwSignal::new(0u8);
    let loading_more = RwSignal::new(false);

    let posts = Signal::derive(move || {
        let following = tab.get() == 1;
        store.following.with(|f| {
            by_newest(store.posts.with(|ps| {
                ps.iter()
                    .filter(|p| p.reply_to.is_none())
                    .filter(|p| !following || p.author == ME || f.contains(p.author))
                    .cloned()
                    .collect()
            }))
        })
    });

    let load_more = move |_| {
        if loading_more.get_untracked() {
            return;
        }
        loading_more.set(true);
        set_timeout(
            move || {
                store.load_older();
                loading_more.set(false);
            },
            std::time::Duration::from_millis(1300),
        );
    };

    view! {
        <PageHeader title="Home">
            <m3e-tabs class="header-tabs" stretch variant="primary">
                <m3e-tab selected=move || tab.get() == 0 on:click=move |_| tab.set(0)>"For you"</m3e-tab>
                <m3e-tab selected=move || tab.get() == 1 on:click=move |_| tab.set(1)>"Following"</m3e-tab>
            </m3e-tabs>
        </PageHeader>
        <div class="home-composer">
            <Composer />
        </div>
        <Show when=move || booted.0.get() fallback=|| view! { <Loading label="Loading your timeline" /> }>
            <Feed posts=posts />
            <div class="load-more">
                <Show
                    when=move || loading_more.get()
                    fallback=move || view! {
                        <m3e-button variant="tonal" on:click=load_more>
                            <m3e-icon slot="icon" name="add"></m3e-icon>
                            "Show older posts"
                        </m3e-button>
                    }
                >
                    <m3e-loading-indicator aria-label="Loading older posts"></m3e-loading-indicator>
                </Show>
            </div>
        </Show>
    }
}

// ---------------- Explore ----------------

const TOPICS: &[(&str, &str)] = &[
    ("For you", ""),
    ("Rust", "#rustlang"),
    ("Design", "shape"),
    ("Linux", "#niri"),
    ("History", "iconography"),
    ("Performance", "cache"),
];

#[component]
pub fn Explore() -> impl IntoView {
    let store = expect_context::<Store>();
    let query_map = use_query_map();
    let navigate = use_navigate();
    let q = Memo::new(move |_| query_map.read().get("q").unwrap_or_default());
    let draft = RwSignal::new(q.get_untracked());
    Effect::new(move |_| draft.set(q.get()));

    let go = {
        let navigate = navigate.clone();
        move |value: String| {
            let url = if value.is_empty() {
                "/explore".to_string()
            } else {
                format!("/explore?q={}", js_sys::encode_uri_component(&value))
            };
            navigate(
                &url,
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
            );
        }
    };
    let submit = {
        let go = go.clone();
        move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            go(draft.get_untracked().trim().to_string());
        }
    };

    let results = Signal::derive(move || {
        let needle = q.get().to_lowercase();
        if needle.is_empty() {
            return vec![];
        }
        by_newest(store.posts.with(|ps| {
            ps.iter()
                .filter(|p| p.text.to_lowercase().contains(&needle) || p.author.contains(needle.trim_start_matches('@')))
                .cloned()
                .collect()
        }))
    });
    let people = move || {
        let needle = q.get().to_lowercase();
        let needle = needle.trim_start_matches('@').to_string();
        if needle.is_empty() || needle.starts_with('#') {
            return vec![];
        }
        USERS
            .iter()
            .filter(|u| u.handle.contains(&needle) || u.name.to_lowercase().contains(&needle))
            .collect::<Vec<_>>()
    };

    let chips = TOPICS
        .iter()
        .map(|(label, value)| {
            let go = go.clone();
            let value = *value;
            view! {
                <m3e-filter-chip selected=move || q.get() == value on:click=move |_| go(value.to_string())>
                    {*label}
                </m3e-filter-chip>
            }
        })
        .collect_view();

    view! {
        <PageHeader title="Explore">
            <form class="search-pill wide" on:submit=submit role="search">
                <m3e-icon name="search"></m3e-icon>
                <input
                    type="search"
                    placeholder="Search posts, #tags, @people"
                    aria-label="Search"
                    prop:value=move || draft.get()
                    on:input=move |ev| draft.set(event_target_value(&ev))
                />
            </form>
            <div class="chip-row">
                <m3e-filter-chip-set hide-selection-indicator>{chips}</m3e-filter-chip-set>
            </div>
        </PageHeader>

        <Show
            when=move || !q.get().is_empty()
            fallback=move || view! {
                <section class="trends">
                    <h2 class="section-title">"Trending now"</h2>
                    {TRENDS.iter().enumerate().map(|(i, (ctx, name, count))| {
                        let href = format!("/explore?q={}", js_sys::encode_uri_component(name));
                        view! {
                            <A href=crate::ui::href(&href) attr:class="trend big">
                                <span class="trend-rank">{i + 1}</span>
                                <span class="trend-body">
                                    <span class="muted small">{*ctx}</span>
                                    <span class="trend-name">{*name}</span>
                                    <span class="muted small">{*count}</span>
                                </span>
                                <m3e-icon class="trend-icon" name="trending_up"></m3e-icon>
                            </A>
                        }
                    }).collect_view()}
                </section>
            }
        >
            {move || {
                let ppl = people();
                (!ppl.is_empty()).then(|| view! {
                    <section class="people">
                        <h2 class="section-title">"People"</h2>
                        {ppl.into_iter().map(|u| view! { <PersonRow user=u /> }).collect_view()}
                    </section>
                })
            }}
            <Show
                when=move || !results.with(Vec::is_empty)
                fallback=move || view! {
                    <EmptyState shape="ghost-ish" icon="search" title=format!("No results for “{}”", q.get()) body="Try searching for something else, like #rustlang or shapes." />
                }
            >
                <h2 class="section-title">"Posts"</h2>
                <Feed posts=results />
            </Show>
        </Show>
    }
}

#[component]
fn PersonRow(user: &'static crate::data::User) -> impl IntoView {
    let store = expect_context::<Store>();
    let handle = user.handle;
    let following = move || store.is_following(handle);
    view! {
        <div class="person-row">
            <A href=crate::ui::href(&format!("/{handle}")) attr:class="who-link">
                <Avatar user=user size=44 />
                <span class="who-text">
                    <span class="name-row"><span class="name">{user.name}</span><Verified user=user /></span>
                    <span class="muted">"@" {handle}</span>
                    <span class="person-bio">{user.bio}</span>
                </span>
            </A>
            {(handle != ME).then(|| view! {
                <m3e-button size="small" variant=move || if following() { "outlined" } else { "filled" } on:click=move |_| { store.toggle_follow(handle); }>
                    {move || if following() { "Following" } else { "Follow" }}
                </m3e-button>
            })}
        </div>
    }
}

// ---------------- Notifications ----------------

#[component]
pub fn Notifications() -> impl IntoView {
    let store = expect_context::<Store>();
    let navigate = use_navigate();
    let tab = RwSignal::new(0u8);

    let list = move || {
        let mentions_only = tab.get() == 1;
        NOTICES
            .iter()
            .filter(|n| !mentions_only || n.kind == "mention")
            .map(|n| {
                let post = n.post.and_then(|id| store.get(id));
                if n.kind == "mention" {
                    if let Some(p) = post {
                        return view! { <PostCard post=p /> }.into_any();
                    }
                }
                let (icon, class) = match n.kind {
                    "like" => ("favorite", "n-like"),
                    "repost" => ("repeat", "n-repost"),
                    "follow" => ("person", "n-follow"),
                    _ => ("alternate_email", "n-mention"),
                };
                let users: Vec<_> = n.who.iter().filter_map(|h| user(h)).collect();
                let first = users[0];
                let others = users.len() - 1;
                let target = post
                    .as_ref()
                    .map(crate::post::post_url)
                    .unwrap_or_else(|| format!("/{}", first.handle));
                let navigate = navigate.clone();
                view! {
                    <div class="notice" role="link" tabindex="0" on:click=move |_| navigate(&target, Default::default())>
                        <m3e-icon class=format!("notice-icon {class}") name=icon filled></m3e-icon>
                        <div class="notice-main">
                            <div class="notice-avatars">
                                {users.iter().map(|u| view! { <Avatar user=u size=32 /> }).collect_view()}
                            </div>
                            <p>
                                <strong>{first.name}</strong>
                                {(others > 0).then(|| format!(" and {others} other{}", if others > 1 { "s" } else { "" }))}
                                " " {n.text}
                            </p>
                            {post.map(|p| view! { <p class="muted notice-snippet">{p.text.to_string()}</p> })}
                        </div>
                    </div>
                }
                .into_any()
            })
            .collect_view()
    };

    view! {
        <PageHeader title="Notifications">
            <m3e-tabs class="header-tabs" stretch variant="primary">
                <m3e-tab selected=move || tab.get() == 0 on:click=move |_| tab.set(0)>"All"</m3e-tab>
                <m3e-tab selected=move || tab.get() == 1 on:click=move |_| tab.set(1)>"Mentions"</m3e-tab>
            </m3e-tabs>
        </PageHeader>
        <div class="notices">{list}</div>
    }
}

// ---------------- Messages ----------------

#[component]
pub fn Messages() -> impl IntoView {
    view! {
        <PageHeader title="Messages" />
        <EmptyState shape="very-sunny" icon="mail" title="Welcome to your inbox!" body="Drop a line, share posts and more with private conversations.">
            <m3e-button variant="filled" size="medium" on:click=move |_| snackbar("Direct messages aren't part of this demo")>
                <m3e-icon slot="icon" name="send"></m3e-icon>
                "Write a message"
            </m3e-button>
        </EmptyState>
    }
}

// ---------------- Bookmarks ----------------

#[component]
pub fn Bookmarks() -> impl IntoView {
    let store = expect_context::<Store>();
    let posts = Signal::derive(move || by_newest(store.posts.with(|ps| ps.iter().filter(|p| p.bookmarked.get()).cloned().collect())));
    view! {
        <PageHeader title="Bookmarks" subtitle=format!("@{ME}") />
        <Show
            when=move || !posts.with(Vec::is_empty)
            fallback=|| view! {
                <EmptyState shape="4-sided-cookie" icon="bookmark" title="Save posts for later" body="Bookmark posts to easily find them again in the future." />
            }
        >
            <Feed posts=posts />
        </Show>
    }
}

// ---------------- Profile ----------------

#[component]
pub fn Profile() -> impl IntoView {
    let params = use_params_map();
    let handle = Memo::new(move |_| params.read().get("handle").unwrap_or_default());
    move || match user(&handle.get()) {
        Some(u) => view! { <ProfileView user=u /> }.into_any(),
        None => view! { <NotFound /> }.into_any(),
    }
}

#[component]
fn ProfileView(user: &'static crate::data::User) -> impl IntoView {
    let store = expect_context::<Store>();
    let tab = RwSignal::new(0u8);
    let handle = user.handle;
    let is_me = handle == ME;
    let following = move || store.is_following(handle);

    let post_count = move || store.posts.with(|ps| ps.iter().filter(|p| p.author == handle).count());
    let followers = move || user.followers + (following() as u32);
    let following_count = move || {
        if is_me {
            store.following.with(|f| f.len() as u32)
        } else {
            user.following
        }
    };

    let posts = Signal::derive(move || {
        let t = tab.get();
        by_newest(store.posts.with(|ps| {
            ps.iter()
                .filter(|p| match t {
                    0 => p.author == handle && p.reply_to.is_none(),
                    1 => p.author == handle && p.reply_to.is_some(),
                    2 => p.author == handle && p.art.is_some(),
                    _ => is_me && p.liked.get(),
                })
                .cloned()
                .collect()
        }))
    });

    let banner_shape = match user.tone {
        0 => "soft-burst",
        1 => "flower",
        _ => "9-sided-cookie",
    };
    let tone = ["primary", "secondary", "tertiary"][user.tone as usize % 3];

    view! {
        <PageHeader title=user.name subtitle=Signal::derive(move || format!("{} posts", post_count())) back=true />
        <section class="profile">
            <div class="banner" style=format!("--banner-a:var(--md-sys-color-{tone}-container);--banner-b:var(--md-sys-color-{tone})")>
                <m3e-shape class="banner-shape one" name=banner_shape></m3e-shape>
                <m3e-shape class="banner-shape two" name="pill"></m3e-shape>
                <m3e-shape class="banner-shape three" name="sunny"></m3e-shape>
            </div>
            <div class="profile-top">
                <div class="profile-avatar">
                    <m3e-shape class="profile-avatar-ring" name=user.shape></m3e-shape>
                    <Avatar user=user size=120 />
                </div>
                <div class="profile-actions">
                    {if is_me {
                        view! {
                            <A href=crate::ui::href("/settings") attr:class="plain">
                                <m3e-button variant="outlined">"Edit theme"</m3e-button>
                            </A>
                        }.into_any()
                    } else {
                        view! {
                            <m3e-icon-button variant="outlined" aria-label="Message" on:click=move |_| snackbar("Direct messages aren't part of this demo")>
                                <m3e-icon name="mail"></m3e-icon>
                            </m3e-icon-button>
                            <m3e-button
                                class="follow-btn"
                                variant=move || if following() { "outlined" } else { "filled" }
                                on:click=move |_| {
                                    let now = store.toggle_follow(handle);
                                    snackbar(&if now { format!("You followed @{handle}") } else { format!("You unfollowed @{handle}") });
                                }
                            >
                                {move || if following() { "Following" } else { "Follow" }}
                            </m3e-button>
                        }.into_any()
                    }}
                </div>
            </div>
            <div class="profile-info">
                <h2 class="profile-name">{user.name} <Verified user=user /></h2>
                <div class="muted">"@" {handle}</div>
                <p class="profile-bio">{crate::ui::rich_text(user.bio)}</p>
                <div class="profile-meta muted">
                    {(!user.location.is_empty()).then(|| view! { <span><m3e-icon name="location_on"></m3e-icon>{user.location}</span> })}
                    {(!user.website.is_empty()).then(|| view! {
                        <span><m3e-icon name="link"></m3e-icon><a class="link" href=format!("https://{}", user.website) target="_blank" rel="noopener">{user.website}</a></span>
                    })}
                    <span><m3e-icon name="calendar_month"></m3e-icon>"Joined " {user.joined}</span>
                </div>
                <div class="profile-stats">
                    <span><strong>{move || compact(following_count()).max_or_zero()}</strong> " Following"</span>
                    <span><strong>{move || compact(followers()).max_or_zero()}</strong> " Followers"</span>
                </div>
            </div>
            <m3e-tabs class="profile-tabs" stretch variant="primary">
                <m3e-tab selected=move || tab.get() == 0 on:click=move |_| tab.set(0)>"Posts"</m3e-tab>
                <m3e-tab selected=move || tab.get() == 1 on:click=move |_| tab.set(1)>"Replies"</m3e-tab>
                <m3e-tab selected=move || tab.get() == 2 on:click=move |_| tab.set(2)>"Media"</m3e-tab>
                <m3e-tab selected=move || tab.get() == 3 on:click=move |_| tab.set(3)>"Likes"</m3e-tab>
            </m3e-tabs>
        </section>
        <Show
            when=move || !posts.with(Vec::is_empty)
            fallback=move || {
                let (title, body) = match tab.get() {
                    3 if !is_me => (format!("@{handle}'s likes are private"), "Only they can see what they've liked.".to_string()),
                    3 => ("No likes yet".into(), "Tap the heart on any post to show it some love.".into()),
                    2 => ("No media yet".into(), "Posts with shapes and images will show up here.".into()),
                    1 => ("No replies yet".into(), "When they reply to someone, it'll show up here.".into()),
                    _ => ("No posts yet".into(), "When they post, it'll show up here.".into()),
                };
                view! { <EmptyState shape="pill" icon="celebration" title=title body=body /> }
            }
        >
            <Feed posts=posts />
        </Show>
    }
}

trait MaxOrZero {
    fn max_or_zero(self) -> String;
}
impl MaxOrZero for String {
    fn max_or_zero(self) -> String {
        if self.is_empty() { "0".into() } else { self }
    }
}

// ---------------- Post detail ----------------

#[component]
pub fn PostPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let params = use_params_map();
    let id = Memo::new(move |_| params.read().get("id").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0));

    view! {
        <PageHeader title="Post" back=true />
        {move || {
            let id = id.get();
            let Some(post) = store.get(id) else {
                return view! { <EmptyState shape="ghost-ish" icon="search" title="This post doesn't exist" body="It may have been deleted. Try searching for something else." /> }.into_any();
            };
            let parent = post.reply_to.and_then(|r| store.get(r));
            let replies = Signal::derive(move || {
                let mut v: Vec<Post> = store.posts.with(|ps| ps.iter().filter(|p| p.reply_to == Some(id)).cloned().collect());
                v.sort_by(|a, b| a.created.total_cmp(&b.created));
                v
            });
            view! {
                {parent.map(|p| view! { <PostCard post=p thread=true /> })}
                <PostCard post=post focused=true />
                <div class="reply-composer">
                    <Composer reply_to=id />
                </div>
                <Feed posts=replies />
            }
            .into_any()
        }}
    }
}

// ---------------- Settings ----------------

const VARIANTS: &[(&str, &str)] = &[
    ("expressive", "Expressive"),
    ("tonal-spot", "Tonal spot"),
    ("vibrant", "Vibrant"),
    ("fidelity", "Fidelity"),
    ("content", "Content"),
    ("rainbow", "Rainbow"),
    ("fruit-salad", "Fruit salad"),
    ("monochrome", "Monochrome"),
];

#[component]
pub fn Settings() -> impl IntoView {
    let theme = expect_context::<ThemePrefs>();

    let swatches = SEEDS
        .iter()
        .map(|(hex, name)| {
            let hex = *hex;
            let selected = move || theme.seed.with(|s| s.eq_ignore_ascii_case(hex));
            view! {
                <button class="swatch" class:selected=selected aria-label=*name aria-pressed=move || selected().to_string() on:click=move |_| theme.seed.set(hex.to_string())>
                    <m3e-shape
                        name=move || if selected() { "sunny" } else { "circle" }
                        style=format!("--m3e-shape-container-color:{hex}")
                    >
                        <Show when=selected><m3e-icon name="check"></m3e-icon></Show>
                    </m3e-shape>
                    <span class="swatch-label">{*name}</span>
                </button>
            }
        })
        .collect_view();

    let schemes = [
        ("light", "Light", "light_mode"),
        ("auto", "System", "brightness_auto"),
        ("dark", "Dark", "dark_mode"),
    ]
    .into_iter()
    .map(|(value, label, icon)| {
        view! {
            <m3e-button-segment checked=move || theme.scheme.get() == value on:click=move |_| theme.scheme.set(value.to_string())>
                <m3e-icon slot="icon" name=icon></m3e-icon>
                {label}
            </m3e-button-segment>
        }
    })
    .collect_view();

    let variants = VARIANTS
        .iter()
        .map(|(value, label)| {
            let value = *value;
            view! {
                <m3e-filter-chip selected=move || theme.variant.get() == value on:click=move |_| theme.variant.set(value.to_string())>
                    {*label}
                </m3e-filter-chip>
            }
        })
        .collect_view();

    view! {
        <PageHeader title="Settings" subtitle="Display" />
        <section class="settings">
            <div class="setting-block">
                <h2>"Colour"</h2>
                <p class="muted">"Pick a seed colour. M3E generates the whole tonal palette from it."</p>
                <div class="swatches">{swatches}</div>
                <label class="custom-seed">
                    <span>"Custom"</span>
                    <input type="color" prop:value=move || theme.seed.get() on:input=move |ev| theme.seed.set(event_target_value(&ev)) />
                    <code>{move || theme.seed.get().to_uppercase()}</code>
                </label>
            </div>

            <div class="setting-block">
                <h2>"Appearance"</h2>
                <m3e-segmented-button class="scheme-picker">{schemes}</m3e-segmented-button>
            </div>

            <div class="setting-block">
                <h2>"Palette style"</h2>
                <m3e-filter-chip-set>{variants}</m3e-filter-chip-set>
            </div>

            <div class="setting-block row">
                <div>
                    <h2>"Expressive motion"</h2>
                    <p class="muted">"Springy, overshooting motion. Turn off for the calmer standard scheme."</p>
                </div>
                <m3e-switch
                    icons="both"
                    checked=move || theme.motion.get() == "expressive"
                    aria-label="Expressive motion"
                    on:click=move |_| theme.motion.update(|m| *m = if m == "expressive" { "standard".into() } else { "expressive".into() })
                ></m3e-switch>
            </div>

            <div class="setting-block preview">
                <h2>"Preview"</h2>
                <m3e-button-group variant="connected">
                    <m3e-button variant="filled" toggle>"Day"</m3e-button>
                    <m3e-button variant="filled" toggle selected>"Week"</m3e-button>
                    <m3e-button variant="filled" toggle>"Month"</m3e-button>
                </m3e-button-group>
                <div class="preview-row">
                    <m3e-button variant="filled">"Filled"</m3e-button>
                    <m3e-button variant="tonal">"Tonal"</m3e-button>
                    <m3e-button variant="outlined">"Outlined"</m3e-button>
                    <m3e-loading-indicator></m3e-loading-indicator>
                </div>
            </div>

            <p class="muted small about">
                "Plume is a demo X-style client built with " <strong>"Leptos 0.8"</strong>
                " (Rust → WebAssembly) and " <strong>"M3E"</strong> " web components. Signed in as "
                {me().name} ". All data is local."
            </p>
        </section>
    }
}

// ---------------- 404 ----------------

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <PageHeader title="Not found" back=true />
        <EmptyState shape="ghost-ish" icon="search" title="Hmm… this page doesn't exist." body="Try searching for something else.">
            <A href=crate::ui::href("/explore") attr:class="plain"><m3e-button variant="filled">"Search"</m3e-button></A>
        </EmptyState>
    }
}
