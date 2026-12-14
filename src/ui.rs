//! Small shared pieces: avatars, rich text, the snackbar bridge, DOM helpers.

use std::sync::atomic::{AtomicU32, Ordering};

use leptos::prelude::*;
use leptos_router::components::A;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::data::{User, initials};

/// Path prefix the app is served under, e.g. `/plume` on GitHub Pages. Set at build time with
/// `PLUME_BASE=/plume`; empty when served from the site root (`trunk serve`).
pub const BASE: &str = match option_env!("PLUME_BASE") {
    Some(b) => b,
    None => "",
};

/// An app path as a link href, with the base prefix added (`<A>` doesn't add it for absolute paths).
pub fn href(path: &str) -> String {
    format!("{BASE}{path}")
}

/// The current browser path with the base prefix removed.
pub fn app_path(full: &str) -> &str {
    let p = full.strip_prefix(BASE).unwrap_or(full);
    if p.is_empty() { "/" } else { p }
}

// ---------- JS bridge ----------

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = plumeSnackbar, catch)]
    fn plume_snackbar(message: &str, action: JsValue, callback: JsValue) -> Result<(), JsValue>;
}

/// Shows an M3E snackbar.
pub fn snackbar(message: &str) {
    let _ = plume_snackbar(message, JsValue::UNDEFINED, JsValue::UNDEFINED);
}

/// Shows an M3E snackbar with an action button.
pub fn snackbar_action(message: &str, action: &str, on_action: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(on_action);
    let _ = plume_snackbar(message, action.into(), cb);
}

/// Calls a zero-argument method (e.g. `show`, `hide`) on an element by id.
pub fn call_method(id: &str, method: &str) {
    let Some(el) = document().get_element_by_id(id) else { return };
    if let Ok(f) = js_sys::Reflect::get(&el, &method.into()) {
        if let Ok(f) = f.dyn_into::<js_sys::Function>() {
            let _ = f.call0(&el);
        }
    }
}

/// Listens for a (custom) DOM event on an element by id for the lifetime of the app.
pub fn listen(id: &str, event: &str, f: impl Fn(web_sys::Event) + 'static) {
    let Some(el) = document().get_element_by_id(id) else { return };
    let cb = Closure::<dyn Fn(web_sys::Event)>::new(f);
    let _ = el.add_event_listener_with_callback(event, cb.as_ref().unchecked_ref());
    cb.forget();
}

/// True if the event started inside something interactive that should not open the post.
pub fn from_interactive(ev: &web_sys::MouseEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|el| {
            el.closest("a, button, textarea, input, m3e-icon-button, m3e-button, m3e-menu, m3e-menu-item, m3e-fab, .art, .no-open")
                .ok()
                .flatten()
        })
        .is_some()
}

static UID: AtomicU32 = AtomicU32::new(0);

/// Unique ids for elements that are wired together with `for`/`id` (menus, textareas).
pub fn uid(prefix: &str) -> String {
    format!("{prefix}-{}", UID.fetch_add(1, Ordering::Relaxed))
}

pub fn copy_to_clipboard(text: &str) {
    let _ = window().navigator().clipboard().write_text(text);
}

/// Origin plus base path, for building shareable links.
pub fn origin() -> String {
    format!("{}{BASE}", window().location().origin().unwrap_or_default())
}

// ---------- components ----------

/// A user avatar: initials inside one of M3E's expressive shapes.
#[component]
pub fn Avatar(user: &'static User, #[prop(default = 40)] size: u32) -> impl IntoView {
    let tone = ["primary", "secondary", "tertiary"][user.tone as usize % 3];
    let style = format!(
        "--m3e-shape-size:{size}px;--m3e-shape-container-color:var(--md-sys-color-{tone}-container);\
         --avatar-fg:var(--md-sys-color-on-{tone}-container);--avatar-font:{}px",
        size * 2 / 5
    );
    view! {
        <m3e-shape class="avatar" name=user.shape style=style aria-hidden="true">
            <span class="avatar-initials">{initials(user.name)}</span>
        </m3e-shape>
    }
}

#[component]
pub fn Verified(user: &'static User) -> impl IntoView {
    user.verified.then(|| {
        view! { <m3e-icon class="verified" name="verified" filled aria-label="Verified"></m3e-icon> }
    })
}

/// Renders post text with #hashtags, @mentions and links turned into links.
pub fn rich_text(text: &str) -> Vec<AnyView> {
    let mut out = Vec::new();
    let mut plain = String::new();
    for token in text.split_inclusive(char::is_whitespace) {
        let word = token.trim_end();
        let tail = &token[word.len()..];
        let core = word.trim_end_matches(|c: char| ".,!?:;)\"'".contains(c));
        let punct = &word[core.len()..];

        let link: Option<AnyView> = if let Some(tag) = core.strip_prefix('#').filter(|t| !t.is_empty()) {
            let href = format!("/explore?q={}", js_sys::encode_uri_component(&format!("#{tag}")));
            let label = core.to_string();
            Some(view! { <A href=crate::ui::href(&href) attr:class="hashtag">{label}</A> }.into_any())
        } else if let Some(handle) = core.strip_prefix('@').filter(|t| !t.is_empty()) {
            let href = format!("/{handle}");
            let label = core.to_string();
            Some(view! { <A href=crate::ui::href(&href) attr:class="mention">{label}</A> }.into_any())
        } else if core.starts_with("https://") || core.starts_with("http://") {
            let label = core.trim_start_matches("https://").trim_start_matches("http://").to_string();
            Some(view! { <a class="link" href=core.to_string() target="_blank" rel="noopener">{label}</a> }.into_any())
        } else {
            None
        };

        match link {
            Some(l) => {
                if !plain.is_empty() {
                    out.push(std::mem::take(&mut plain).into_any());
                }
                out.push(l);
                plain.push_str(punct);
                plain.push_str(tail);
            }
            None => plain.push_str(token),
        }
    }
    if !plain.is_empty() {
        out.push(plain.into_any());
    }
    out
}

/// Sticky page header with an optional back button.
#[component]
pub fn PageHeader(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] subtitle: Option<Signal<String>>,
    #[prop(optional)] back: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let go_back = move |_| {
        let history = window().history();
        match history {
            Ok(h) if h.length().unwrap_or(0) > 1 => {
                let _ = h.back();
            }
            _ => leptos_router::hooks::use_navigate()("/", Default::default()),
        }
    };
    view! {
        <header class="page-header">
            <div class="page-header-row">
                {back.then(|| view! {
                    <m3e-icon-button aria-label="Back" on:click=go_back>
                        <m3e-icon name="arrow_back"></m3e-icon>
                    </m3e-icon-button>
                })}
                <div class="page-title">
                    <h1>{move || title.get()}</h1>
                    {subtitle.map(|s| view! { <span class="page-subtitle">{move || s.get()}</span> })}
                </div>
            </div>
            {children.map(|c| c())}
        </header>
    }
}

/// A friendly, expressive empty state.
#[component]
pub fn EmptyState(
    shape: &'static str,
    icon: &'static str,
    #[prop(into)] title: String,
    #[prop(into)] body: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <section class="empty">
            <m3e-shape class="empty-shape" name=shape>
                <m3e-icon name=icon></m3e-icon>
            </m3e-shape>
            <h2>{title}</h2>
            <p>{body}</p>
            {children.map(|c| c())}
        </section>
    }
}
