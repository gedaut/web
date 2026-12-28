use crate::components::ui::localized_a::LocalizedA;
use crate::i18n::*;
use crate::site::{RULES, TUTORIAL};
use leptos::prelude::*;

#[component]
pub fn Cta() -> impl IntoView {
    let i18n = use_i18n();

    view! {
            <section class="px-6 pb-12">
                <div class="
                relative mx-auto max-w-6xl
                overflow-hidden rounded-3xl
                bg-gradient-to-br
                from-[var(--color-primary)]
                to-[var(--color-accent)]
                px-8 py-16 text-center
                sm:px-16
            ">
                    <div class="
                    absolute -right-20 -top-28
                    h-72 w-72 rounded-full
                    border-[40px] border-black/5
                "></div>

                    <div class="relative">
                        <h2 class="
                        text-3xl font-black uppercase
                        text-[var(--color-surface-950)]
                        sm:text-4xl md:text-5xl
                    ">
                            {t!(i18n, home.cta.title)}
                        </h2>

                        <p class="
                        mx-auto mt-5 max-w-xl
                        text-lg leading-relaxed
                        text-[var(--color-surface-950)]/80
                    ">
                            {t!(i18n, home.cta.description)}
                        </p>


    <div class="mt-8 flex flex-col items-center gap-4">
        <LocalizedA href=TUTORIAL.slug attr:class="inline-flex items-center justify-center gap-3 rounded-xl bg-[var(--color-surface-950)] px-8 py-4 font-bold text-[var(--color-text)] transition hover:scale-[1.03]">
            {t!(i18n, home.cta.tutorial)}
            <span aria-hidden="true">"→"</span>
        </LocalizedA>
        <LocalizedA href=RULES.slug attr:class="font-bold text-[var(--color-surface-950)] underline">
            {t!(i18n, home.cta.button)}
        </LocalizedA>
    </div>
                    </div>
                </div>
            </section>
        }
}
