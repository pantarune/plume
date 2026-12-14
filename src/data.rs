//! Client-side data: the reactive post cache, users, the signed-in session and theme prefs.
//!
//! Two modes, chosen at build time:
//! - demo (default): everything lives in memory, seeded from `seed.rs` (the GitHub Pages build).
//! - backend (`PLUME_BACKEND=1`): pages fetch from the Axum server and merge results into the
//!   same cache; changes apply optimistically and are then sent to the server.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, NoticeDto, PostDto, ProfileDto, UserDto};
use crate::seed::{DEMO_FOLLOWING, NOTICES, OLDER, SEED_POSTS, shape_name};
pub use crate::seed::{DEMO_USER, MAX_CHARS, TRENDS, USERS, User};
use crate::ui::snackbar;

/// True when built with `PLUME_BACKEND=1` (the Fly.io build).
pub const BACKEND: bool = option_env!("PLUME_BACKEND").is_some();

pub fn now() -> f64 {
    js_sys::Date::now()
}

/// Human-readable message from a server function error.
pub fn error_text(e: ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m,
        ServerFnError::Request(_) | ServerFnError::Response(_) => "Can't reach the server. Check your connection.".into(),
        other => other.to_string(),
    }
}

// ---------------- users ----------------

thread_local! {
    /// Users that arrived from the server. Leaked once per account so `&'static User` works
    /// everywhere; the set is bounded by the accounts this tab has seen.
    static INTERNED: RefCell<Vec<&'static User>> = const { RefCell::new(Vec::new()) };
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

pub fn user(handle: &str) -> Option<&'static User> {
    INTERNED
        .with(|i| i.borrow().iter().copied().find(|u| u.handle.eq_ignore_ascii_case(handle)))
        .or_else(|| {
            (!BACKEND)
                .then(|| USERS.iter().find(|u| u.handle.eq_ignore_ascii_case(handle)))
                .flatten()
        })
}

/// Returns the `'static` user for a server record, creating it on first sight.
pub fn intern_user(dto: &UserDto) -> &'static User {
    if let Some(u) = INTERNED.with(|i| i.borrow().iter().copied().find(|u| u.handle == dto.handle)) {
        return u;
    }
    let u: &'static User = Box::leak(Box::new(User {
        handle: leak(&dto.handle),
        name: leak(&dto.name),
        bio: leak(&dto.bio),
        location: leak(&dto.location),
        website: leak(&dto.website),
        joined: leak(&dto.joined),
        verified: dto.verified,
        shape: shape_name(&dto.shape).unwrap_or("circle"),
        tone: dto.tone,
        followers: dto.followers,
        following: dto.following,
    }));
    INTERNED.with(|i| i.borrow_mut().push(u));
    u
}

/// The signed-in account (always the demo user in demo mode).
#[derive(Clone, Copy)]
pub struct Session {
    pub user: RwSignal<Option<&'static User>>,
    /// False until the backend has answered "who am I?".
    pub ready: RwSignal<bool>,
}

impl Session {
    pub fn handle(&self) -> &'static str {
        self.user.get().map(|u| u.handle).unwrap_or("")
    }
    pub fn handle_untracked(&self) -> &'static str {
        self.user.get_untracked().map(|u| u.handle).unwrap_or("")
    }
}

// ---------------- posts ----------------

/// Decorative "media" for a post: three expressive shapes composed on a tonal canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Art {
    pub shapes: [&'static str; 3],
}

impl Art {
    fn from_names(names: &[String]) -> Option<Art> {
        let s: Vec<&'static str> = names.iter().filter_map(|n| shape_name(n)).collect();
        (s.len() == 3).then(|| Art {
            shapes: [s[0], s[1], s[2]],
        })
    }
}

pub fn next_shape(current: &str) -> &'static str {
    let names = [
        "sunny",
        "4-sided-cookie",
        "flower",
        "burst",
        "pentagon",
        "pill",
        "heart",
        "gem",
        "4-leaf-clover",
        "9-sided-cookie",
        "soft-burst",
        "arch",
        "puffy-diamond",
        "ghost-ish",
        "very-sunny",
        "oval",
    ];
    let i = names.iter().position(|n| *n == current).unwrap_or(0);
    names[(i + 5) % names.len()]
}

