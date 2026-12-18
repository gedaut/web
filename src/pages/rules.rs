use leptos::prelude::*;

use crate::components::layout::reading_container::ReadingContainer;
use crate::components::markdown::co_markdown::COMarkdown;
use crate::components::seo::hreflang::HreflangLinks;

use crate::i18n::*;

#[component]
pub fn Rules() -> impl IntoView {
    let i18n = use_i18n();

    let markdown = move || match i18n.get_locale().as_str() {
        "cs" => include_str!("../../locales/cs/rules.md"),
        _ => include_str!("../../locales/en/rules.md"),
    };

    view! {
        <HreflangLinks />
        <ReadingContainer>
            {move || {
                view! {
                    <COMarkdown markdown=markdown() />
                }
            }}
        </ReadingContainer>
    }
}
