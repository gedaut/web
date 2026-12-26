use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::app::NotFound;
use crate::components::layout::reading_container::ReadingContainer;
use crate::components::markdown::co_markdown::COMarkdown;
use crate::components::seo::meta::Seo;
use crate::i18n::use_i18n;
use crate::site::{SITE_NAME, TEXT_PAGES};

#[component]
pub fn TextPageView() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();

    move || {
        let slug = params.read().get_str("page").map(str::to_owned);
        let Some(page) = TEXT_PAGES.iter().find(|p| Some(p.slug) == slug.as_deref()) else {
            return view! { <NotFound/> }.into_any();
        };
        let locale = i18n.get_locale();
        let doc = page.doc(locale);

        view! {
            <Seo
                locale=locale
                slug=page.slug
                title=format!("{} | {SITE_NAME}", doc.title)
                description=doc.description
            />
            <ReadingContainer>
                <COMarkdown markdown=doc.body/>
            </ReadingContainer>
        }
        .into_any()
    }
}
