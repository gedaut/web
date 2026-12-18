use crate::i18n::*;
use leptos::prelude::*;

#[component]
pub fn Environments() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="mx-auto w-full max-w-7xl px-6 py-24">
            <div class="mb-14 text-center">
                <p class="
                    text-sm font-bold uppercase
                    tracking-[0.2em]
                    text-[var(--color-primary)]
                ">
                    {t!(i18n, home.environments.label)}
                </p>

                <h2 class="
                    mt-4 text-3xl font-black uppercase
                    text-[var(--color-text)]
                    sm:text-4xl md:text-5xl
                ">
                    {t!(i18n, home.environments.title)}
                </h2>

                <p class="
                    mx-auto mt-5 max-w-2xl
                    text-lg leading-relaxed
                    text-[var(--color-text-muted)]
                ">
                    {t!(i18n, home.environments.description)}
                </p>
            </div>

            <div class="grid gap-6 md:grid-cols-2">
                <article class="
                    relative overflow-hidden rounded-3xl
                    border border-white/10
                    bg-gradient-to-br
                    from-sky-500/10
                    to-[var(--color-surface-900)]
                    p-8 sm:p-10
                ">
                    <div class="text-5xl">"🌊"</div>

                    <h3 class="
                        mt-8 text-2xl font-black
                        text-[var(--color-text)]
                    ">
                        {t!(i18n, home.environments.water.title)}
                    </h3>

                    <p class="
                        mt-3 max-w-md leading-relaxed
                        text-[var(--color-text-muted)]
                    ">
                        {t!(i18n, home.environments.water.description)}
                    </p>
                </article>

                <article class="
                    relative overflow-hidden rounded-3xl
                    border border-white/10
                    bg-gradient-to-br
                    from-emerald-500/10
                    to-[var(--color-surface-900)]
                    p-8 sm:p-10
                ">
                    <div class="text-5xl">"🏟️"</div>

                    <h3 class="
                        mt-8 text-2xl font-black
                        text-[var(--color-text)]
                    ">
                        {t!(i18n, home.environments.land.title)}
                    </h3>

                    <p class="
                        mt-3 max-w-md leading-relaxed
                        text-[var(--color-text-muted)]
                    ">
                        {t!(i18n, home.environments.land.description)}
                    </p>
                </article>
            </div>
        </section>
    }
}
