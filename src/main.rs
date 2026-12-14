//! Plume — an X-style social frontend written in Rust with Leptos,
//! styled with Material 3 Expressive web components (M3E).

mod composer;
mod data;
mod pages;
mod post;
mod shell;
mod state;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(shell::App);
}
