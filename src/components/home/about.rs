use crate::i18n::*;
use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section
            id="about-game"
            class="mx-auto w-full max-w-7xl px-6 py-24"
        >
            <div class="mx-auto max-w-3xl text-center">
                <p class="
                    text-sm font-bold uppercase
                    tracking-[0.2em]
                    text-[var(--color-primary)]
                ">
                    {t!(i18n, home.about.label)}
                </p>

                <h2 class="
                    mt-4 text-3xl font-black uppercase
                    leading-tight text-[var(--color-text)]
                    sm:text-4xl md:text-5xl
                ">
                    {t!(i18n, home.about.title)}
                </h2>

                <p class="
                    mt-6 text-lg leading-relaxed
                    text-[var(--color-text-muted)]
                ">
                    {t!(i18n, home.about.paragraph_1)}
                </p>

                <p class="
                    mt-4 text-lg leading-relaxed
                    text-[var(--color-text-muted)]
                ">
                    {t!(i18n, home.about.paragraph_2)}
                </p>
            </div>
        </section>
    }
}
