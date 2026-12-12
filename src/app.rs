use std::collections::BTreeSet;
use leptos::{ev::{FocusEvent, KeyboardEvent, MouseEvent, keydown}, prelude::*};
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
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
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/shnj.css"/>

        // sets the document title
        <Title text="Welcome to Leptos"/>

        // content for this welcome page
        <Router>
            <nav>
                <A href="/">"Home"</A>
                <A href="/about">"About"</A>
            </nav>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=path!("/")      view=HomePage/>
                    <Route path=path!("/about") view=AboutPage/>
                </Routes>
            </main>
        </Router>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    let pos = RwSignal::new((0.0, 0.0));
    let keys = RwSignal::new(BTreeSet::<String>::new());

    let on_mouse_move = move |ev: MouseEvent| *pos.write() = (ev.offset_x() as f64, ev.offset_y() as f64);
    let on_keydown = move |ev: KeyboardEvent| {
        leptos::logging::log!("keydown: {}", ev.code());
        if !(ev.repeat()) {
            keys.update(|k| {k.insert(ev.code());})
        }
    };
    let on_keyup = move |ev: KeyboardEvent| {
        leptos::logging::log!("keyup: {}", ev.code());
        keys.update(|k| {k.remove(&ev.code());})
    };
    let on_blur = move |_: FocusEvent| leptos::logging::log!("Window Blurred");

    view! {
        <h1>"Welcome to Leptos!"</h1>

        <canvas
            width = 480
            height = 480
            tabindex="0"
            on:mousemove=on_mouse_move
            on:keydown=on_keydown
            on:keyup=on_keyup
            on:blur=on_blur
        />

        <div class="center">
            <button on:click=on_click>"Click Me: " {count}</button>
        </div>

        <p>{move || format!("{:?}", pos.get())}</p>
        <p>{move || format!("{:?}", keys.get())}</p>
    }
}

#[component]
fn AboutPage() -> impl IntoView {
    view! {
        <h1>"What is SHNJ?"</h1>
        <body>
            "SHNJ is a simple project exploring Leptos and its functionality."
        </body>
    }
}
