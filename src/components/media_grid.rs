use yew::prelude::*;

use crate::content::ShowcaseItem;

#[derive(Properties, PartialEq)]
pub struct MediaGridProps {
    pub items: Vec<ShowcaseItem>,
}

#[function_component(MediaGrid)]
pub fn media_grid(props: &MediaGridProps) -> Html {
    html! {
        <section class="grid-section" aria-label="Featured collection areas">
            <div class="section-heading">
                <span>{ "Selected" }</span>
                <span>{ "01" }</span>
            </div>
            <div class="media-grid">
                { for props.items.iter().map(view_item) }
            </div>
        </section>
    }
}

fn view_item(item: &ShowcaseItem) -> Html {
    html! {
        <article id={item.id} class={classes!("media-card", item.tone)}>
            <span class="media-card__category">{ item.category }</span>
            <a class="media-card__link" href={item.href}>
                <strong class="media-card__title">{ item.title }</strong>
            </a>
        </article>
    }
}
