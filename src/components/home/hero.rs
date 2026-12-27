use crate::components::ui::localized_a::LocalizedA;
use crate::i18n::*;
use leptos::prelude::*;

#[component]
pub fn Hero() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="
            relative isolate overflow-hidden
            min-h-[620px]
            flex items-center
            bg-[var(--color-surface-950)]
        ">
            <div class="
                absolute inset-0 -z-10
                bg-gradient-to-br
                from-[var(--color-surface-950)]
                via-[var(--color-surface-900)]
                to-[var(--color-surface-950)]
            "></div>

            <div class="
                absolute -right-32 -top-32 -z-10
                h-[500px] w-[500px]
                rounded-full bg-[var(--color-primary)]
                opacity-10 blur-[120px]
            "></div>

            <div class="
                absolute -bottom-40 -left-20 -z-10
                h-[400px] w-[400px]
                rounded-full bg-[var(--color-accent)]
                opacity-10 blur-[100px]
            "></div>

            <div class="
                mx-auto grid w-full max-w-7xl
                grid-cols-1 items-center
                gap-12 px-6 py-24
                lg:grid-cols-2
            ">
                <div class="text-center lg:text-left">
                    <div class="
                        mb-6 inline-flex items-center gap-2
                        rounded-full
                        border border-[var(--color-primary)]/30
                        bg-[var(--color-primary)]/10
                        px-4 py-2
                        text-xs font-bold uppercase tracking-[0.18em]
                        text-[var(--color-primary)]
                    ">
                        {t!(i18n, home.hero.label)}
                    </div>

                    <h1 class="
                        text-6xl font-black uppercase
                        tracking-tight leading-[0.95]
                        text-[var(--color-text)]
                        sm:text-7xl md:text-8xl
                    ">
                        "GEDAUT"
                    </h1>

                    <p class="
                        mt-6 text-2xl font-bold
                        leading-snug text-[var(--color-primary)]
                        sm:text-3xl
                    ">
                        {t!(i18n, home.hero.title)}
                    </p>

                    <p class="
                        mx-auto mt-5 max-w-xl
                        text-base leading-relaxed
                        text-[var(--color-text-muted)]
                        lg:mx-0 lg:text-lg
                    ">
                        {t!(i18n, home.hero.description)}
                    </p>

                    <div class="
                        mt-9 flex flex-col justify-center
                        gap-4 sm:flex-row lg:justify-start
                    ">
                        <LocalizedA
                            href="/rules"
                            attr:class="
                                inline-flex items-center justify-center
                                gap-3 rounded-xl
                                bg-[var(--color-primary)]
                                px-7 py-4 font-bold
                                text-[var(--color-surface-950)]
                                transition hover:scale-[1.03]
                            "
                        >
                            {t!(i18n, home.hero.rules)}
                            <span aria-hidden="true">"→"</span>
                        </LocalizedA>

                        <a // TODO: maybe make a dedicated page to this and use A element
                            href="#about-game"
                            class="
                                inline-flex items-center justify-center
                                rounded-xl border border-white/15
                                px-7 py-4 font-bold
                                text-[var(--color-text)]
                                transition
                                hover:border-[var(--color-primary)]
                                hover:bg-white/5
                            "
                        >
                            {t!(i18n, home.hero.learn_more)}
                        </a>
                    </div>
                </div>

                <div class="
                    relative mx-auto flex aspect-square
                    w-full max-w-[420px]
                    items-center justify-center
                ">
                    <div class="
                        absolute inset-4 rounded-full
                        border border-white/10
                    "></div>

                    <div class="
                        absolute inset-12 rounded-full
                        border border-white/10
                    "></div>

                    <div class="
                        absolute inset-20 rounded-full
                        border border-white/10
                    "></div>

                    <div class="
                        relative flex h-48 w-48
                        items-center justify-center
                        rounded-full
                        bg-gradient-to-br
                        from-[var(--color-primary)]
                        to-[var(--color-accent)]
                        shadow-[0_0_100px_rgba(45,212,191,0.25)]
                        sm:h-56 sm:w-56
                    ">
                        <span class="
                            text-8xl font-black
                            text-[var(--color-surface-950)]
                        ">
                            "G"
                        </span>
                    </div>

                    <div class="
                        absolute right-0 top-1/4
                        rounded-xl border border-white/10
                        bg-[var(--color-surface-900)]
                        px-4 py-3 shadow-xl
                    ">
                        <p class="
                            text-xs font-bold uppercase
                            tracking-wider
                            text-[var(--color-text-muted)]
                        ">
                            {t!(i18n, home.hero.environment_label)}
                        </p>
                        <p class="
                            mt-1 font-black
                            text-[var(--color-primary)]
                        ">
                            {t!(i18n, home.hero.environment_value)}
                        </p>
                    </div>

                    <div class="
                        absolute bottom-1/4 left-0
                        rounded-xl border border-white/10
                        bg-[var(--color-surface-900)]
                        px-4 py-3 shadow-xl
                    ">
                        <p class="
                            text-xs font-bold uppercase
                            tracking-wider
                            text-[var(--color-text-muted)]
                        ">
                            {t!(i18n, home.hero.principle_label)}
                        </p>
                        <p class="
                            mt-1 font-black
                            text-[var(--color-primary)]
                        ">
                            {t!(i18n, home.hero.principle_value)}
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}
