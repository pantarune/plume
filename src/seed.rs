//! Plain seed data shared by the client (demo mode) and the server (first-run database seed).
//! No Leptos or browser types in here, so both binaries can compile it.

/// A user profile. Seed users are `'static`; users from the backend are interned to `'static`
/// on the client (see `data::intern_user`), so `&'static User` works everywhere.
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

/// The signed-in user in demo mode.
pub const DEMO_USER: &str = "plumedev";

#[rustfmt::skip]
pub static USERS: &[User] = &[
    User { handle: DEMO_USER, name: "Plume Dev", bio: "Building a social client in Rust + WebAssembly with Material 3 Expressive. Shapes are a personality trait.", location: "İzmir", website: "github.com/leptos-rs/leptos", joined: "December 2026", verified: false, shape: "sunny", tone: 0, followers: 312, following: 3 },
    User { handle: "ferris", name: "Ferris", bio: "Unofficial crab. Borrow checker enjoyer. 🦀", location: "The stack", website: "rust-lang.org", joined: "May 2015", verified: true, shape: "9-sided-cookie", tone: 2, followers: 1_204_331, following: 87 },
    User { handle: "materialdesign", name: "Material Design", bio: "Fan account posting about shape, motion and colour systems.", location: "Everywhere", website: "m3.material.io", joined: "June 2014", verified: true, shape: "4-leaf-clover", tone: 1, followers: 412_908, following: 120 },
    User { handle: "gbj", name: "Leptos Weekly", bio: "News and tips about fine-grained reactivity on the web.", location: "Signals graph", website: "leptos.dev", joined: "October 2022", verified: true, shape: "flower", tone: 0, followers: 48_211, following: 402 },
    User { handle: "ayse_draws", name: "Ayşe Kaya", bio: "Illustrator. Motion design. Too many sketchbooks.", location: "İstanbul", website: "", joined: "March 2019", verified: false, shape: "puffy", tone: 2, followers: 8_904, following: 611 },
    User { handle: "niri_tips", name: "niri tips", bio: "Daily tips for the scrollable-tiling Wayland compositor.", location: "Wayland", website: "github.com/YaLTeR/niri", joined: "January 2024", verified: false, shape: "pill", tone: 1, followers: 22_480, following: 12 },
    User { handle: "museumnerd", name: "Museum Nerd", bio: "Archaeology, iconography and the stories objects tell.", location: "Ephesus, probably", website: "", joined: "August 2017", verified: false, shape: "arch", tone: 0, followers: 64_002, following: 845 },
    User { handle: "perfbook", name: "Perf Book", bio: "Cache lines, branch predictors and other things that make code fast.", location: "L1d", website: "", joined: "February 2020", verified: true, shape: "gem", tone: 1, followers: 130_550, following: 64 },
    User { handle: "tea_and_types", name: "Deniz", bio: "Type theory over çay.", location: "Ankara", website: "", joined: "July 2021", verified: false, shape: "ghost-ish", tone: 2, followers: 2_311, following: 198 },
];

/// Accounts the demo user follows at start.
pub const DEMO_FOLLOWING: &[&str] = &["gbj", "materialdesign", "niri_tips"];

