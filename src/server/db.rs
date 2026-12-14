//! SQLite storage, accounts and sessions. Every server function in `api.rs` ends up here.

use std::fmt::Display;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::{HeaderMap, HeaderValue, header};
use leptos::prelude::*;
use sqlx::{FromRow, SqlitePool};

use crate::api::{MeDto, NoticeDto, PostDto, ProfileDto, UserDto};
use crate::seed::{self, AVATAR_SHAPES, MAX_CHARS, SEED_POSTS, USERS};

static POOL: OnceLock<SqlitePool> = OnceLock::new();

pub fn init(pool: SqlitePool) {
    POOL.set(pool).expect("db initialised once");
}

fn pool() -> &'static SqlitePool {
    POOL.get().expect("db initialised")
}

const SESSION_COOKIE: &str = "plume_session";
const SESSION_DAYS: i64 = 30;
const PAGE: i64 = 30;

// ---------------- errors ----------------

fn user_error(msg: &str) -> ServerFnError {
    ServerFnError::new(msg)
}

trait Ctx<T> {
    /// Logs the real error and returns a generic one to the client.
    fn ctx(self) -> Result<T, ServerFnError>;
}

impl<T, E: Display> Ctx<T> for Result<T, E> {
    fn ctx(self) -> Result<T, ServerFnError> {
        self.map_err(|e| {
            eprintln!("plume-server error: {e}");
            ServerFnError::new("Something went wrong. Please try again.")
        })
    }
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// ---------------- schema & seed ----------------

const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    handle TEXT NOT NULL UNIQUE COLLATE NOCASE,
    name TEXT NOT NULL,
    bio TEXT NOT NULL DEFAULT '',
    location TEXT NOT NULL DEFAULT '',
    website TEXT NOT NULL DEFAULT '',
    joined TEXT NOT NULL,
    verified INTEGER NOT NULL DEFAULT 0,
    shape TEXT NOT NULL,
    tone INTEGER NOT NULL,
    base_followers INTEGER NOT NULL DEFAULT 0,
    base_following INTEGER NOT NULL DEFAULT 0,
    password_hash TEXT,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS posts (
    id INTEGER PRIMARY KEY,
    author_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    reply_to INTEGER REFERENCES posts(id) ON DELETE SET NULL,
    quote_of INTEGER REFERENCES posts(id) ON DELETE SET NULL,
    art TEXT,
    views INTEGER NOT NULL DEFAULT 0,
    base_likes INTEGER NOT NULL DEFAULT 0,
    base_reposts INTEGER NOT NULL DEFAULT 0,
    base_replies INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS posts_created ON posts(created_at DESC);
CREATE INDEX IF NOT EXISTS posts_author ON posts(author_id, created_at DESC);
CREATE INDEX IF NOT EXISTS posts_reply ON posts(reply_to);
CREATE TABLE IF NOT EXISTS likes (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, post_id)
);
CREATE TABLE IF NOT EXISTS reposts (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, post_id)
);
CREATE TABLE IF NOT EXISTS bookmarks (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, post_id)
);
CREATE INDEX IF NOT EXISTS likes_post ON likes(post_id);
CREATE INDEX IF NOT EXISTS reposts_post ON reposts(post_id);
CREATE TABLE IF NOT EXISTS follows (
    follower_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    followee_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (follower_id, followee_id)
);
CREATE INDEX IF NOT EXISTS follows_followee ON follows(followee_id);
"#;

