use leptos::prelude::*;

use crate::components::layout::reading_container::ReadingContainer;
use crate::components::markdown::co_markdown::COMarkdown;

// soubory patří do složky public/
const PHOTOS: &[&str] = &["/favicon.svg"];

pub fn tutorial(body: &'static str) -> AnyView {
    let photos = PHOTOS
        .iter()
        .map(|src| view! { <img src=*src alt="" class="w-full rounded-xl"/> })
        .collect_view();

    view! {
        <ReadingContainer>
            <COMarkdown markdown=body/>
            <div class="mt-8 grid gap-4 sm:grid-cols-2">{photos}</div>
        </ReadingContainer>
    }
    .into_any()
}
