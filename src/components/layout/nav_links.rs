use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonKind, Color};
use crate::components::ui::localized_a::LocalizedA;
use crate::i18n::*;
use crate::site::{Place, TEXT_PAGES};

#[component]
pub fn NavLinks() -> impl IntoView {
    let i18n = use_i18n();

    let pages = TEXT_PAGES
        .iter()
        .filter(|page| page.place == Place::Menu)
        .map(|page| {
            view! {
                <LocalizedA href=page.slug>
                    <Button kind=ButtonKind::Transparent(Color::Cyan)>
                        {move || page.doc(i18n.get_locale()).label}
                    </Button>
                </LocalizedA>
            }
        })
        .collect_view();

    view! {
        <LocalizedA href="/">
            <Button kind=ButtonKind::Transparent(Color::Cyan)>
                {t!(i18n, layout.nav.home)}
            </Button>
        </LocalizedA>
        {pages}
    }
}
