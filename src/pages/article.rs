use leptos::prelude::*;

use crate::components::layout::reading_container::ReadingContainer;
use crate::components::markdown::co_markdown::COMarkdown;

pub fn article(body: &'static str) -> AnyView {
    view! {
        <ReadingContainer>
            <COMarkdown markdown=body/>
        </ReadingContainer>
    }
    .into_any()
}
