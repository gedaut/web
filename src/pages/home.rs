use leptos::prelude::*;
use leptos_i18n::td_string;

use crate::components::home::Home;
use crate::components::seo::meta::Seo;
use crate::i18n::use_i18n;

#[component]
pub fn HomePage() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        {move || {
            let locale = i18n.get_locale();
            view! {
                <Seo
                    locale=locale
                    slug=""
                    title=td_string!(locale, home.seo_title).to_owned()
                    description=td_string!(locale, home.seo_description)
                />
            }
        }}
        <Home />
    }
}
