use leptos::prelude::*;
use leptos_i18n::Locale as LocaleTrait;
use leptos_meta::{Link as HeadLink, Meta, Title};
use leptos_router::hooks::use_location;

use crate::i18n::Locale;

fn url(lang: &str, page: &str) -> String {
    if page.is_empty() {
        format!("https://gedaut.org/{lang}")
    } else {
        format!("https://gedaut.org/{lang}/{page}")
    }
}

fn texts(lang: &str, page: &str) -> (&'static str, &'static str) {
    match (lang, page) {
        ("cs", "rules") => (
            "Pravidla | Gedaut",
            "Úplná pravidla míčového sportu Gedaut.",
        ),
        ("cs", "privacy-policy") => (
            "Ochrana osobních údajů | Gedaut",
            "Jak Gedaut nakládá s osobními údaji.",
        ),
        ("cs", "terms") => ("Podmínky užití | Gedaut", "Podmínky užití webu Gedaut."),
        ("cs", "cookies") => ("Cookies | Gedaut", "Jak web Gedaut používá cookies."),
        ("cs", _) => (
            "Gedaut – míčový sport",
            "Gedaut je míčový sport pro bazén i kruhové hřiště.",
        ),
        (_, "rules") => (
            "Rules | Gedaut",
            "The complete rules of Gedaut, a ball sport.",
        ),
        (_, "privacy-policy") => (
            "Privacy Policy | Gedaut",
            "How Gedaut handles personal data.",
        ),
        (_, "terms") => (
            "Terms of Service | Gedaut",
            "Terms of use of the Gedaut website.",
        ),
        (_, "cookies") => ("Cookies | Gedaut", "How the Gedaut website uses cookies."),
        _ => (
            "Gedaut – a ball sport",
            "Gedaut is a ball sport for a pool or a circular field.",
        ),
    }
}

#[component]
pub fn HreflangLinks() -> impl IntoView {
    // ("cs", "rules") z adresy /cs/rules
    let pathname = use_location().pathname.get_untracked();
    let path = pathname.trim_matches('/');
    let (lang, page) = path.split_once('/').unwrap_or((path, ""));

    let (title, description) = texts(lang, page);

    let alternates = <Locale as LocaleTrait>::get_all()
        .iter()
        .map(|l| {
            let code = l.as_str().to_owned();
            let href = url(l.as_str(), page);
            view! { <HeadLink rel="alternate" hreflang=code href=href/> }
        })
        .collect_view();

    view! {
        <Title text=title/>
        <Meta name="description" content=description/>
        <HeadLink rel="canonical" href=url(lang, page)/>
        {alternates}
    }
}
