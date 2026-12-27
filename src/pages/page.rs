use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::app::NotFound;
use crate::components::seo::meta::Seo;
use crate::i18n::use_i18n;
use crate::site::{PAGES, SITE_NAME};

#[component]
pub fn PageView() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();

    move || {
        let slug = params.read().get_str("page").unwrap_or_default().to_owned();
        let Some(page) = PAGES.iter().find(|p| p.slug == slug) else {
            return view! { <NotFound/> }.into_any();
        };
        let locale = i18n.get_locale();
        let doc = page.doc(locale);

        view! {
            <Seo
                locale=locale
                slug=page.slug
                title=if page.slug.is_empty() { doc.title.to_owned() } else { format!("{} | {SITE_NAME}", doc.title) }
                description=doc.description
            />
            {(page.view)(doc.body)}
        }
        .into_any()
    }
}
