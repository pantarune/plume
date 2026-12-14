//! Sign in / create account screen (backend mode, when nobody is signed in).

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::data::{Store, error_text};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    SignIn,
    SignUp,
}

#[component]
pub fn AuthPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let mode = RwSignal::new(Mode::SignIn);
    let handle = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let (h, n, p) = (handle.get_untracked(), name.get_untracked(), password.get_untracked());
        let m = mode.get_untracked();
        spawn_local(async move {
            let result = match m {
                Mode::SignIn => api::log_in(h, p).await,
                Mode::SignUp => api::sign_up(h, n, p).await,
            };
            busy.set(false);
            match result {
                Ok(me) => store.sign_in(Some(me)),
                Err(e) => error.set(Some(error_text(e))),
            }
        });
    };

    let switch = move |m: Mode| {
        mode.set(m);
        error.set(None);
    };

    view! {
        <div class="auth">
            <div class="auth-art" aria-hidden="true">
                <m3e-shape class="auth-shape a" name="very-sunny"></m3e-shape>
                <m3e-shape class="auth-shape b" name="4-leaf-clover"></m3e-shape>
                <m3e-shape class="auth-shape c" name="pill"></m3e-shape>
                <m3e-shape class="auth-shape d" name="9-sided-cookie"></m3e-shape>
            </div>
            <div class="auth-panel">
                <h1 class="auth-title">"Happening now"</h1>
                <p class="auth-sub muted">"Plume is a small social app built with Rust, Leptos and Material 3 Expressive."</p>

                <m3e-segmented-button class="auth-switch">
                    <m3e-button-segment checked=move || mode.get() == Mode::SignIn on:click=move |_| switch(Mode::SignIn)>
                        "Sign in"
                    </m3e-button-segment>
                    <m3e-button-segment checked=move || mode.get() == Mode::SignUp on:click=move |_| switch(Mode::SignUp)>
                        "Create account"
                    </m3e-button-segment>
                </m3e-segmented-button>

                <form class="auth-form" on:submit=submit>
                    <label class="field">
                        <span>"Username"</span>
                        <div class="field-input">
                            <span class="field-prefix">"@"</span>
                            <input
                                type="text"
                                autocomplete="username"
                                autocapitalize="none"
                                spellcheck="false"
                                required
                                minlength="3"
                                maxlength="15"
                                prop:value=move || handle.get()
                                on:input=move |ev| handle.set(event_target_value(&ev))
                            />
                        </div>
                        <Show when=move || mode.get() == Mode::SignUp>
                            <small class="muted">"3–15 characters: lowercase letters, numbers and _"</small>
                        </Show>
                    </label>
                    <Show when=move || mode.get() == Mode::SignUp>
                        <label class="field">
                            <span>"Display name"</span>
                            <div class="field-input">
                                <input
                                    type="text"
                                    autocomplete="name"
                                    required
                                    maxlength="50"
                                    prop:value=move || name.get()
                                    on:input=move |ev| name.set(event_target_value(&ev))
                                />
                            </div>
                        </label>
                    </Show>
                    <label class="field">
                        <span>"Password"</span>
                        <div class="field-input">
                            <input
                                type="password"
                                autocomplete=move || if mode.get() == Mode::SignUp { "new-password" } else { "current-password" }
                                required
                                minlength=move || if mode.get() == Mode::SignUp { "8" } else { "1" }
                                prop:value=move || password.get()
                                on:input=move |ev| password.set(event_target_value(&ev))
                            />
                        </div>
                        <Show when=move || mode.get() == Mode::SignUp>
                            <small class="muted">"At least 8 characters"</small>
                        </Show>
                    </label>

                    {move || error.get().map(|e| view! { <p class="auth-error" role="alert">{e}</p> })}

                    <m3e-button variant="filled" size="medium" type="submit" disabled=move || busy.get()>
                        {move || match (mode.get(), busy.get()) {
                            (_, true) => "Just a moment…",
                            (Mode::SignIn, _) => "Sign in",
                            (Mode::SignUp, _) => "Create account",
                        }}
                    </m3e-button>
                </form>
            </div>
        </div>
    }
}