pub struct SeedPost {
    pub id: u32,
    pub author: &'static str,
    pub minutes_ago: f64,
    pub text: &'static str,
    pub replies: u32,
    pub reposts: u32,
    pub likes: u32,
    pub views: u32,
    pub art: Option<[&'static str; 3]>,
    pub reply_to: Option<u32>,
    pub quote_of: Option<u32>,
    /// Demo-mode only: starts liked / bookmarked by the demo user.
    pub liked: bool,
    pub bookmarked: bool,
}

const fn p(
    id: u32,
    author: &'static str,
    minutes_ago: f64,
    text: &'static str,
    replies: u32,
    reposts: u32,
    likes: u32,
    views: u32,
) -> SeedPost {
    SeedPost {
        id,
        author,
        minutes_ago,
        text,
        replies,
        reposts,
        likes,
        views,
        art: None,
        reply_to: None,
        quote_of: None,
        liked: false,
        bookmarked: false,
    }
}

#[rustfmt::skip]
pub static SEED_POSTS: &[SeedPost] = &[
    SeedPost { art: Some(["sunny", "4-sided-cookie", "flower"]), ..p(1, "materialdesign", 4.0, "Expressive isn't decoration. Shape, motion and colour each carry meaning: a button that morphs when pressed tells you it heard you. Try tapping the shapes below 👇 #M3Expressive", 182, 940, 6_120, 211_000) },
    p(2, "gbj", 22.0, "Leptos tip: put signals *inside* your row structs. A <For> keyed by id then never re-renders the list — a like only touches one text node. #rustlang #leptos", 41, 230, 1_802, 52_300),
    p(3, "ferris", 47.0, "hot take: the borrow checker is just a very strict friend who wants you to be happy", 512, 3_204, 28_410, 1_302_000),
    SeedPost { art: Some(["9-sided-cookie", "4-leaf-clover", "pill"]), ..p(4, "ayse_draws", 95.0, "New sketchbook spread: trying to draw only with the 35 Material shapes. Turns out a cookie and a clover make a pretty good cat.", 64, 310, 4_402, 88_000) },
    SeedPost { bookmarked: true, ..p(5, "niri_tips", 130.0, "Tip: bind Mod+R to switch-preset-column-width and cycle 1/3, 1/2, 2/3 widths. Your ultrawide will thank you. #niri #wayland", 28, 150, 1_211, 31_000) },
    SeedPost { liked: true, ..p(6, "museumnerd", 210.0, "Hermes carries a caduceus, wears winged sandals and a petasos. Once you know the attributes you can spot him on any vase from across the room. Iconography is basically pattern matching.", 97, 512, 7_380, 140_200) },
    p(7, "perfbook", 300.0, "Your hashmap isn't slow. Your hash function is touching 3 cache lines per lookup. Measure before you rewrite.", 140, 1_904, 12_002, 402_000),
    p(8, DEMO_USER, 420.0, "First post from Plume — a social client written in Rust, compiled to WebAssembly, wearing Material 3 Expressive. No React, no virtual DOM. @gbj you'd like this.", 3, 7, 42, 1_204),
    p(9, "tea_and_types", 600.0, "Every enum is a little proof that you thought about all the cases. Every `_ =>` is a tiny lie you tell your future self.", 33, 401, 3_900, 61_000),
    p(10, "materialdesign", 900.0, "Springs > curves. Motion that overshoots a little feels physical; motion that eases perfectly feels like a slideshow.", 76, 420, 5_030, 120_000),
    SeedPost { quote_of: Some(2), ..p(11, "ferris", 1_500.0, "Shipped a 200 KB wasm bundle today. The JS framework folks are taking it personally. #rustlang", 210, 1_100, 9_870, 310_000) },
    SeedPost { art: Some(["burst", "gem", "arch"]), ..p(12, "ayse_draws", 2_800.0, "Colour palette of the week, generated from a single seed colour. Dynamic colour is cheating and I love it.", 18, 92, 1_660, 24_000) },
    // Replies
    SeedPost { reply_to: Some(1), ..p(101, "ayse_draws", 3.0, "The cookie shape morph is so satisfying. Spent 5 minutes just tapping it.", 2, 1, 88, 2_000) },
    SeedPost { reply_to: Some(1), ..p(102, "perfbook", 2.0, "Expressive motion with springs is also cheaper to tune than hand-made cubic beziers. Fewer magic numbers.", 1, 4, 61, 1_800) },
    SeedPost { reply_to: Some(2), ..p(103, "ferris", 15.0, "this is the way 🦀", 0, 12, 340, 6_000) },
    SeedPost { reply_to: Some(3), ..p(104, "tea_and_types", 40.0, "Strict friends are the best friends.", 1, 3, 120, 2_500) },
    SeedPost { reply_to: Some(8), ..p(105, "gbj", 400.0, "Oh this is lovely. Fine-grained updates + web components is a great combo.", 0, 2, 30, 900) },
];

/// Templates used to "load more" older posts in demo mode.
pub static OLDER: &[(&str, &str)] = &[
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

/// Demo-mode notifications.
pub struct SeedNotice {
    pub kind: &'static str,
    pub who: &'static [&'static str],
    pub text: &'static str,
    pub post: Option<u32>,
}

pub static NOTICES: &[SeedNotice] = &[
    SeedNotice {
        kind: "like",
        who: &["gbj", "ayse_draws", "perfbook"],
        text: "liked your post",
        post: Some(8),
    },
    SeedNotice {
        kind: "mention",
        who: &["gbj"],
        text: "replied to your post",
        post: Some(105),
    },
    SeedNotice {
        kind: "follow",
        who: &["tea_and_types", "museumnerd"],
        text: "followed you",
        post: None,
    },
    SeedNotice {
        kind: "repost",
        who: &["ferris"],
        text: "reposted your post",
        post: Some(8),
    },
    SeedNotice {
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

/// Every M3E shape name Plume uses for avatars and art. Values from the network are matched
/// against this list, which also turns them into `&'static str`.
pub static SHAPES: &[&str] = &[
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
    "puffy",
    "6-sided-cookie",
    "7-sided-cookie",
    "12-sided-cookie",
    "8-leaf-clover",
    "circle",
    "diamond",
    "boom",
    "soft-boom",
    "fan",
    "slanted",
    "triangle",
    "square",
    "semicircle",
    "arrow",
    "bun",
];

pub fn shape_name(name: &str) -> Option<&'static str> {
    SHAPES.iter().copied().find(|s| *s == name)
}

/// Shapes new accounts can get as their avatar.
pub static AVATAR_SHAPES: &[&str] = &[
    "sunny",
    "9-sided-cookie",
    "4-leaf-clover",
    "flower",
    "puffy",
    "pill",
    "arch",
    "gem",
    "ghost-ish",
    "soft-burst",
    "very-sunny",
    "6-sided-cookie",
    "puffy-diamond",
];

pub const MAX_CHARS: usize = 280;
