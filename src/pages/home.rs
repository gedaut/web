use crate::components::home::Home;
use crate::components::seo::hreflang::HreflangLinks;
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <HreflangLinks />
        <Home />
    }
}
