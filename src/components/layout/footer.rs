use crate::components::layout::logo::Logo;
use crate::components::ui::localized_a::LocalizedA;
use crate::i18n::*;
use crate::site::{Place, TEXT_PAGES};
use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <footer class="
            mt-auto
            bg-[var(--color-navbar)]
            border-t border-[var(--color-border)]
            text-[var(--color-text)]
        ">
            <div class="max-w-6xl mx-auto px-4 py-8">

                // ================= TOP: LOGO & SOCIAL NETWORKS =================
                <div class="flex flex-col sm:flex-row items-center justify-between gap-4 pb-8">

                    // Logo
                    <Logo />

                    // Ikony sociálních sítí
                    <div class="flex items-center gap-5 text-lg opacity-60">
                        <a href="https://www.youtube.com/@gedaut" target="_blank" rel="noopener noreferrer" class="hover:text-[var(--color-primary)] transition-colors">"YouTube"</a>
                    </div>
                </div>

                // ================= BOTTOM: LEGISLATION & COPYRIGHT =================
                <div class="pt-6 border-t border-[var(--color-border)] flex flex-col md:flex-row items-center justify-between gap-4 text-xs opacity-60">

                    // Legal links
                <div class="flex flex-wrap justify-center gap-x-6 gap-y-2">
                    {TEXT_PAGES
                        .iter()
                        .filter(|page| page.place == Place::Footer)
                        .map(|page| view! {
                            <LocalizedA href=page.slug attr:class="hover:underline">
                                {move || page.doc(i18n.get_locale()).label}
                            </LocalizedA>
                        })
                        .collect_view()}
                </div>

                    // Copyright
                    <div class="text-center md:text-right">
                        "Copyright © GEDAUT. " {t!(i18n, layout.footer.rights_reserved)}
                    </div>
                </div>

            </div>
        </footer>
    }
}
