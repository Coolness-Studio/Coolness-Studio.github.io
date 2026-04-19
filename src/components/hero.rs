use yew::prelude::*;

#[function_component(Hero)]
pub fn hero() -> Html {
    html! {
        <section id="about" class="hero" aria-labelledby="site-title">
            <div class="hero__badge">{ "Rust + WASM" }</div>
            <h1 id="site-title" class="hero__title">{ "A minimal home for community work." }</h1>
            <p class="hero__meta">{ "Collect. Organize. Grow." }</p>
        </section>
    }
}
