use crate::components::ui::button::*;
use crate::i18n::*;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

#[component]
pub fn LangToggle() -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let navigate = use_navigate();

    let on_click = move |_| {
        let pathname = location.pathname.get();

        let (old_prefix, new_prefix) = if pathname == "/cs" || pathname.starts_with("/cs/") {
            ("/cs", "/en")
        } else if pathname == "/en" || pathname.starts_with("/en/") {
            ("/en", "/cs")
        } else {
            return;
        };

        let suffix = pathname.strip_prefix(old_prefix).unwrap_or("");

        let new_path = format!("{new_prefix}{suffix}");

        let new_url = format!(
            "{}{}{}",
            new_path,
            location.search.get(),
            location.hash.get()
        );

        navigate(&new_url, Default::default());
    };

    view! {
        <Button
            on:click=on_click
            kind=ButtonKind::Solid(Color::Cyan)
        >
            {move || match i18n.get_locale() {
                Locale::cs => "English 🇬🇧",
                Locale::en => "Čeština 🇨🇿",
            }}
        </Button>
    }
}
