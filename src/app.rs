use crate::game::{Phase, is_play_key};
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};

/// Path prefix the site is served under, e.g. `/one-second` on GitHub Pages. Empty for local dev.
/// Baked in at compile time so the server-rendered HTML and the WASM agree.
const BASE_PATH: &str = match option_env!("BASE_PATH") {
    Some(p) => p,
    None => "",
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="ko">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <link rel="icon" href="data:,"/>
                <HydrationScripts options root=BASE_PATH/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href=format!("{BASE_PATH}/pkg/one-second.css")/>
        <Title text="1초 맞추기"/>
        <main>
            <GamePage/>
        </main>
    }
}

#[component]
fn GamePage() -> impl IntoView {
    let (phase, set_phase) = signal(Phase::Idle);
    let (best, set_best) = signal(None::<f64>);
    // Effects run only in the browser, so storage is never touched during SSR.
    Effect::new(move |_| set_best.set(browser::load_best()));

    let press = move || {
        let next = phase.get_untracked().press(browser::now_ms());
        if let Phase::Done(attempt) = next {
            let err = attempt.error_ms().abs();
            if best.get_untracked().is_none_or(|b| err < b) {
                set_best.set(Some(err));
                browser::save_best(err);
            }
        }
        set_phase.set(next);
    };

    // No-op during SSR; in the browser the listener is removed when the component unmounts.
    let _ = window_event_listener(leptos::ev::keydown, move |e| {
        let shortcut = e.ctrl_key() || e.alt_key() || e.meta_key();
        if e.repeat() || e.is_composing() || !is_play_key(&e.key(), shortcut) {
            return;
        }
        e.prevent_default(); // keep Space from scrolling
        press();
    });

    view! {
        <button class="pad" on:pointerdown=move |_| press()>
            {move || match phase.get() {
                Phase::Idle => view! { <p class="hint">"아무 키나 누르거나 탭해서 시작하고, 1초라고 느낄 때 다시 누르세요"</p> }.into_any(),
                Phase::Running { .. } => view! { <p class="hint">"…"</p> }.into_any(),
                Phase::Done(a) => view! {
                    <p class="time">{format!("{:.3}초", a.elapsed_ms / 1000.0)}</p>
                    <p class="diff">{format!("{:+.0}ms · {}", a.error_ms(), a.grade().label())}</p>
                }.into_any(),
            }}
        </button>
        <p class="best">{move || best.get().map(|b| format!("최고 기록: ±{b:.0}ms")).unwrap_or_default()}</p>
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    const BEST_KEY: &str = "one-second:best-error-ms";

    pub fn now_ms() -> f64 {
        web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or_default()
    }

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn load_best() -> Option<f64> {
        storage()?.get_item(BEST_KEY).ok()??.parse().ok()
    }

    pub fn save_best(err_ms: f64) {
        if let Some(s) = storage() {
            let _ = s.set_item(BEST_KEY, &err_ms.to_string());
        }
    }
}

#[cfg(not(feature = "hydrate"))]
mod browser {
    pub fn now_ms() -> f64 {
        0.0
    }
    pub fn load_best() -> Option<f64> {
        None
    }
    pub fn save_best(_: f64) {}
}
