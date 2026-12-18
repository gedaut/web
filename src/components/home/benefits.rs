use crate::i18n::*;
use leptos::prelude::*;

#[component]
pub fn Benefits() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="
            border-y border-white/5
            bg-[var(--color-surface-900)]
        ">
            <div class="
                mx-auto w-full max-w-7xl
                px-6 py-24
            ">
                <div class="mb-14 text-center">
                    <p class="
                        text-sm font-bold uppercase
                        tracking-[0.2em]
                        text-[var(--color-primary)]
                    ">
                        {t!(i18n, home.benefits.label)}
                    </p>

                    <h2 class="
                        mt-4 text-3xl font-black uppercase
                        text-[var(--color-text)]
                        sm:text-4xl
                    ">
                        {t!(i18n, home.benefits.title)}
                    </h2>
                </div>

                <div class="grid gap-6 md:grid-cols-3">
                    <article class="
                        rounded-2xl border border-white/10
                        bg-[var(--color-surface-950)]
                        p-8 transition
                        hover:-translate-y-1
                        hover:border-[var(--color-primary)]/50
                    ">
                        <div class="text-4xl">"🤝"</div>

                        <h3 class="
                            mt-6 text-xl font-black
                            text-[var(--color-text)]
                        ">
                            {t!(i18n, home.benefits.teamwork.title)}
                        </h3>

                        <p class="
                            mt-3 leading-relaxed
                            text-[var(--color-text-muted)]
                        ">
                            {t!(i18n, home.benefits.teamwork.description)}
                        </p>
                    </article>

                    <article class="
                        rounded-2xl border border-white/10
                        bg-[var(--color-surface-950)]
                        p-8 transition
                        hover:-translate-y-1
                        hover:border-[var(--color-primary)]/50
                    ">
                        <div class="text-4xl">"⚡"</div>

                        <h3 class="
                            mt-6 text-xl font-black
                            text-[var(--color-text)]
                        ">
                            {t!(i18n, home.benefits.reflexes.title)}
                        </h3>

                        <p class="
                            mt-3 leading-relaxed
                            text-[var(--color-text-muted)]
                        ">
                            {t!(i18n, home.benefits.reflexes.description)}
                        </p>
                    </article>

                    <article class="
                        rounded-2xl border border-white/10
                        bg-[var(--color-surface-950)]
                        p-8 transition
                        hover:-translate-y-1
                        hover:border-[var(--color-primary)]/50
                    ">
                        <div class="text-4xl">"🧠"</div>

                        <h3 class="
                            mt-6 text-xl font-black
                            text-[var(--color-text)]
                        ">
                            {t!(i18n, home.benefits.tactics.title)}
                        </h3>

                        <p class="
                            mt-3 leading-relaxed
                            text-[var(--color-text-muted)]
                        ">
                            {t!(i18n, home.benefits.tactics.description)}
                        </p>
                    </article>
                </div>
            </div>
        </section>
    }
}
