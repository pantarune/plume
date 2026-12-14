//! The post composer, used inline on Home, in threads, and inside the compose dialog.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::data::{Art, MAX_CHARS, Store};
use crate::post::QuoteCard;
use crate::ui::{Avatar, snackbar, snackbar_action, uid};

const ART_SETS: &[[&str; 3]] = &[
    ["sunny", "pill", "gem"],
    ["flower", "arch", "4-sided-cookie"],
    ["burst", "heart", "oval"],
    ["very-sunny", "pentagon", "puffy-diamond"],
    ["soft-burst", "ghost-ish", "9-sided-cookie"],
];

#[component]
pub fn Composer(
    #[prop(optional)] reply_to: Option<u32>,
    #[prop(optional)] quote_of: Option<u32>,
    #[prop(optional)] autofocus: bool,
    #[prop(optional)] in_dialog: bool,
    #[prop(optional, into)] on_posted: Option<Callback<u32>>,
) -> impl IntoView {
    let store = expect_context::<Store>();
    let navigate = use_navigate();
    let text = RwSignal::new(String::new());
    let art = RwSignal::new(None::<Art>);
    let art_i = StoredValue::new(0usize);
    let focused = RwSignal::new(autofocus);
    let textarea_id = uid("compose");
    let sending = RwSignal::new(false);

    let len = move || text.with(|t| t.chars().count());
    let valid = move || {
        let n = len();
        (n > 0 || art.with(Option::is_some)) && n <= MAX_CHARS && text.with(|t| !t.trim().is_empty() || art.with(Option::is_some))
    };

    let tid = textarea_id.clone();
    let submit = move || {
        let tid = tid.clone();
        if !valid() || sending.get_untracked() {
            return;
        }
        let body = text.get_untracked().trim().to_string();
        let navigate = navigate.clone();
        sending.set(true);
        leptos::task::spawn_local(async move {
            let result = store.publish(body, reply_to, quote_of, art.get_untracked()).await;
            sending.set(false);
            let id = match result {
                Ok(id) => id,
                Err(e) => {
                    snackbar(&e);
                    return;
                }
            };
            text.set(String::new());
            art.set(None);
            // Let m3e-textarea-autosize shrink the now-empty field.
            if let Some(el) = document().get_element_by_id(&tid) {
                if let Ok(ev) = web_sys::Event::new("input") {
                    let _ = el.dispatch_event(&ev);
                }
            }
            let me = store.session.handle_untracked();
            let msg = if reply_to.is_some() {
                "Your reply was sent"
            } else {
                "Your post was sent"
            };
            snackbar_action(msg, "View", move || navigate(&format!("/{me}/status/{id}"), Default::default()));
            if let Some(cb) = on_posted {
                cb.run(id);
            }
        });
    };
    let submit_click = {
        let submit = submit.clone();
        move |_| submit()
    };
    let on_key = move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
            ev.prevent_default();
            submit();
        }
    };

    let add_art = move |_| {
        let i = art_i.get_value();
        art_i.set_value(i + 1);
        art.set(Some(Art {
            shapes: ART_SETS[i % ART_SETS.len()],
        }));
    };
    let add_emoji = {
        let id = textarea_id.clone();
        move |_| {
            text.update(|t| t.push_str(" ✨"));
            if let Some(el) = document().get_element_by_id(&id) {
                use wasm_bindgen::JsCast;
                if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
                    let _ = el.focus();
                }
            }
        }
    };

    let placeholder = if reply_to.is_some() {
        "Post your reply"
    } else if quote_of.is_some() {
        "Add a comment"
    } else {
        "What's happening?"
    };
    let button_label = if reply_to.is_some() { "Reply" } else { "Post" };
    let quoted = quote_of.and_then(|id| store.get(id));
    let compact_reply = reply_to.is_some() && !in_dialog;

    view! {
        <div class="composer" class:in-dialog=in_dialog class:compact=move || compact_reply && !focused.get() && text.with(String::is_empty)>
            <div class="composer-avatar">{move || store.session.user.get().map(|u| view! { <Avatar user=u size=40 /> })}</div>
            <div class="composer-main">
                <textarea
                    id=textarea_id.clone()
                    class="composer-input"
                    rows="1"
                    maxlength="1000"
                    placeholder=placeholder
                    autofocus=autofocus
                    aria-label=placeholder
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                    on:focus=move |_| focused.set(true)
                    on:keydown=on_key
                ></textarea>
                <m3e-textarea-autosize for=textarea_id min-rows="1" max-rows="14"></m3e-textarea-autosize>

                {move || art.get().map(|a| view! {
                    <div class="composer-art">
                        <crate::post::ArtMedia art=a />
                        <m3e-icon-button class="composer-art-remove" variant="filled" size="extra-small" aria-label="Remove media" on:click=move |_| art.set(None)>
                            <m3e-icon name="close"></m3e-icon>
                        </m3e-icon-button>
                    </div>
                })}
                {quoted.map(|q| view! { <div class="no-open"><QuoteCard post=q /></div> })}

                <div class="composer-bar">
                    <div class="composer-tools">
                        <m3e-icon-button size="small" aria-label="Add shapes" on:click=add_art>
                            <m3e-icon name="image"></m3e-icon>
                        </m3e-icon-button>
                        <m3e-icon-button size="small" aria-label="GIF" on:click=move |_| snackbar("GIFs aren't part of this demo")>
                            <m3e-icon name="gif"></m3e-icon>
                        </m3e-icon-button>
                        <m3e-icon-button size="small" aria-label="Emoji" on:click=add_emoji>
                            <m3e-icon name="mood"></m3e-icon>
                        </m3e-icon-button>
                        <m3e-icon-button size="small" aria-label="Schedule" on:click=move |_| snackbar("Scheduling isn't part of this demo")>
                            <m3e-icon name="schedule"></m3e-icon>
                        </m3e-icon-button>
                        <m3e-icon-button size="small" aria-label="Location" on:click=move |_| text.update(|t| t.push_str(" 📍 İzmir"))>
                            <m3e-icon name="location_on"></m3e-icon>
                        </m3e-icon-button>
                    </div>
                    <div class="composer-submit">
                        <Show when=move || { len() > 0 }>
                            <div class="counter" class:warn=move || { len() > MAX_CHARS - 20 } class:over=move || { len() > MAX_CHARS }>
                                <m3e-circular-progress-indicator
                                    max=MAX_CHARS.to_string()
                                    value=move || len().min(MAX_CHARS).to_string()
                                    aria-label="Characters used"
                                >
                                    {move || (len() > MAX_CHARS - 20).then(|| (MAX_CHARS as i64 - len() as i64).to_string())}
                                </m3e-circular-progress-indicator>
                            </div>
                        </Show>
                        <m3e-button variant="filled" disabled=move || !valid() || sending.get() on:click=submit_click>
                            {button_label}
                        </m3e-button>
                    </div>
                </div>
            </div>
        </div>
    }
}
