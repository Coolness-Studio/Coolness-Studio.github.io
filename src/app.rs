use yew::prelude::*;

use crate::components::{hero::Hero, media_grid::MediaGrid, shell::Shell};
use crate::content::{featured_items, section_links};

#[function_component(App)]
pub fn app() -> Html {
    let items = featured_items();
    let links = section_links();

    html! {
        <Shell links={links}>
            <Hero />
            <MediaGrid items={items} />
        </Shell>
    }
}
