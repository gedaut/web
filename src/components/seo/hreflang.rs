use leptos::prelude::*;
use leptos_i18n::Locale as LocaleTrait;
use leptos_meta::Link as HeadLink;
use leptos_router::hooks::use_location;

use crate::i18n::Locale;

#[component]
pub fn HreflangLinks() -> impl IntoView {
    let location = use_location();

    let locales: Vec<String> = <Locale as LocaleTrait>::get_all()
        .iter()
        .map(|locale| locale.as_str().to_owned())
        .collect();

    let alternate_links = move || {
        let pathname = location.pathname.get();

        let page_path = pathname
            .trim_start_matches('/')
            .split_once('/')
            .map(|(_, path)| path.trim_matches('/'))
            .unwrap_or("");

        locales
            .iter()
            .map(|lang| {
                let href = if page_path.is_empty() {
                    format!("https://gedaut.org/{lang}/")
                } else {
                    format!("https://gedaut.org/{lang}/{page_path}")
                };

                (lang.clone(), href)
            })
            .collect::<Vec<_>>()
    };

    view! {
        <For
            each=move || alternate_links()
            key=|(lang, href)| (lang.clone(), href.clone())
            children=move |(lang, href)| {
                view! {
                    <HeadLink
                        id=format!("hreflang-{lang}")
                        rel="alternate"
                        hreflang=lang
                        href=href
                    />
                }
            }
        />
    }
}
