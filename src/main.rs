//! Plume — an X-style social app written in Rust with Leptos,
//! styled with Material 3 Expressive web components (M3E).
//! This is the WebAssembly client; the server lives in `src/server/`.

mod api;
mod auth;
mod composer;
mod data;
mod pages;
mod post;
#[allow(dead_code)]
mod seed;
mod shell;
mod state;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(shell::App);
}
