use std::collections::BTreeSet;
use leptos::{ev::{FocusEvent, KeyboardEvent, MouseEvent}, prelude::*};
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

/// Paints a [`shnj_core::Scene`] into a `<canvas>` using the 2D context.
///
/// This is the browser half of the rendering story: `shnj-core` produces the
/// pixels and this copies them in. The native frontend (`src/bin/native.rs`)
/// hands the very same bytes to SDL3 instead.
///
/// Only compiled for the hydrate bundle — the canvas APIs don't exist on the
/// server, where the `NodeRef` is empty anyway.
#[cfg(feature = "hydrate")]
fn paint(canvas: &web_sys::HtmlCanvasElement, scene: &shnj_core::Scene) {
    use wasm_bindgen::{Clamped, JsCast};

    let Ok(Some(ctx)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
        return;
    };

    let mut frame = shnj_core::Frame::new(canvas.width(), canvas.height());
    shnj_core::render(scene, &mut frame);

    // `Frame` is tightly packed, so it maps onto ImageData directly; RGBA32
    // byte order matches ImageData's, so no channel swizzling is needed.
    let data = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
        Clamped(frame.as_bytes()),
        frame.width(),
        frame.height(),
    );
    if let Ok(data) = data {
        let _ = ctx.put_image_data(&data, 0.0, 0.0);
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
    let focused = RwSignal::new(false);

    let on_mouse_move = move |ev: MouseEvent| *pos.write() = (ev.offset_x() as f64, ev.offset_y() as f64);
    let on_keydown = move |ev: KeyboardEvent| {
        if !(ev.repeat()) {
            keys.update(|k| {k.insert(ev.code());})
        }
    };
    let on_keyup = move |ev: KeyboardEvent| {
        keys.update(|k| {k.remove(&ev.code());})
    };
    let on_focus = move |_: FocusEvent| focused.set(true);
    // Keys can't be observed while unfocused, so drop them rather than letting
    // them stick as permanently-held.
    let on_blur = move |_: FocusEvent| {
        focused.set(false);
        keys.update(|k| k.clear());
    };

    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    // Redraw whenever input state changes. Everything here runs client-side in
    // WASM; no request is made to the server to produce a frame.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let scene = shnj_core::Scene {
            mouse: {
                let (x, y) = pos.get();
                (x as i32, y as i32)
            },
            keys: keys.get(),
            focused: focused.get(),
        };
        if let Some(canvas) = canvas_ref.get() {
            paint(&canvas, &scene);
        }
    });

    view! {
        <h1>"Welcome to Leptos!"</h1>

        <div class="center">
            <canvas
                node_ref=canvas_ref
                width = 480
                height = 480
                tabindex="0"
                on:mousemove=on_mouse_move
                on:keydown=on_keydown
                on:keyup=on_keyup
                on:focus=on_focus
                on:blur=on_blur
            />
        </div>

        <p>"Click the canvas to focus it, then move the mouse and hold keys."</p>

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
        <p>
            "SHNJ is a simple project exploring Leptos and its functionality."
        </p>
    }
}