/// A post. Text and metadata are immutable; the counters people interact with are signals,
/// so a `<For>` row can update in place without re-rendering the list.
#[derive(Clone)]
pub struct Post {
    pub id: u32,
    pub author: &'static str,
    pub text: Arc<str>,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub reply_to: Option<u32>,
    pub reply_to_handle: Option<&'static str>,
    pub quote_of: Option<u32>,
    pub art: Option<Art>,
    pub views: u32,
    pub replies: RwSignal<u32>,
    pub likes: RwSignal<u32>,
    pub liked: RwSignal<bool>,
    pub reposts: RwSignal<u32>,
    pub reposted: RwSignal<bool>,
    pub bookmarked: RwSignal<bool>,
}

impl Post {
    #[allow(clippy::too_many_arguments)]
    fn new(id: u32, author: &'static str, text: &str, created: f64, views: u32, replies: u32, reposts: u32, likes: u32) -> Self {
        Post {
            id,
            author,
            text: text.into(),
            created,
            reply_to: None,
            reply_to_handle: None,
            quote_of: None,
            art: None,
            views,
            replies: RwSignal::new(replies),
            likes: RwSignal::new(likes),
            liked: RwSignal::new(false),
            reposts: RwSignal::new(reposts),
            reposted: RwSignal::new(false),
            bookmarked: RwSignal::new(false),
        }
    }

    fn from_dto(d: &PostDto) -> Self {
        let author = intern_user(&d.author).handle;
        let mut p = Post::new(d.id, author, &d.text, d.created, d.views, d.replies, d.reposts, d.likes);
        p.reply_to = d.reply_to;
        p.reply_to_handle = d
            .reply_to_handle
            .as_deref()
            .map(|h| user(h).map(|u| u.handle).unwrap_or_else(|| leak(h)));
        p.quote_of = d.quote_of;
        p.art = d.art.as_deref().and_then(Art::from_names);
        p.liked.set(d.liked);
        p.reposted.set(d.reposted);
        p.bookmarked.set(d.bookmarked);
        p
    }

    /// Refreshes counters from a newer server copy.
    fn update_from(&self, d: &PostDto) {
        self.replies.set(d.replies);
        self.likes.set(d.likes);
        self.liked.set(d.liked);
        self.reposts.set(d.reposts);
        self.reposted.set(d.reposted);
        self.bookmarked.set(d.bookmarked);
    }
}

