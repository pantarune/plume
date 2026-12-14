//! Mock data and the reactive app store. Everything lives in memory; there is no backend.

use std::collections::HashSet;
use std::sync::Arc;

use leptos::prelude::*;

/// A user account. Static seed data, so `&'static` everywhere keeps things cheap and `Copy`.
#[derive(Debug, PartialEq)]
pub struct User {
    pub handle: &'static str,
    pub name: &'static str,
    pub bio: &'static str,
    pub location: &'static str,
    pub website: &'static str,
    pub joined: &'static str,
    pub verified: bool,
    /// One of M3E's expressive shape names, used as the avatar mask.
    pub shape: &'static str,
    /// 0 = primary, 1 = secondary, 2 = tertiary container colour.
    pub tone: u8,
    pub followers: u32,
    pub following: u32,
}

pub const ME: &str = "plumedev";

pub static USERS: &[User] = &[
    User {
        handle: ME,
        name: "Plume Dev",
        bio: "Building a social client in Rust + WebAssembly with Material 3 Expressive. Shapes are a personality trait.",
        location: "İzmir",
        website: "github.com/leptos-rs/leptos",
        joined: "December 2026",
        verified: false,
        shape: "sunny",
        tone: 0,
        followers: 312,
        following: 3,
    },
    User {
        handle: "ferris",
        name: "Ferris",
        bio: "Unofficial crab. Borrow checker enjoyer. 🦀",
        location: "The stack",
        website: "rust-lang.org",
        joined: "May 2015",
        verified: true,
        shape: "9-sided-cookie",
        tone: 2,
        followers: 1_204_331,
        following: 87,
    },
    User {
        handle: "materialdesign",
        name: "Material Design",
        bio: "Fan account posting about shape, motion and colour systems.",
        location: "Everywhere",
        website: "m3.material.io",
        joined: "June 2014",
        verified: true,
        shape: "4-leaf-clover",
        tone: 1,
        followers: 412_908,
        following: 120,
    },
    User {
        handle: "gbj",
        name: "Leptos Weekly",
        bio: "News and tips about fine-grained reactivity on the web.",
        location: "Signals graph",
        website: "leptos.dev",
        joined: "October 2022",
        verified: true,
        shape: "flower",
        tone: 0,
        followers: 48_211,
        following: 402,
    },
    User {
        handle: "ayse_draws",
        name: "Ayşe Kaya",
        bio: "Illustrator. Motion design. Too many sketchbooks.",
        location: "İstanbul",
        website: "",
        joined: "March 2019",
        verified: false,
        shape: "puffy",
        tone: 2,
        followers: 8_904,
        following: 611,
    },
    User {
        handle: "niri_tips",
        name: "niri tips",
        bio: "Daily tips for the scrollable-tiling Wayland compositor.",
        location: "Wayland",
        website: "github.com/YaLTeR/niri",
        joined: "January 2024",
        verified: false,
        shape: "pill",
        tone: 1,
        followers: 22_480,
        following: 12,
    },
    User {
        handle: "museumnerd",
        name: "Museum Nerd",
        bio: "Archaeology, iconography and the stories objects tell.",
        location: "Ephesus, probably",
        website: "",
        joined: "August 2017",
        verified: false,
        shape: "arch",
        tone: 0,
        followers: 64_002,
        following: 845,
    },
    User {
        handle: "perfbook",
        name: "Perf Book",
        bio: "Cache lines, branch predictors and other things that make code fast.",
        location: "L1d",
        website: "",
        joined: "February 2020",
        verified: true,
        shape: "gem",
        tone: 1,
        followers: 130_550,
        following: 64,
    },
    User {
        handle: "tea_and_types",
        name: "Deniz",
        bio: "Type theory over çay.",
        location: "Ankara",
        website: "",
        joined: "July 2021",
        verified: false,
        shape: "ghost-ish",
        tone: 2,
        followers: 2_311,
        following: 198,
    },
];

