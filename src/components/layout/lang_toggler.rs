use leptos::prelude::*;
use leptos_i18n::{Locale as LocaleTrait, td_string};
use leptos_router::hooks::{use_location, use_navigate};

use crate::components::ui::button::*;
use crate::i18n::*;

fn next(current: Locale) -> Locale {
    let all = <Locale as LocaleTrait>::get_all();
    let index = all.iter().position(|l| *l == current).unwrap_or(0);
    all[(index + 1) % all.len()]
}

#[component]
pub fn LangToggle() -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let navigate = use_navigate();

    let on_click = move |_| {
        let pathname = location.pathname.get_untracked();
        let path = pathname.trim_matches('/');
        let slug = path.split_once('/').map_or("", |(_, slug)| slug);
        let lang = next(i18n.get_locale_untracked()).as_str();
        let new_path = if slug.is_empty() {
            format!("/{lang}")
        } else {
            format!("/{lang}/{slug}")
        };
        let new_url = format!(
            "{new_path}{}{}",
            location.search.get_untracked(),
            location.hash.get_untracked()
        );
        navigate(&new_url, Default::default());
    };

    view! {
        <Button on:click=on_click kind=ButtonKind::Solid(Color::Cyan)>
            {move || td_string!(next(i18n.get_locale()), layout.lang_name)}
        </Button>
    }
}
