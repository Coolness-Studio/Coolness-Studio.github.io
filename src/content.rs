#[derive(Clone, PartialEq)]
pub struct SectionLink {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct ShowcaseItem {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub href: &'static str,
    pub tone: &'static str,
}

pub fn section_links() -> Vec<SectionLink> {
    vec![
        SectionLink {
            label: "Archive",
            href: "#archive",
        },
        SectionLink {
            label: "Projects",
            href: "#projects",
        },
        SectionLink {
            label: "Media",
            href: "#media",
        },
        SectionLink {
            label: "About",
            href: "#about",
        },
    ]
}

pub fn featured_items() -> Vec<ShowcaseItem> {
    vec![
        ShowcaseItem {
            id: "projects",
            category: "Project",
            title: "Signal",
            href: "#projects",
            tone: "tone-sand",
        },
        ShowcaseItem {
            id: "media",
            category: "Film",
            title: "Frames",
            href: "#media",
            tone: "tone-ink",
        },
        ShowcaseItem {
            id: "archive",
            category: "Audio",
            title: "Sessions",
            href: "#archive",
            tone: "tone-forest",
        },
        ShowcaseItem {
            id: "notes",
            category: "Notes",
            title: "Index",
            href: "#about",
            tone: "tone-clay",
        },
    ]
}