pub fn user(handle: &str) -> Option<&'static User> {
    USERS.iter().find(|u| u.handle.eq_ignore_ascii_case(handle))
}

pub fn me() -> &'static User {
    user(ME).expect("current user exists")
}

/// Decorative "media" for a post: three expressive shapes composed on a tonal canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Art {
    pub shapes: [&'static str; 3],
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
    fn seed(id: u32, author: &'static str, minutes_ago: f64, text: &str, replies: u32, reposts: u32, likes: u32, views: u32) -> Self {
        Post {
            id,
            author,
            text: text.into(),
            created: now() - minutes_ago * 60_000.0,
            reply_to: None,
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
    fn art(mut self, shapes: [&'static str; 3]) -> Self {
        self.art = Some(Art { shapes });
        self
    }
    fn reply(mut self, to: u32) -> Self {
        self.reply_to = Some(to);
        self
    }
    fn quote(mut self, of: u32) -> Self {
        self.quote_of = Some(of);
        self
    }
    fn liked(self) -> Self {
        self.liked.set(true);
        self
    }
    fn bookmarked(self) -> Self {
        self.bookmarked.set(true);
        self
    }
}

pub fn now() -> f64 {
    js_sys::Date::now()
}

fn seed_posts() -> Vec<Post> {
    vec![
        Post::seed(1, "materialdesign", 4.0, "Expressive isn't decoration. Shape, motion and colour each carry meaning: a button that morphs when pressed tells you it heard you. Try tapping the shapes below 👇 #M3Expressive", 182, 940, 6_120, 211_000).art(["sunny", "4-sided-cookie", "flower"]),
        Post::seed(2, "gbj", 22.0, "Leptos tip: put signals *inside* your row structs. A <For> keyed by id then never re-renders the list — a like only touches one text node. #rustlang #leptos", 41, 230, 1_802, 52_300),
        Post::seed(3, "ferris", 47.0, "hot take: the borrow checker is just a very strict friend who wants you to be happy", 512, 3_204, 28_410, 1_302_000),
        Post::seed(4, "ayse_draws", 95.0, "New sketchbook spread: trying to draw only with the 35 Material shapes. Turns out a cookie and a clover make a pretty good cat.", 64, 310, 4_402, 88_000).art(["9-sided-cookie", "4-leaf-clover", "pill"]),
        Post::seed(5, "niri_tips", 130.0, "Tip: bind Mod+R to switch-preset-column-width and cycle 1/3, 1/2, 2/3 widths. Your ultrawide will thank you. #niri #wayland", 28, 150, 1_211, 31_000).bookmarked(),
        Post::seed(6, "museumnerd", 210.0, "Hermes carries a caduceus, wears winged sandals and a petasos. Once you know the attributes you can spot him on any vase from across the room. Iconography is basically pattern matching.", 97, 512, 7_380, 140_200).liked(),
        Post::seed(7, "perfbook", 300.0, "Your hashmap isn't slow. Your hash function is touching 3 cache lines per lookup. Measure before you rewrite.", 140, 1_904, 12_002, 402_000),
        Post::seed(8, ME, 420.0, "First post from Plume — a social client written in Rust, compiled to WebAssembly, wearing Material 3 Expressive. No React, no virtual DOM. @gbj you'd like this.", 3, 7, 42, 1_204),
        Post::seed(9, "tea_and_types", 600.0, "Every enum is a little proof that you thought about all the cases. Every `_ =>` is a tiny lie you tell your future self.", 33, 401, 3_900, 61_000),
        Post::seed(10, "materialdesign", 900.0, "Springs > curves. Motion that overshoots a little feels physical; motion that eases perfectly feels like a slideshow.", 76, 420, 5_030, 120_000),
        Post::seed(11, "ferris", 1_500.0, "Shipped a 200 KB wasm bundle today. The JS framework folks are taking it personally. #rustlang", 210, 1_100, 9_870, 310_000).quote(2),
        Post::seed(12, "ayse_draws", 2_800.0, "Colour palette of the week, generated from a single seed colour. Dynamic colour is cheating and I love it.", 18, 92, 1_660, 24_000).art(["burst", "gem", "arch"]),
        // Replies
        Post::seed(101, "ayse_draws", 3.0, "The cookie shape morph is so satisfying. Spent 5 minutes just tapping it.", 2, 1, 88, 2_000).reply(1),
        Post::seed(102, "perfbook", 2.0, "Expressive motion with springs is also cheaper to tune than hand-made cubic beziers. Fewer magic numbers.", 1, 4, 61, 1_800).reply(1),
        Post::seed(103, "ferris", 15.0, "this is the way 🦀", 0, 12, 340, 6_000).reply(2),
        Post::seed(104, "tea_and_types", 40.0, "Strict friends are the best friends.", 1, 3, 120, 2_500).reply(3),
        Post::seed(105, "gbj", 400.0, "Oh this is lovely. Fine-grained updates + web components is a great combo.", 0, 2, 30, 900).reply(8),
    ]
}

/// Templates used to "load more" older posts.
static OLDER: &[(&str, &str)] = &[
    (
        "perfbook",
        "Branch prediction is just the CPU guessing your if-statements. Make it easy to guess.",
    ),
    (
        "museumnerd",
        "Dionysos iconography checklist: thyrsus, kantharos, ivy wreath, a panther or two. Bonus points for maenads.",
    ),
    (
        "niri_tips",
        "You can name workspaces in niri and they stay put across monitor hotplugs. #niri",
    ),
    (
        "gbj",
        "Reminder: Memo<T> only notifies when the value actually changes. Great for derived UI state. #leptos",
    ),
    (
        "materialdesign",
        "Tonal palettes mean every colour role has a guaranteed contrast pair. Accessibility by construction.",
    ),
    (
        "tea_and_types",
        "Option<T> is the most loving type in any language. It tells you, gently, that something might not be there.",
    ),
    (
        "ayse_draws",
        "Animated the 'very-sunny' shape breathing in and out. It looks like it's laughing.",
    ),
    (
        "ferris",
        "cargo clippy -- -W clippy::pedantic   # for when you want to feel something",
    ),
];

/// Global, reactive app state.
#[derive(Clone, Copy)]
pub struct Store {
    pub posts: RwSignal<Vec<Post>>,
    pub following: RwSignal<HashSet<&'static str>>,
    next_id: StoredValue<u32>,
    older_cursor: StoredValue<usize>,
}

impl Store {
    pub fn new() -> Self {
        Store {
            posts: RwSignal::new(seed_posts()),
            following: RwSignal::new(["gbj", "materialdesign", "niri_tips"].into_iter().collect()),
            next_id: StoredValue::new(1_000),
            older_cursor: StoredValue::new(0),
        }
    }

    pub fn get(&self, id: u32) -> Option<Post> {
        self.posts.with(|ps| ps.iter().find(|p| p.id == id).cloned())
    }

    pub fn publish(&self, text: String, reply_to: Option<u32>, quote_of: Option<u32>, art: Option<Art>) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        let post = Post {
            id,
            author: ME,
            text: text.into(),
            created: now(),
            reply_to,
            quote_of,
            art,
            views: 0,
            replies: RwSignal::new(0),
            likes: RwSignal::new(0),
            liked: RwSignal::new(false),
            reposts: RwSignal::new(0),
            reposted: RwSignal::new(false),
            bookmarked: RwSignal::new(false),
        };
        if let Some(parent) = reply_to.and_then(|r| self.get(r)) {
            parent.replies.update(|n| *n += 1);
        }
        self.posts.update(|ps| ps.insert(0, post));
        id
    }

    pub fn delete(&self, id: u32) {
        if let Some(parent) = self.get(id).and_then(|p| p.reply_to).and_then(|r| self.get(r)) {
            parent.replies.update(|n| *n = n.saturating_sub(1));
        }
        self.posts.update(|ps| ps.retain(|p| p.id != id));
    }

    /// Appends a batch of older, generated posts (fake pagination).
    pub fn load_older(&self) {
        let oldest = self.posts.with(|ps| ps.iter().map(|p| p.created).fold(f64::MAX, f64::min));
        let mut cursor = self.older_cursor.get_value();
        let mut batch = Vec::new();
        for i in 0..4 {
            let (author, text) = OLDER[cursor % OLDER.len()];
            cursor += 1;
            let id = self.next_id.get_value();
            self.next_id.set_value(id + 1);
            let k = id.wrapping_mul(2_654_435_761);
            let mut p = Post::seed(id, author, 0.0, text, k % 60, k % 300, k % 3_000 + 20, k % 90_000 + 500);
            p.created = oldest - (i as f64 + 1.0) * 47.0 * 60_000.0;
            if cursor % 3 == 0 {
                p.art = Some(Art {
                    shapes: ["very-sunny", "pentagon", "heart"],
                });
            }
            batch.push(p);
        }
        self.older_cursor.set_value(cursor);
        self.posts.update(|ps| ps.extend(batch));
    }

    pub fn is_following(&self, handle: &str) -> bool {
        self.following.with(|f| f.contains(handle))
    }

    pub fn toggle_follow(&self, handle: &'static str) -> bool {
        let mut now_following = false;
        self.following.update(|f| {
            if !f.remove(handle) {
                f.insert(handle);
                now_following = true;
            }
        });
        now_following
    }
}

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

/// Notification feed (static).
pub struct Notice {
    pub kind: &'static str,
    pub who: &'static [&'static str],
    pub text: &'static str,
    pub post: Option<u32>,
}

pub static NOTICES: &[Notice] = &[
    Notice {
        kind: "like",
        who: &["gbj", "ayse_draws", "perfbook"],
        text: "liked your post",
        post: Some(8),
    },
    Notice {
        kind: "mention",
        who: &["gbj"],
        text: "replied to your post",
        post: Some(105),
    },
    Notice {
        kind: "follow",
        who: &["tea_and_types", "museumnerd"],
        text: "followed you",
        post: None,
    },
    Notice {
        kind: "repost",
        who: &["ferris"],
        text: "reposted your post",
        post: Some(8),
    },
    Notice {
        kind: "like",
        who: &["niri_tips"],
        text: "liked your post",
        post: Some(8),
    },
];

pub static TRENDS: &[(&str, &str, &str)] = &[
    ("Technology · Trending", "#M3Expressive", "18.2K posts"),
    ("Programming", "#rustlang", "42.9K posts"),
    ("Trending in Türkiye", "#İzmir", "9,120 posts"),
    ("Web", "WebAssembly", "12.4K posts"),
    ("Linux · Trending", "#niri", "3,402 posts"),
    ("Art", "Iconography", "1,980 posts"),
];

// ---------- formatting helpers ----------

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

pub fn relative_time(created: f64) -> String {
    let secs = ((now() - created) / 1000.0).max(0.0) as u64;
    match secs {
        0..=9 => "now".into(),
        10..=59 => format!("{secs}s"),
        60..=3_599 => format!("{}m", secs / 60),
        3_600..=86_399 => format!("{}h", secs / 3_600),
        _ => {
            let d = js_sys::Date::new(&created.into());
            let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            format!("{} {}", months[d.get_month() as usize], d.get_date())
        }
    }
}

pub fn full_time(created: f64) -> String {
    let d = js_sys::Date::new(&created.into());
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (h, m) = (d.get_hours(), d.get_minutes());
    let (h12, ampm) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    format!(
        "{h12}:{m:02} {ampm} · {} {}, {}",
        months[d.get_month() as usize],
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