fn seed_posts() -> Vec<Post> {
    let now = now();
    SEED_POSTS
        .iter()
        .map(|s| {
            let mut p = Post::new(
                s.id,
                s.author,
                s.text,
                now - s.minutes_ago * 60_000.0,
                s.views,
                s.replies,
                s.reposts,
                s.likes,
            );
            p.reply_to = s.reply_to;
            p.reply_to_handle = s.reply_to.and_then(|r| SEED_POSTS.iter().find(|x| x.id == r)).map(|x| x.author);
            p.quote_of = s.quote_of;
            p.art = s.art.map(|shapes| Art { shapes });
            p.liked.set(s.liked);
            p.bookmarked.set(s.bookmarked);
            p
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Reaction {
    Like,
    Repost,
    Bookmark,
}

impl Reaction {
    fn name(self) -> &'static str {
        match self {
            Reaction::Like => "like",
            Reaction::Repost => "repost",
            Reaction::Bookmark => "bookmark",
        }
    }
    fn signals(self, p: &Post) -> (RwSignal<bool>, Option<RwSignal<u32>>) {
        match self {
            Reaction::Like => (p.liked, Some(p.likes)),
            Reaction::Repost => (p.reposted, Some(p.reposts)),
            Reaction::Bookmark => (p.bookmarked, None),
        }
    }
}

/// Global, reactive app state.
#[derive(Clone, Copy)]
pub struct Store {
    pub posts: RwSignal<Vec<Post>>,
    pub following: RwSignal<HashSet<&'static str>>,
    pub session: Session,
    next_id: StoredValue<u32>,
    older_cursor: StoredValue<usize>,
}

impl Store {
    pub fn new() -> Self {
        let session = Session {
            user: RwSignal::new(None),
            ready: RwSignal::new(false),
        };
        let store = Store {
            posts: RwSignal::new(if BACKEND { vec![] } else { seed_posts() }),
            following: RwSignal::new(if BACKEND {
                HashSet::new()
            } else {
                DEMO_FOLLOWING.iter().copied().collect()
            }),
            session,
            next_id: StoredValue::new(1_000),
            older_cursor: StoredValue::new(0),
        };
        if BACKEND {
            spawn_local(async move {
                match api::whoami().await {
                    Ok(me) => store.sign_in(me),
                    Err(e) => snackbar(&error_text(e)),
                }
                session.ready.set(true);
            });
        } else {
            session.user.set(USERS.iter().find(|u| u.handle == DEMO_USER));
            session.ready.set(true);
        }
        store
    }

    pub fn sign_in(&self, me: Option<api::MeDto>) {
        match me {
            Some(me) => {
                let u = intern_user(&me.user);
                let follows = me
                    .following
                    .iter()
                    .map(|h| user(h).map(|u| u.handle).unwrap_or_else(|| leak(h)))
                    .collect();
                self.following.set(follows);
                self.session.user.set(Some(u));
            }
            None => {
                self.session.user.set(None);
                self.following.set(HashSet::new());
                self.posts.set(vec![]);
            }
        }
    }

    /// Reactive lookup (re-runs when the cache changes).
    pub fn get(&self, id: u32) -> Option<Post> {
        self.posts.with(|ps| ps.iter().find(|p| p.id == id).cloned())
    }

    pub fn get_untracked(&self, id: u32) -> Option<Post> {
        self.posts.with_untracked(|ps| ps.iter().find(|p| p.id == id).cloned())
    }

    /// Adds or refreshes posts from the server (quoted posts included).
    pub fn merge(&self, dtos: &[PostDto]) {
        let mut flat: Vec<&PostDto> = Vec::new();
        for d in dtos {
            if let Some(q) = &d.quote {
                flat.push(q);
            }
            flat.push(d);
        }
        let mut fresh = Vec::new();
        self.posts.with_untracked(|ps| {
            for d in flat {
                match ps.iter().find(|p| p.id == d.id) {
                    Some(existing) => existing.update_from(d),
                    None if !fresh.iter().any(|p: &Post| p.id == d.id) => fresh.push(Post::from_dto(d)),
                    None => {}
                }
            }
        });
        if !fresh.is_empty() {
            self.posts.update(|ps| ps.extend(fresh));
        }
    }

    /// Fetches a feed from the backend into the cache. No-op in demo mode.
    pub async fn fetch(&self, kind: &str, arg: Option<String>) -> Result<(), String> {
        if !BACKEND {
            return Ok(());
        }
        let posts = api::list_posts(kind.to_string(), arg, None).await.map_err(error_text)?;
        self.merge(&posts);
        Ok(())
    }

    pub async fn fetch_thread(&self, id: u32) -> Result<(), String> {
        if !BACKEND {
            return Ok(());
        }
        let posts = api::get_thread(id).await.map_err(error_text)?;
        self.merge(&posts);
        Ok(())
    }

    pub async fn publish(&self, text: String, reply_to: Option<u32>, quote_of: Option<u32>, art: Option<Art>) -> Result<u32, String> {
        if BACKEND {
            let art_param = art.map(|a| a.shapes.join(","));
            let dto = api::create_post(text, reply_to, quote_of, art_param).await.map_err(error_text)?;
            self.merge(std::slice::from_ref(&dto));
            if let Some(parent) = reply_to.and_then(|r| self.get_untracked(r)) {
                parent.replies.update(|n| *n += 1);
            }
            return Ok(dto.id);
        }
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        let me = self.session.handle_untracked();
        let mut post = Post::new(id, me, &text, now(), 0, 0, 0, 0);
        post.reply_to = reply_to;
        post.reply_to_handle = reply_to.and_then(|r| self.get_untracked(r)).map(|p| p.author);
        post.quote_of = quote_of;
        post.art = art;
        if let Some(parent) = reply_to.and_then(|r| self.get_untracked(r)) {
            parent.replies.update(|n| *n += 1);
        }
        self.posts.update(|ps| ps.insert(0, post));
        Ok(id)
    }

    pub fn delete(&self, id: u32) {
        let parent = self.get_untracked(id).and_then(|p| p.reply_to).and_then(|r| self.get_untracked(r));
        if let Some(parent) = parent {
            parent.replies.update(|n| *n = n.saturating_sub(1));
        }
        self.posts.update(|ps| ps.retain(|p| p.id != id));
        if BACKEND {
            spawn_local(async move {
                if let Err(e) = api::delete_post(id).await {
                    snackbar(&error_text(e));
                }
            });
        }
    }

    /// Like / repost / bookmark: updates the UI now, then syncs (reverting if the server refuses).
    pub fn react(&self, post: &Post, kind: Reaction, on: bool) {
        let (flag, count) = kind.signals(post);
        if flag.get_untracked() == on {
            return;
        }
        flag.set(on);
        if let Some(c) = count {
            c.update(|n| *n = if on { *n + 1 } else { n.saturating_sub(1) });
        }
        if BACKEND {
            let id = post.id;
            spawn_local(async move {
                match api::set_reaction(id, kind.name().to_string(), on).await {
                    Ok(n) => {
                        if let Some(c) = count {
                            c.set(n);
                        }
                    }
                    Err(e) => {
                        flag.set(!on);
                        if let Some(c) = count {
                            c.update(|n| *n = if on { n.saturating_sub(1) } else { *n + 1 });
                        }
                        snackbar(&error_text(e));
                    }
                }
            });
        }
    }

    /// Appends a batch of older posts (generated in demo mode, fetched from the server otherwise).
    pub async fn load_older(&self) -> Result<(), String> {
        let oldest = self.posts.with_untracked(|ps| {
            ps.iter()
                .filter(|p| p.reply_to.is_none())
                .map(|p| p.created)
                .fold(f64::MAX, f64::min)
        });
        if BACKEND {
            let before = (oldest < f64::MAX).then_some(oldest);
            let posts = api::list_posts("for_you".into(), None, before).await.map_err(error_text)?;
            if posts.is_empty() {
                return Err("You're all caught up.".into());
            }
            self.merge(&posts);
            return Ok(());
        }
        let mut cursor = self.older_cursor.get_value();
        let mut batch = Vec::new();
        for i in 0..4 {
            let (author, text) = OLDER[cursor % OLDER.len()];
            cursor += 1;
            let id = self.next_id.get_value();
            self.next_id.set_value(id + 1);
            let k = id.wrapping_mul(2_654_435_761);
            let mut p = Post::new(
                id,
                author,
                text,
                oldest - (i as f64 + 1.0) * 47.0 * 60_000.0,
                k % 90_000 + 500,
                k % 60,
                k % 300,
                k % 3_000 + 20,
            );
            if cursor % 3 == 0 {
                p.art = Some(Art {
                    shapes: ["very-sunny", "pentagon", "heart"],
                });
            }
            batch.push(p);
        }
        self.older_cursor.set_value(cursor);
        self.posts.update(|ps| ps.extend(batch));
        Ok(())
    }

    pub fn is_following(&self, handle: &str) -> bool {
        self.following.with(|f| f.contains(handle))
    }

    /// Follows or unfollows; returns the new state.
    pub fn toggle_follow(&self, handle: &'static str) -> bool {
        let mut now_following = false;
        self.following.update(|f| {
            if !f.remove(handle) {
                f.insert(handle);
                now_following = true;
            }
        });
        if BACKEND {
            let following = self.following;
            spawn_local(async move {
                if let Err(e) = api::set_follow(handle.to_string(), now_following).await {
                    following.update(|f| {
                        if now_following {
                            f.remove(handle);
                        } else {
                            f.insert(handle);
                        }
                    });
                    snackbar(&error_text(e));
                }
            });
        }
        now_following
    }
}

// ---------------- people & notifications ----------------

/// Follower counts etc. for a profile header.
#[derive(Clone, Copy, PartialEq)]
pub struct ProfileStats {
    pub followers: u32,
    pub following: u32,
    pub posts: u32,
}

pub async fn load_profile(store: Store, handle: String) -> Result<Option<(&'static User, ProfileStats)>, String> {
    if !BACKEND {
        return Ok(user(&handle).map(|u| {
            let posts = store
                .posts
                .with_untracked(|ps| ps.iter().filter(|p| p.author == u.handle).count() as u32);
            (
                u,
                ProfileStats {
                    followers: u.followers,
                    following: u.following,
                    posts,
                },
            )
        }));
    }
    let Some(ProfileDto {
        user: dto,
        followers,
        following,
        is_following,
        posts,
    }) = api::get_profile(handle).await.map_err(error_text)?
    else {
        return Ok(None);
    };
    let u = intern_user(&dto);
    store.following.update(|f| {
        if is_following {
            f.insert(u.handle);
        } else {
            f.remove(u.handle);
        }
    });
    Ok(Some((
        u,
        ProfileStats {
            followers,
            following,
            posts,
        },
    )))
}

/// People search; an empty query returns follow suggestions.
pub async fn find_people(query: String) -> Vec<&'static User> {
    if BACKEND {
        return api::find_users(query)
            .await
            .map(|us| us.iter().map(intern_user).collect())
            .unwrap_or_default();
    }
    let q = query.trim().trim_start_matches('@').to_lowercase();
    USERS
        .iter()
        .filter(|u| u.handle != DEMO_USER)
        .filter(|u| {
            if q.is_empty() {
                !DEMO_FOLLOWING.contains(&u.handle)
            } else {
                u.handle.contains(&q) || u.name.to_lowercase().contains(&q)
            }
        })
        .take(if q.is_empty() { 3 } else { 20 })
        .collect()
}

#[derive(Clone)]
pub struct NoticeView {
    pub kind: String,
    pub who: Vec<&'static User>,
    pub text: String,
    pub post: Option<u32>,
}

pub async fn load_notices(store: Store) -> Result<Vec<NoticeView>, String> {
    if !BACKEND {
        return Ok(NOTICES
            .iter()
            .map(|n| NoticeView {
                kind: n.kind.into(),
                who: n.who.iter().filter_map(|h| user(h)).collect(),
                text: n.text.into(),
                post: n.post,
            })
            .collect());
    }
    let notices: Vec<NoticeDto> = api::notifications().await.map_err(error_text)?;
    let posts: Vec<PostDto> = notices.iter().filter_map(|n| n.post.clone()).collect();
    store.merge(&posts);
    Ok(notices
        .into_iter()
        .map(|n| NoticeView {
            who: n.who.iter().map(intern_user).collect(),
            post: n.post.map(|p| p.id),
            kind: n.kind,
            text: n.text,
        })
        .collect())
}

// ---------------- theme ----------------

/// Theme preferences, persisted to localStorage.
#[derive(Clone, Copy)]
pub struct ThemePrefs {
    pub seed: RwSignal<String>,
    pub scheme: RwSignal<String>,
    pub variant: RwSignal<String>,
    pub motion: RwSignal<String>,
}

pub const SEEDS: &[(&str, &str)] = &[
    ("#6750A4", "Violet"),
    ("#1D9BF0", "Sky"),
    ("#00897B", "Teal"),
    ("#E8590C", "Ember"),
    ("#C2185B", "Berry"),
    ("#7CB342", "Moss"),
];

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn load(key: &str, default: &str) -> String {
    storage()
        .and_then(|s| s.get_item(key).ok().flatten())
        .unwrap_or_else(|| default.to_string())
}

impl ThemePrefs {
    pub fn load() -> Self {
        let prefs = ThemePrefs {
            seed: RwSignal::new(load("plume.seed", "#6750A4")),
            scheme: RwSignal::new(load("plume.scheme", "auto")),
            variant: RwSignal::new(load("plume.variant", "expressive")),
            motion: RwSignal::new(load("plume.motion", "expressive")),
        };
        for (key, sig) in [
            ("plume.seed", prefs.seed),
            ("plume.scheme", prefs.scheme),
            ("plume.variant", prefs.variant),
            ("plume.motion", prefs.motion),
        ] {
            Effect::new(move |_| {
                let v = sig.get();
                if let Some(s) = storage() {
                    let _ = s.set_item(key, &v);
                }
            });
        }
        prefs
    }
}

// ---------------- formatting helpers ----------------

pub fn compact(n: u32) -> String {
    match n {
        0 => String::new(),
        1..=9_999 => n.to_string(),
        10_000..=999_999 => trim(format!("{:.1}", n as f64 / 1_000.0)) + "K",
        _ => trim(format!("{:.1}", n as f64 / 1_000_000.0)) + "M",
    }
}

fn trim(s: String) -> String {
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn relative_time(created: f64) -> String {
    let secs = ((now() - created) / 1000.0).max(0.0) as u64;
    match secs {
        0..=9 => "now".into(),
        10..=59 => format!("{secs}s"),
        60..=3_599 => format!("{}m", secs / 60),
        3_600..=86_399 => format!("{}h", secs / 3_600),
        _ => {
            let d = js_sys::Date::new(&created.into());
            format!("{} {}", MONTHS[d.get_month() as usize], d.get_date())
        }
    }
}

pub fn full_time(created: f64) -> String {
    let d = js_sys::Date::new(&created.into());
    let (h, m) = (d.get_hours(), d.get_minutes());
    let (h12, ampm) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!(
        "{h12}:{m:02} {ampm} · {} {}, {}",
        MONTHS[d.get_month() as usize],
        d.get_date(),
        d.get_full_year()
    )
}

pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}
