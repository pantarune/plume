//! Post card, action bar, quote embed and the decorative "art" media.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::data::{Art, Post, Reaction, Store, compact, full_time, next_shape, relative_time, user};
use crate::state::{Clock, ComposeMode, ComposeState};
use crate::ui::{Avatar, Verified, copy_to_clipboard, from_interactive, origin, rich_text, snackbar, snackbar_action, uid};

pub fn post_url(p: &Post) -> String {
    format!("/{}/status/{}", p.author, p.id)
}

/// Tappable art: three M3E shapes. Clicking one morphs it into the next shape.
#[component]
pub fn ArtMedia(art: Art, #[prop(optional)] small: bool) -> impl IntoView {
    let shapes = art.shapes.map(RwSignal::new);
    let roles = ["primary", "tertiary", "secondary"];
    view! {
        <div class="art" class:art-small=small role="img" aria-label="Shape composition (tap a shape to morph it)">
            {shapes
                .into_iter()
                .zip(roles)
                .enumerate()
                .map(|(i, (shape, role))| {
                    let style = format!("--m3e-shape-container-color:var(--md-sys-color-{role})");
                    view! {
                        <m3e-shape
                            class=format!("art-shape art-shape-{i}")
                            name=move || shape.get()
                            style=style
                            on:click=move |_| shape.update(|s| *s = next_shape(s))
                        ></m3e-shape>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Compact embedded post used for quotes.
#[component]
pub fn QuoteCard(post: Post) -> impl IntoView {
    let Some(author) = user(post.author) else { return ().into_any() };
    let href = post_url(&post);
    let clock = expect_context::<Clock>();
    let created = post.created;
    view! {
        <A href=crate::ui::href(&href) attr:class="quote">
            <div class="quote-head">
                <Avatar user=author size=20 />
                <span class="name">{author.name}</span>
                <Verified user=author />
                <span class="muted">"@" {author.handle} " · " {move || { clock.0.get(); relative_time(created) }}</span>
            </div>
            <div class="quote-text">{post.text.to_string()}</div>
            {post.art.map(|a| view! { <ArtMedia art=a small=true /> })}
        </A>
    }
    .into_any()
}

/// The full post card used in feeds, threads and the focused post view.
#[component]
pub fn PostCard(post: Post, #[prop(optional)] focused: bool, #[prop(optional)] thread: bool) -> impl IntoView {
    let store = expect_context::<Store>();
    let clock = expect_context::<Clock>();
    let navigate = use_navigate();
    let Some(author) = user(post.author) else { return ().into_any() };

    let url = post_url(&post);
    let profile = format!("/{}", author.handle);
    let created = post.created;
    let menu_id = uid("post-menu");

    let open = {
        let url = url.clone();
        let navigate = navigate.clone();
        move |ev: web_sys::MouseEvent| {
            if focused || from_interactive(&ev) {
                return;
            }
            // Don't hijack text selection.
            if let Some(sel) = window().get_selection().ok().flatten() {
                if !sel.is_collapsed() {
                    return;
                }
            }
            navigate(&url, Default::default());
        }
    };

    let replying_to = post.reply_to_handle;
    let quoted = post.quote_of.and_then(|id| store.get(id));
    let mine = post.author == store.session.handle_untracked();
    let handle = author.handle;
    let post_id = post.id;

    let menu_items = if mine {
        let navigate = navigate.clone();
        view! {
            <m3e-menu-item class="danger" on:click=move |_| {
                store.delete(post_id);
                snackbar("Your post was deleted");
                if focused {
                    navigate("/", Default::default());
                }
            }>
                <m3e-icon slot="icon" name="delete"></m3e-icon>
                "Delete"
            </m3e-menu-item>
        }
        .into_any()
    } else {
        view! {
            <m3e-menu-item on:click=move |_| {
                let now = store.toggle_follow(handle);
                snackbar(&if now { format!("You followed @{handle}") } else { format!("You unfollowed @{handle}") });
            }>
                <m3e-icon slot="icon" name="person"></m3e-icon>
                {move || if store.is_following(handle) { format!("Unfollow @{handle}") } else { format!("Follow @{handle}") }}
            </m3e-menu-item>
            <m3e-menu-item on:click=move |_| snackbar(&format!("You won't see posts from @{handle} for a while"))>
                <m3e-icon slot="icon" name="visibility"></m3e-icon>
                "Not interested"
            </m3e-menu-item>
            <m3e-menu-item on:click=move |_| snackbar(&format!("@{handle} was blocked"))>
                <m3e-icon slot="icon" name="block"></m3e-icon>
                {format!("Block @{handle}")}
            </m3e-menu-item>
            <m3e-menu-item on:click=move |_| snackbar("Thanks. We'll review this post.")>
                <m3e-icon slot="icon" name="flag"></m3e-icon>
                "Report post"
            </m3e-menu-item>
        }
        .into_any()
    };

    let text = post.text.clone();
    let art = post.art;
    let views = post.views;
    let stats_post = post.clone();

    view! {
        <article class="post" class:focused=focused class:thread=thread on:click=open>
            <div class="post-gutter">
                <A href=crate::ui::href(&profile) attr:class="avatar-link"><Avatar user=author size=if focused { 48 } else { 40 } /></A>
                {thread.then(|| view! { <span class="thread-line"></span> })}
            </div>
            <div class="post-main">
                <div class="post-head">
                    <div class="post-who">
                        <A href=crate::ui::href(&profile) attr:class="name">{author.name}</A>
                        <Verified user=author />
                        <span class="muted handle">"@" {author.handle}</span>
                        {(!focused).then(|| view! {
                            <span class="muted dot">"·"</span>
                            <span class="muted time" title=full_time(created)>
                                {move || { clock.0.get(); relative_time(created) }}
                            </span>
                        })}
                    </div>
                    <m3e-icon-button class="post-more" size="extra-small" aria-label="More">
                        <m3e-icon name="more_horiz"></m3e-icon>
                        <m3e-menu-trigger for=menu_id.clone()></m3e-menu-trigger>
                    </m3e-icon-button>
                    <m3e-menu id=menu_id position-x="before">
                        {menu_items}
                        <m3e-menu-item on:click={
                            let url = url.clone();
                            move |_| { copy_to_clipboard(&format!("{}{}", origin(), url)); snackbar("Link copied to clipboard"); }
                        }>
                            <m3e-icon slot="icon" name="link"></m3e-icon>
                            "Copy link"
                        </m3e-menu-item>
                    </m3e-menu>
                </div>
                {replying_to.map(|h| view! {
                    <div class="replying muted">"Replying to " <A href=crate::ui::href(&format!("/{h}")) attr:class="mention">"@" {h}</A></div>
                })}
                <div class="post-text">{rich_text(&text)}</div>
                {art.map(|a| view! { <ArtMedia art=a /> })}
                {quoted.map(|q| view! { <QuoteCard post=q /> })}
                {focused.then(|| view! {
                    <div class="post-meta muted">
                        <span>{full_time(created)}</span>
                        <span>" · "</span>
                        <strong>{compact(views.max(1))}</strong>
                        " Views"
                    </div>
                    <FocusedStats post=stats_post />
                })}
                <ActionBar post=post.clone() />
            </div>
        </article>
    }
    .into_any()
}

#[component]
fn FocusedStats(post: Post) -> impl IntoView {
    let stat = |n: Signal<u32>, label: &'static str| {
        view! {
            <Show when=move || { n.get() > 0 }>
                <span><strong>{move || n.get().to_string()}</strong> " " {label}</span>
            </Show>
        }
    };
    let any = move || post.reposts.get() + post.likes.get() + post.bookmarked.get() as u32 > 0;
    view! {
        <Show when=any>
            <div class="focused-stats">
                {stat(post.reposts.into(), "Reposts")}
                {stat(post.likes.into(), "Likes")}
                {stat(Signal::derive(move || post.bookmarked.get() as u32), "Bookmark")}
            </div>
        </Show>
    }
}

/// Reads the `selected` property of the M3E toggle button that fired the event.
fn toggled_on(ev: &web_sys::Event) -> bool {
    ev.current_target()
        .and_then(|t| js_sys::Reflect::get(&t, &"selected".into()).ok())
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// A count that re-mounts when it changes, so CSS can animate the roll.
fn rolling(n: RwSignal<u32>) -> impl IntoView {
    move || {
        let v = n.get();
        view! { <span class="count roll">{compact(v)}</span> }
    }
}

#[component]
pub fn ActionBar(post: Post) -> impl IntoView {
    let compose = expect_context::<ComposeState>();
    let navigate = use_navigate();
    let repost_menu = uid("repost-menu");
    let id = post.id;
    let url = post_url(&post);

    // M3E toggle buttons flip their own `selected` state on click and then fire `change`,
    // so we read the new state from the element instead of flipping it ourselves.
    let store = expect_context::<Store>();
    let toggle_like = {
        let post = post.clone();
        move |ev: web_sys::Event| store.react(&post, Reaction::Like, toggled_on(&ev))
    };
    let toggle_repost = {
        let post = post.clone();
        move |_| {
            let on = !post.reposted.get_untracked();
            store.react(&post, Reaction::Repost, on);
            if on {
                snackbar("Reposted");
            }
        }
    };
    let toggle_bookmark = {
        let post = post.clone();
        move |ev: web_sys::Event| {
            let on = toggled_on(&ev);
            if on == post.bookmarked.get_untracked() {
                return;
            }
            store.react(&post, Reaction::Bookmark, on);
            if on {
                let navigate = navigate.clone();
                snackbar_action("Added to your Bookmarks", "View", move || {
                    navigate("/bookmarks", Default::default())
                });
            } else {
                snackbar("Removed from your Bookmarks");
            }
        }
    };
    let share = move |_| {
        copy_to_clipboard(&format!("{}{}", origin(), url));
        snackbar("Link copied to clipboard");
    };

    view! {
        <div class="actions" role="group" aria-label="Post actions">
            <div class="action reply">
                <m3e-icon-button size="small" aria-label="Reply" on:click=move |_| compose.open(ComposeMode::Reply(id))>
                    <m3e-icon name="chat_bubble"></m3e-icon>
                </m3e-icon-button>
                {rolling(post.replies)}
            </div>
            <div class="action repost" class:on=move || post.reposted.get()>
                <m3e-icon-button size="small" aria-label="Repost">
                    <m3e-icon name="repeat"></m3e-icon>
                    <m3e-menu-trigger for=repost_menu.clone()></m3e-menu-trigger>
                </m3e-icon-button>
                {rolling(post.reposts)}
                <m3e-menu id=repost_menu>
                    <m3e-menu-item on:click=toggle_repost>
                        <m3e-icon slot="icon" name="repeat"></m3e-icon>
                        {move || if post.reposted.get() { "Undo repost" } else { "Repost" }}
                    </m3e-menu-item>
                    <m3e-menu-item on:click=move |_| compose.open(ComposeMode::Quote(id))>
                        <m3e-icon slot="icon" name="format_quote"></m3e-icon>
                        "Quote"
                    </m3e-menu-item>
                </m3e-menu>
            </div>
            <div class="action like" class:on=move || post.liked.get()>
                <m3e-icon-button size="small" toggle selected=move || post.liked.get() aria-label="Like" on:change=toggle_like>
                    <m3e-icon name="favorite"></m3e-icon>
                </m3e-icon-button>
                {rolling(post.likes)}
            </div>
            <div class="action views">
                <m3e-icon class="views-icon" name="bar_chart"></m3e-icon>
                <span class="count">{compact(post.views)}</span>
            </div>
            <div class="action-end">
                <m3e-icon-button size="small" class="bookmark" toggle selected=move || post.bookmarked.get() aria-label="Bookmark" on:change=toggle_bookmark>
                    <m3e-icon name="bookmark"></m3e-icon>
                </m3e-icon-button>
                <m3e-icon-button size="small" aria-label="Share" on:click=share>
                    <m3e-icon name="ios_share"></m3e-icon>
                </m3e-icon-button>
            </div>
        </div>
    }
}

/// Feed list keyed by id; rows update in place through their own signals.
#[component]
pub fn Feed(#[prop(into)] posts: Signal<Vec<Post>>) -> impl IntoView {
    view! {
        <div class="feed">
            <For each=move || posts.get() key=|p| p.id children=move |p| view! { <PostCard post=p /> } />
        </div>
    }
}
