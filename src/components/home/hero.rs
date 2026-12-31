use leptos::prelude::*;

use crate::components::ui::localized_a::LocalizedA;
use crate::i18n::*;
use crate::site::{RULES, SITE_NAME, TUTORIAL};

#[component]
pub fn Buttons() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="mt-9 flex flex-col justify-center gap-4 sm:flex-row">
            <LocalizedA href=TUTORIAL.slug attr:class="rounded-xl bg-gradient-to-r from-[var(--color-primary)] to-[var(--color-accent)] px-7 py-4 text-center font-bold text-[var(--color-surface-950)] transition hover:scale-[1.03]">
                {t!(i18n, home.hero.tutorial)}
            </LocalizedA>
            <LocalizedA href=RULES.slug attr:class="rounded-xl border border-white/15 px-7 py-4 text-center font-bold text-[var(--color-text)] transition hover:border-[var(--color-primary)]">
                {t!(i18n, home.hero.rules)}
            </LocalizedA>
        </div>
    }
}

#[component]
pub fn Hero() -> impl IntoView {
    let i18n = use_i18n();
    let chip = "absolute rounded-xl border border-white/10 bg-[var(--color-surface-900)] px-4 py-3 shadow-xl";

    view! {
        <section class="relative isolate flex min-h-[620px] items-center overflow-hidden">
            <div class="absolute -right-32 -top-32 -z-10 h-[500px] w-[500px] rounded-full bg-[var(--color-primary)] opacity-10 blur-[120px]"></div>
            <div class="absolute -bottom-40 -left-20 -z-10 h-[400px] w-[400px] rounded-full bg-[var(--color-accent)] opacity-10 blur-[100px]"></div>

            <div class="mx-auto grid w-full max-w-7xl items-center gap-12 px-6 py-20 lg:grid-cols-2">
                <div class="text-center">
                    <p class="text-sm font-bold uppercase tracking-[0.2em] text-[var(--color-primary)]">{t!(i18n, home.hero.label)}</p>
                    <h1 class="mt-4 bg-gradient-to-r from-[var(--color-primary)] to-[var(--color-accent)] bg-clip-text text-6xl font-black uppercase text-transparent sm:text-8xl">{SITE_NAME.to_uppercase()}</h1>
                    <p class="mt-6 text-2xl font-bold text-[var(--color-text)] sm:text-3xl">{t!(i18n, home.hero.title)}</p>
                    <p class="mx-auto mt-5 max-w-xl leading-relaxed text-[var(--color-text-muted)]">{t!(i18n, home.hero.lead)}</p>
                    <Buttons/>
                </div>

                <div class="relative mx-auto flex aspect-square w-full max-w-[420px] items-center justify-center">
                    <div class="absolute inset-4 rounded-full border border-white/10"></div>
                    <div class="absolute inset-12 rounded-full border border-white/10"></div>
                    <div class="absolute inset-20 rounded-full border border-white/10"></div>
                    <div class="flex h-48 w-48 items-center justify-center rounded-full bg-gradient-to-br from-[var(--color-primary)] to-[var(--color-accent)] shadow-[0_0_100px_rgba(45,212,191,0.25)] sm:h-56 sm:w-56">
                        <span class="text-8xl font-black text-[var(--color-surface-950)]">{SITE_NAME[..1].to_string()}</span>
                    </div>
                    <div class=format!("{chip} right-0 top-1/4")>
                        <p class="text-xs uppercase text-[var(--color-text-muted)]">{t!(i18n, home.hero.field)}</p>
                        <p class="font-black text-[var(--color-primary)]">{t!(i18n, home.hero.field_value)}</p>
                    </div>
                    <div class=format!("{chip} bottom-1/4 left-0")>
                        <p class="text-xs uppercase text-[var(--color-text-muted)]">{t!(i18n, home.hero.goal)}</p>
                        <p class="font-black text-[var(--color-primary)]">{t!(i18n, home.hero.goal_value)}</p>
                    </div>
                </div>
            </div>
        </section>
    }
}