/// Creates tables and, on an empty database, inserts the seed accounts and posts.
/// Seed accounts have no password, so nobody can log in as them.
pub async fn migrate_and_seed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(SCHEMA).execute(pool).await?;
    let (users,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users").fetch_one(pool).await?;
    if users > 0 {
        return Ok(());
    }
    let now = now_ms();
    let mut tx = pool.begin().await?;
    for u in USERS {
        sqlx::query(
            "INSERT INTO users (handle, name, bio, location, website, joined, verified, shape, tone, base_followers, base_following, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(u.handle)
        .bind(u.name)
        .bind(u.bio)
        .bind(u.location)
        .bind(u.website)
        .bind(u.joined)
        .bind(u.verified)
        .bind(u.shape)
        .bind(u.tone as i64)
        .bind(u.followers as i64)
        .bind(u.following as i64)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    // Parents before replies/quotes so the foreign keys resolve.
    let mut posts: Vec<_> = SEED_POSTS.iter().collect();
    posts.sort_by_key(|p| (p.reply_to.is_some() || p.quote_of.is_some(), p.id));
    for p in posts {
        sqlx::query(
            "INSERT INTO posts (id, author_id, text, created_at, reply_to, quote_of, art, views, base_likes, base_reposts, base_replies)
             VALUES (?, (SELECT id FROM users WHERE handle = ?), ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(p.id as i64)
        .bind(p.author)
        .bind(p.text)
        .bind(now - (p.minutes_ago * 60_000.0) as i64)
        .bind(p.reply_to.map(i64::from))
        .bind(p.quote_of.map(i64::from))
        .bind(p.art.map(|a| a.join(",")))
        .bind(p.views as i64)
        .bind(p.likes as i64)
        .bind(p.reposts as i64)
        .bind(p.replies as i64)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    println!("plume-server: seeded {} users and {} posts", USERS.len(), SEED_POSTS.len());
    Ok(())
}

// ---------------- sessions ----------------

fn random_hex(bytes: usize) -> Result<String, ServerFnError> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).ctx()?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == SESSION_COOKIE)
        .map(|(_, v)| v.to_string())
}

fn set_cookie(value: &str, max_age: i64) {
    let cookie = format!("{SESSION_COOKIE}={value}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={max_age}");
    if let (Some(opts), Ok(v)) = (use_context::<leptos_axum::ResponseOptions>(), HeaderValue::from_str(&cookie)) {
        opts.append_header(header::SET_COOKIE, v);
    }
}

/// The signed-in user's id, if the request carries a valid session cookie.
async fn viewer() -> Result<Option<i64>, ServerFnError> {
    let headers: HeaderMap = leptos_axum::extract().await.ctx()?;
    let Some(token) = session_token(&headers) else { return Ok(None) };
    let row: Option<(i64,)> = sqlx::query_as("SELECT user_id FROM sessions WHERE token = ? AND expires_at > ?")
        .bind(token)
        .bind(now_ms())
        .fetch_optional(pool())
        .await
        .ctx()?;
    Ok(row.map(|r| r.0))
}

async fn require_viewer() -> Result<i64, ServerFnError> {
    viewer().await?.ok_or_else(|| user_error("Please log in first."))
}

async fn start_session(user_id: i64) -> Result<(), ServerFnError> {
    let token = random_hex(32)?;
    let expires = now_ms() + SESSION_DAYS * 86_400_000;
    sqlx::query("INSERT INTO sessions (token, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&token)
        .bind(user_id)
        .bind(expires)
        .execute(pool())
        .await
        .ctx()?;
    // Opportunistic cleanup of expired sessions.
    let _ = sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
        .bind(now_ms())
        .execute(pool())
        .await;
    set_cookie(&token, SESSION_DAYS * 86_400);
    Ok(())
}

// ---------------- users ----------------

#[derive(FromRow)]
struct UserRow {
    id: i64,
    handle: String,
    name: String,
    bio: String,
    location: String,
    website: String,
    joined: String,
    verified: bool,
    shape: String,
    tone: i64,
    base_followers: i64,
    base_following: i64,
}

const USER_COLS: &str = "id, handle, name, bio, location, website, joined, verified, shape, tone, base_followers, base_following";

impl UserRow {
    fn dto(&self) -> UserDto {
        UserDto {
            handle: self.handle.clone(),
            name: self.name.clone(),
            bio: self.bio.clone(),
            location: self.location.clone(),
            website: self.website.clone(),
            joined: self.joined.clone(),
            verified: self.verified,
            shape: self.shape.clone(),
            tone: self.tone.clamp(0, 2) as u8,
            followers: self.base_followers.max(0) as u32,
            following: self.base_following.max(0) as u32,
        }
    }
}

async fn user_by_id(id: i64) -> Result<Option<UserRow>, ServerFnError> {
    sqlx::query_as(&format!("SELECT {USER_COLS} FROM users WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool())
        .await
        .ctx()
}

async fn user_by_handle(handle: &str) -> Result<Option<UserRow>, ServerFnError> {
    sqlx::query_as(&format!("SELECT {USER_COLS} FROM users WHERE handle = ?"))
        .bind(handle)
        .fetch_optional(pool())
        .await
        .ctx()
}

async fn me_dto(id: i64) -> Result<MeDto, ServerFnError> {
    let user = user_by_id(id).await?.ok_or_else(|| user_error("Account not found."))?;
    let following: Vec<(String,)> =
        sqlx::query_as("SELECT u.handle FROM follows f JOIN users u ON u.id = f.followee_id WHERE f.follower_id = ?")
            .bind(id)
            .fetch_all(pool())
            .await
            .ctx()?;
    Ok(MeDto {
        user: user.dto(),
        following: following.into_iter().map(|r| r.0).collect(),
    })
}

pub async fn whoami() -> Result<Option<MeDto>, ServerFnError> {
    match viewer().await? {
        Some(id) => Ok(Some(me_dto(id).await?)),
        None => Ok(None),
    }
}

fn valid_handle(h: &str) -> bool {
    (3..=15).contains(&h.len()) && h.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// "December 2026" for a Unix time in ms (UTC), without pulling in a date crate.
fn month_year(ms: i64) -> String {
    // Howard Hinnant's civil-from-days.
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    format!("{} {y}", MONTHS[(m - 1) as usize])
}

pub async fn sign_up(handle: String, name: String, password: String) -> Result<MeDto, ServerFnError> {
    let handle = handle.trim().trim_start_matches('@').to_lowercase();
    let name = name.trim().to_string();
    if !valid_handle(&handle) {
        return Err(user_error("Usernames are 3–15 characters: lowercase letters, numbers and _."));
    }
    if name.is_empty() || name.chars().count() > 50 {
        return Err(user_error("Display name must be 1–50 characters."));
    }
    if password.chars().count() < 8 {
        return Err(user_error("Password must be at least 8 characters."));
    }
    if user_by_handle(&handle).await?.is_some() {
        return Err(user_error("That username is taken."));
    }

    let hash = tokio::task::spawn_blocking(move || -> Result<String, String> {
        use argon2::password_hash::{PasswordHasher, SaltString};
        let mut salt = [0u8; 16];
        getrandom::fill(&mut salt).map_err(|e| e.to_string())?;
        let salt = SaltString::encode_b64(&salt).map_err(|e| e.to_string())?;
        argon2::Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| e.to_string())
    })
    .await
    .ctx()?
    .ctx()?;

    let seed: usize = handle.bytes().map(usize::from).sum();
    let now = now_ms();
    let id = sqlx::query("INSERT INTO users (handle, name, joined, shape, tone, password_hash, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&handle)
        .bind(&name)
        .bind(month_year(now))
        .bind(AVATAR_SHAPES[seed % AVATAR_SHAPES.len()])
        .bind((seed % 3) as i64)
        .bind(hash)
        .bind(now)
        .execute(pool())
        .await
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                user_error("That username is taken.")
            } else {
                user_error("Couldn't create the account.")
            }
        })?
        .last_insert_rowid();

    start_session(id).await?;
    me_dto(id).await
}

pub async fn log_in(handle: String, password: String) -> Result<MeDto, ServerFnError> {
    let handle = handle.trim().trim_start_matches('@').to_lowercase();
    let row: Option<(i64, Option<String>)> = sqlx::query_as("SELECT id, password_hash FROM users WHERE handle = ?")
        .bind(&handle)
        .fetch_optional(pool())
        .await
        .ctx()?;
    let wrong = || user_error("Wrong username or password.");
    let (id, Some(hash)) = row.ok_or_else(wrong)? else {
        return Err(wrong());
    };

    let ok = tokio::task::spawn_blocking(move || {
        use argon2::password_hash::{PasswordHash, PasswordVerifier};
        PasswordHash::new(&hash)
            .map(|h| argon2::Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
            .unwrap_or(false)
    })
    .await
    .ctx()?;
    if !ok {
        return Err(wrong());
    }
    start_session(id).await?;
    me_dto(id).await
}

pub async fn log_out() -> Result<(), ServerFnError> {
    let headers: HeaderMap = leptos_axum::extract().await.ctx()?;
    if let Some(token) = session_token(&headers) {
        sqlx::query("DELETE FROM sessions WHERE token = ?")
            .bind(token)
            .execute(pool())
            .await
            .ctx()?;
    }
    set_cookie("", 0);
    Ok(())
}

// ---------------- posts ----------------

#[derive(FromRow)]
struct PostRow {
    id: i64,
    text: String,
    created_at: i64,
    reply_to: Option<i64>,
    quote_of: Option<i64>,
    art: Option<String>,
    views: i64,
    likes: i64,
    reposts: i64,
    replies: i64,
    liked: bool,
    reposted: bool,
    bookmarked: bool,
    reply_to_handle: Option<String>,
    a_handle: String,
    a_name: String,
    a_bio: String,
    a_location: String,
    a_website: String,
    a_joined: String,
    a_verified: bool,
    a_shape: String,
    a_tone: i64,
    a_followers: i64,
    a_following: i64,
}

/// ?1 is always the viewer's user id (0 when signed out).
const POST_SELECT: &str = "
SELECT p.id, p.text, p.created_at, p.reply_to, p.quote_of, p.art, p.views,
    p.base_likes + (SELECT COUNT(*) FROM likes x WHERE x.post_id = p.id) AS likes,
    p.base_reposts + (SELECT COUNT(*) FROM reposts x WHERE x.post_id = p.id) AS reposts,
    p.base_replies + (SELECT COUNT(*) FROM posts x WHERE x.reply_to = p.id) AS replies,
    EXISTS (SELECT 1 FROM likes x WHERE x.post_id = p.id AND x.user_id = ?1) AS liked,
    EXISTS (SELECT 1 FROM reposts x WHERE x.post_id = p.id AND x.user_id = ?1) AS reposted,
    EXISTS (SELECT 1 FROM bookmarks x WHERE x.post_id = p.id AND x.user_id = ?1) AS bookmarked,
    (SELECT pu.handle FROM posts pp JOIN users pu ON pu.id = pp.author_id WHERE pp.id = p.reply_to) AS reply_to_handle,
    u.handle AS a_handle, u.name AS a_name, u.bio AS a_bio, u.location AS a_location, u.website AS a_website,
    u.joined AS a_joined, u.verified AS a_verified, u.shape AS a_shape, u.tone AS a_tone,
    u.base_followers AS a_followers, u.base_following AS a_following
FROM posts p JOIN users u ON u.id = p.author_id";

impl PostRow {
    fn dto(&self) -> PostDto {
        PostDto {
            id: self.id as u32,
            author: UserDto {
                handle: self.a_handle.clone(),
                name: self.a_name.clone(),
                bio: self.a_bio.clone(),
                location: self.a_location.clone(),
                website: self.a_website.clone(),
                joined: self.a_joined.clone(),
                verified: self.a_verified,
                shape: self.a_shape.clone(),
                tone: self.a_tone.clamp(0, 2) as u8,
                followers: self.a_followers.max(0) as u32,
                following: self.a_following.max(0) as u32,
            },
            text: self.text.clone(),
            created: self.created_at as f64,
            reply_to: self.reply_to.map(|v| v as u32),
            reply_to_handle: self.reply_to_handle.clone(),
            quote_of: self.quote_of.map(|v| v as u32),
            quote: None,
            art: self.art.as_ref().map(|a| a.split(',').map(str::to_string).collect()),
            views: self.views.max(0) as u32,
            replies: self.replies.max(0) as u32,
            likes: self.likes.max(0) as u32,
            reposts: self.reposts.max(0) as u32,
            liked: self.liked,
            reposted: self.reposted,
            bookmarked: self.bookmarked,
        }
    }
}

enum Arg {
    None,
    Int(i64),
    Text(String),
}

/// Runs POST_SELECT with a WHERE/ORDER tail. Tail placeholders: ?2 = arg, ?3 = before (ms), ?4 = limit.
async fn query_posts(viewer: i64, tail: &str, arg: Arg, before: Option<i64>, limit: i64) -> Result<Vec<PostDto>, ServerFnError> {
    let sql = format!("{POST_SELECT} {tail}");
    let q = sqlx::query_as::<_, PostRow>(&sql).bind(viewer);
    let q = match arg {
        Arg::None => q.bind(None::<i64>),
        Arg::Int(v) => q.bind(v),
        Arg::Text(v) => q.bind(v),
    };
    let rows = q.bind(before.unwrap_or(i64::MAX)).bind(limit).fetch_all(pool()).await.ctx()?;
    let mut out: Vec<PostDto> = rows.iter().map(PostRow::dto).collect();
    // Attach quoted posts (one level deep).
    for post in &mut out {
        if let Some(q) = post.quote_of {
            let sql = format!("{POST_SELECT} WHERE p.id = ?2 AND ?3 > 0 LIMIT ?4");
            let quoted = sqlx::query_as::<_, PostRow>(&sql)
                .bind(viewer)
                .bind(q as i64)
                .bind(1i64)
                .bind(1i64)
                .fetch_optional(pool())
                .await
                .ctx()?;
            post.quote = quoted.map(|r| Box::new(r.dto()));
        }
    }
    Ok(out)
}

pub async fn list_posts(kind: String, arg: Option<String>, before: Option<f64>) -> Result<Vec<PostDto>, ServerFnError> {
    let viewer = viewer().await?.unwrap_or(0);
    let before = before.map(|b| b as i64);
    let order = "AND p.created_at < ?3 ORDER BY p.created_at DESC LIMIT ?4";
    let arg_text = arg.unwrap_or_default();
    match kind.as_str() {
        "for_you" => {
            query_posts(
                viewer,
                &format!("WHERE p.reply_to IS NULL AND ?2 IS NULL {order}"),
                Arg::None,
                before,
                PAGE,
            )
            .await
        }
        "following" => {
            query_posts(
                viewer,
                &format!(
                    "WHERE p.reply_to IS NULL AND ?2 IS NULL AND (p.author_id = ?1 OR p.author_id IN
                     (SELECT followee_id FROM follows WHERE follower_id = ?1)) {order}"
                ),
                Arg::None,
                before,
                PAGE,
            )
            .await
        }
        "user" => query_posts(viewer, &format!("WHERE u.handle = ?2 {order}"), Arg::Text(arg_text), before, 50).await,
        "likes" => {
            // Likes are private: only your own.
            let Some(me) = user_by_id(viewer).await? else { return Ok(vec![]) };
            if !me.handle.eq_ignore_ascii_case(&arg_text) {
                return Ok(vec![]);
            }
            query_posts(
                viewer,
                &format!("WHERE p.id IN (SELECT post_id FROM likes WHERE user_id = ?2) {order}"),
                Arg::Int(viewer),
                before,
                50,
            )
            .await
        }
        "bookmarks" => {
            let viewer = require_viewer().await?;
            query_posts(
                viewer,
                &format!("WHERE p.id IN (SELECT post_id FROM bookmarks WHERE user_id = ?2) {order}"),
                Arg::Int(viewer),
                before,
                50,
            )
            .await
        }
        "search" => {
            let q = arg_text.trim().to_lowercase();
            if q.is_empty() {
                return Ok(vec![]);
            }
            let like = format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
            query_posts(
                viewer,
                &format!("WHERE (LOWER(p.text) LIKE ?2 ESCAPE '\\' OR u.handle LIKE ?2 ESCAPE '\\') {order}"),
                Arg::Text(like),
                before,
                50,
            )
            .await
        }
        _ => Err(user_error("Unknown feed.")),
    }
}

pub async fn get_thread(id: u32) -> Result<Vec<PostDto>, ServerFnError> {
    let viewer = viewer().await?.unwrap_or(0);
    let id = id as i64;
    let mut main = query_posts(viewer, "WHERE p.id = ?2 AND ?3 > 0 LIMIT ?4", Arg::Int(id), None, 1).await?;
    let Some(post) = main.pop() else { return Ok(vec![]) };
    // Count a view.
    let _ = sqlx::query("UPDATE posts SET views = views + 1 WHERE id = ?")
        .bind(id)
        .execute(pool())
        .await;
    let mut out = Vec::new();
    if let Some(parent) = post.reply_to {
        out.extend(query_posts(viewer, "WHERE p.id = ?2 AND ?3 > 0 LIMIT ?4", Arg::Int(parent as i64), None, 1).await?);
    }
    out.push(post);
    out.extend(
        query_posts(
            viewer,
            "WHERE p.reply_to = ?2 AND ?3 > 0 ORDER BY p.created_at ASC LIMIT ?4",
            Arg::Int(id),
            None,
            200,
        )
        .await?,
    );
    Ok(out)
}

pub async fn create_post(
    text: String,
    reply_to: Option<u32>,
    quote_of: Option<u32>,
    art: Option<String>,
) -> Result<PostDto, ServerFnError> {
    let viewer = require_viewer().await?;
    let text = text.trim().to_string();
    let art = match art.filter(|a| !a.is_empty()) {
        Some(a) => {
            let shapes: Vec<&str> = a.split(',').filter_map(seed::shape_name).collect();
            if shapes.len() != 3 {
                return Err(user_error("Invalid media."));
            }
            Some(shapes.join(","))
        }
        None => None,
    };
    if text.is_empty() && art.is_none() {
        return Err(user_error("Write something first."));
    }
    if text.chars().count() > MAX_CHARS {
        return Err(user_error("Posts can be at most 280 characters."));
    }
    for target in [reply_to, quote_of].into_iter().flatten() {
        let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM posts WHERE id = ?")
            .bind(target as i64)
            .fetch_optional(pool())
            .await
            .ctx()?;
        if exists.is_none() {
            return Err(user_error("That post no longer exists."));
        }
    }
    let id = sqlx::query("INSERT INTO posts (author_id, text, created_at, reply_to, quote_of, art) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(viewer)
        .bind(&text)
        .bind(now_ms())
        .bind(reply_to.map(i64::from))
        .bind(quote_of.map(i64::from))
        .bind(art)
        .execute(pool())
        .await
        .ctx()?
        .last_insert_rowid();
    query_posts(viewer, "WHERE p.id = ?2 AND ?3 > 0 LIMIT ?4", Arg::Int(id), None, 1)
        .await?
        .pop()
        .ok_or_else(|| user_error("Post not found."))
}

pub async fn delete_post(id: u32) -> Result<(), ServerFnError> {
    let viewer = require_viewer().await?;
    let done = sqlx::query("DELETE FROM posts WHERE id = ? AND author_id = ?")
        .bind(id as i64)
        .bind(viewer)
        .execute(pool())
        .await
        .ctx()?;
    if done.rows_affected() == 0 {
        return Err(user_error("You can only delete your own posts."));
    }
    Ok(())
}

pub async fn set_reaction(id: u32, kind: String, on: bool) -> Result<u32, ServerFnError> {
    let viewer = require_viewer().await?;
    let (table, base) = match kind.as_str() {
        "like" => ("likes", "base_likes"),
        "repost" => ("reposts", "base_reposts"),
        "bookmark" => ("bookmarks", "0"),
        _ => return Err(user_error("Unknown reaction.")),
    };
    let sql = if on {
        format!("INSERT OR IGNORE INTO {table} (user_id, post_id, created_at) VALUES (?, ?, ?)")
    } else {
        format!("DELETE FROM {table} WHERE user_id = ? AND post_id = ? AND ? > 0")
    };
    sqlx::query(&sql)
        .bind(viewer)
        .bind(id as i64)
        .bind(now_ms())
        .execute(pool())
        .await
        .ctx()?;
    let (count,): (i64,) = sqlx::query_as(&format!(
        "SELECT {base} + (SELECT COUNT(*) FROM {table} WHERE post_id = ?1) FROM posts WHERE id = ?1"
    ))
    .bind(id as i64)
    .fetch_optional(pool())
    .await
    .ctx()?
    .ok_or_else(|| user_error("That post no longer exists."))?;
    Ok(count.max(0) as u32)
}

// ---------------- people ----------------

pub async fn set_follow(handle: String, on: bool) -> Result<(), ServerFnError> {
    let viewer = require_viewer().await?;
    let target = user_by_handle(&handle).await?.ok_or_else(|| user_error("No such user."))?;
    if target.id == viewer {
        return Err(user_error("You can't follow yourself."));
    }
    if on {
        sqlx::query("INSERT OR IGNORE INTO follows (follower_id, followee_id, created_at) VALUES (?, ?, ?)")
            .bind(viewer)
            .bind(target.id)
            .bind(now_ms())
            .execute(pool())
            .await
            .ctx()?;
    } else {
        sqlx::query("DELETE FROM follows WHERE follower_id = ? AND followee_id = ?")
            .bind(viewer)
            .bind(target.id)
            .execute(pool())
            .await
            .ctx()?;
    }
    Ok(())
}

pub async fn get_profile(handle: String) -> Result<Option<ProfileDto>, ServerFnError> {
    let viewer = viewer().await?.unwrap_or(0);
    let Some(u) = user_by_handle(&handle).await? else { return Ok(None) };
    let (followers, following, is_following, posts): (i64, i64, bool, i64) = sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM follows WHERE followee_id = ?1),
            (SELECT COUNT(*) FROM follows WHERE follower_id = ?1),
            EXISTS (SELECT 1 FROM follows WHERE follower_id = ?2 AND followee_id = ?1),
            (SELECT COUNT(*) FROM posts WHERE author_id = ?1)",
    )
    .bind(u.id)
    .bind(viewer)
    .fetch_one(pool())
    .await
    .ctx()?;
    Ok(Some(ProfileDto {
        followers: (u.base_followers + followers).max(0) as u32,
        following: (u.base_following + following).max(0) as u32,
        is_following,
        posts: posts.max(0) as u32,
        user: u.dto(),
    }))
}

pub async fn find_users(query: String) -> Result<Vec<UserDto>, ServerFnError> {
    let viewer = viewer().await?.unwrap_or(0);
    let q = query.trim().trim_start_matches('@').to_lowercase();
    let rows: Vec<UserRow> = if q.is_empty() {
        sqlx::query_as(&format!(
            "SELECT {USER_COLS} FROM users WHERE id != ?1
             AND id NOT IN (SELECT followee_id FROM follows WHERE follower_id = ?1)
             ORDER BY base_followers DESC LIMIT 3"
        ))
        .bind(viewer)
        .fetch_all(pool())
        .await
        .ctx()?
    } else {
        let like = format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        sqlx::query_as(&format!(
            "SELECT {USER_COLS} FROM users WHERE handle LIKE ?1 ESCAPE '\\' OR LOWER(name) LIKE ?1 ESCAPE '\\'
             ORDER BY base_followers DESC LIMIT 20"
        ))
        .bind(like)
        .fetch_all(pool())
        .await
        .ctx()?
    };
    Ok(rows.iter().map(UserRow::dto).collect())
}

pub async fn notifications() -> Result<Vec<NoticeDto>, ServerFnError> {
    let viewer = require_viewer().await?;
    let events: Vec<(String, i64, Option<i64>, i64)> = sqlx::query_as(
        "SELECT 'like', l.user_id, l.post_id, l.created_at FROM likes l JOIN posts p ON p.id = l.post_id
            WHERE p.author_id = ?1 AND l.user_id != ?1
         UNION ALL
         SELECT 'repost', r.user_id, r.post_id, r.created_at FROM reposts r JOIN posts p ON p.id = r.post_id
            WHERE p.author_id = ?1 AND r.user_id != ?1
         UNION ALL
         SELECT 'follow', f.follower_id, NULL, f.created_at FROM follows f WHERE f.followee_id = ?1
         UNION ALL
         SELECT 'mention', c.author_id, c.id, c.created_at FROM posts c JOIN posts p ON p.id = c.reply_to
            WHERE p.author_id = ?1 AND c.author_id != ?1
         ORDER BY 4 DESC LIMIT 200",
    )
    .bind(viewer)
    .fetch_all(pool())
    .await
    .ctx()?;

    // Group likes/reposts on the same post and follows into one notice each (newest first).
    let mut groups: Vec<(String, Vec<i64>, Option<i64>)> = Vec::new();
    for (kind, actor, post, _) in events {
        let groupable = kind != "mention";
        if groupable {
            if let Some(g) = groups.iter_mut().find(|g| g.0 == kind && g.2 == post) {
                if !g.1.contains(&actor) {
                    g.1.push(actor);
                }
                continue;
            }
        }
        groups.push((kind, vec![actor], post));
        if groups.len() >= 30 {
            break;
        }
    }

    let mut out = Vec::new();
    for (kind, actors, post) in groups {
        let mut who = Vec::new();
        for a in actors.iter().take(5) {
            if let Some(u) = user_by_id(*a).await? {
                who.push(u.dto());
            }
        }
        let post = match post {
            Some(id) => query_posts(viewer, "WHERE p.id = ?2 AND ?3 > 0 LIMIT ?4", Arg::Int(id), None, 1)
                .await?
                .pop(),
            None => None,
        };
        let text = match kind.as_str() {
            "like" => "liked your post",
            "repost" => "reposted your post",
            "follow" => "followed you",
            _ => "replied to your post",
        };
        out.push(NoticeDto {
            kind,
            who,
            text: text.into(),
            post,
        });
    }
    Ok(out)
}
