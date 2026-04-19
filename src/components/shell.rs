use yew::prelude::*;

use crate::content::SectionLink;

#[derive(Properties, PartialEq)]
pub struct ShellProps {
    pub links: Vec<SectionLink>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(Shell)]
pub fn shell(props: &ShellProps) -> Html {
    html! {
        <div class="page-shell">
            <header class="site-header">
                <a class="site-mark" href="#app">{ "CW" }</a>
                <nav class="site-nav" aria-label="Primary">
                    { for props.links.iter().map(view_link) }
                </nav>
            </header>
            <main class="site-main">
                { for props.children.iter() }
            </main>
        </div>
    }
}

fn view_link(link: &SectionLink) -> Html {
    html! {
        <a class="site-nav__link" href={link.href}>{ link.label }</a>
    }
}
