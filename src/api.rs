//! The client/server boundary: data transfer types and Leptos server functions.
//!
//! In the client build (`csr`) each `#[server]` function compiles to a small async stub that
//! POSTs its arguments to `/api/<name>` (fixed endpoint names, so client and server always agree). In the server build (`ssr`) the body runs, using `crate::db`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserDto {
    pub handle: String,
    pub name: String,
    pub bio: String,
    pub location: String,
    pub website: String,
    pub joined: String,
    pub verified: bool,
    pub shape: String,
    pub tone: u8,
    pub followers: u32,
    pub following: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostDto {
    pub id: u32,
    pub author: UserDto,
    pub text: String,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub reply_to: Option<u32>,
    pub reply_to_handle: Option<String>,
    pub quote_of: Option<u32>,
    pub quote: Option<Box<PostDto>>,
    pub art: Option<Vec<String>>,
    pub views: u32,
    pub replies: u32,
    pub likes: u32,
    pub reposts: u32,
    pub liked: bool,
    pub reposted: bool,
    pub bookmarked: bool,
}

/// The signed-in user plus who they follow.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MeDto {
    pub user: UserDto,
    pub following: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileDto {
    pub user: UserDto,
    pub followers: u32,
    pub following: u32,
    pub is_following: bool,
    pub posts: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoticeDto {
    /// "like" | "repost" | "follow" | "mention"
    pub kind: String,
    pub who: Vec<UserDto>,
    pub text: String,
    pub post: Option<PostDto>,
}

// ---------------- accounts ----------------

#[server(endpoint = "whoami")]
pub async fn whoami() -> Result<Option<MeDto>, ServerFnError> {
    crate::db::whoami().await
}

#[server(endpoint = "sign_up")]
pub async fn sign_up(handle: String, name: String, password: String) -> Result<MeDto, ServerFnError> {
    crate::db::sign_up(handle, name, password).await
}

#[server(endpoint = "log_in")]
pub async fn log_in(handle: String, password: String) -> Result<MeDto, ServerFnError> {
    crate::db::log_in(handle, password).await
}

#[server(endpoint = "log_out")]
pub async fn log_out() -> Result<(), ServerFnError> {
    crate::db::log_out().await
}

// ---------------- posts ----------------

/// `kind`: "for_you" | "following" | "user" (arg = handle) | "likes" (arg = handle) |
/// "bookmarks" | "search" (arg = query). `before` pages backwards by creation time.
#[server(endpoint = "list_posts")]
pub async fn list_posts(kind: String, arg: Option<String>, before: Option<f64>) -> Result<Vec<PostDto>, ServerFnError> {
    crate::db::list_posts(kind, arg, before).await
}

/// The parent (if any), the post itself, then its replies (oldest first).
#[server(endpoint = "get_thread")]
pub async fn get_thread(id: u32) -> Result<Vec<PostDto>, ServerFnError> {
    crate::db::get_thread(id).await
}

/// `art`: three comma-separated shape names, if the post has shape media.
#[server(endpoint = "create_post")]
pub async fn create_post(
    text: String,
    reply_to: Option<u32>,
    quote_of: Option<u32>,
    art: Option<String>,
) -> Result<PostDto, ServerFnError> {
    crate::db::create_post(text, reply_to, quote_of, art).await
}

#[server(endpoint = "delete_post")]
pub async fn delete_post(id: u32) -> Result<(), ServerFnError> {
    crate::db::delete_post(id).await
}

/// `kind`: "like" | "repost" | "bookmark". Returns the new total count.
#[server(endpoint = "set_reaction")]
pub async fn set_reaction(id: u32, kind: String, on: bool) -> Result<u32, ServerFnError> {
    crate::db::set_reaction(id, kind, on).await
}

// ---------------- people ----------------

#[server(endpoint = "set_follow")]
pub async fn set_follow(handle: String, on: bool) -> Result<(), ServerFnError> {
    crate::db::set_follow(handle, on).await
}

#[server(endpoint = "get_profile")]
pub async fn get_profile(handle: String) -> Result<Option<ProfileDto>, ServerFnError> {
    crate::db::get_profile(handle).await
}

/// Empty query returns follow suggestions.
#[server(endpoint = "find_users")]
pub async fn find_users(query: String) -> Result<Vec<UserDto>, ServerFnError> {
    crate::db::find_users(query).await
}

#[server(endpoint = "notifications")]
pub async fn notifications() -> Result<Vec<NoticeDto>, ServerFnError> {
    crate::db::notifications().await
}
