use leptos::prelude::*;
use leptos_i18n::Locale as _;
use leptos_router::components::A;

use crate::i18n::use_i18n;

#[component]
pub fn LocalizedA(href: &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();

    let localized_href = move || {
        let lang = i18n.get_locale().as_str();
        let path = href.trim_start_matches('/');

        if path.is_empty() {
            format!("/{lang}/")
        } else {
            format!("/{lang}/{path}")
        }
    };

    view! {
        <A href=localized_href>
            {children()}
        </A>
    }
}
