use leptos::prelude::*;
use leptos_i18n::Locale as LocaleTrait;
use leptos_meta::{Link as HeadLink, Meta, Title};

use crate::i18n::Locale;
use crate::site::url;

#[component]
pub fn Seo(
    locale: Locale,
    slug: &'static str,
    title: String,
    description: &'static str,
) -> impl IntoView {
    let alternates = <Locale as LocaleTrait>::get_all()
        .iter()
        .map(|l| view! { <HeadLink rel="alternate" hreflang=l.as_str() href=url(*l, slug)/> })
        .collect_view();

    view! {
        <Title text=title/>
        <Meta name="description" content=description/>
        <HeadLink rel="canonical" href=url(locale, slug)/>
        {alternates}
        <HeadLink rel="alternate" hreflang="x-default" href=url(Locale::default(), slug)/>
    }
}
