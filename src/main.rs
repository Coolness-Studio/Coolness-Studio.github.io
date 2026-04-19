mod app;
mod components;
mod content;

fn main() {
    yew::Renderer::<app::App>::new().render();
}
