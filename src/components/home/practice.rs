use leptos::prelude::*;

use super::hero::Buttons;
use super::{Card, Section};
use crate::i18n::*;

#[component]
pub fn Practice() -> impl IntoView {
    let i18n = use_i18n();
    view! {
    <Section title=t!(i18n, home.practice.title).into_any()>
    <p class="-mt-6 mb-10 text-center text-lg text-[var(--color-text-muted)]">{t!(i18n, home.practice.lead)}</p>
    <div class="grid gap-6 sm:grid-cols-2">
    <Card title=t!(i18n, home.practice.read.title).into_any()>{t!(i18n, home.practice.read.text)}</Card>
    <Card title=t!(i18n, home.practice.guess.title).into_any()>{t!(i18n, home.practice.guess.text)}</Card>
    <Card title=t!(i18n, home.practice.tempo.title).into_any()>{t!(i18n, home.practice.tempo.text)}</Card>
    <Card title=t!(i18n, home.practice.rescue.title).into_any()>{t!(i18n, home.practice.rescue.text)}</Card>
    </div>
    </Section>
    <section class="mx-auto max-w-5xl px-6">
        <div class="rounded-3xl bg-gradient-to-br from-[var(--color-primary)] to-[var(--color-accent)] px-8 py-14 text-center text-[var(--color-surface-950)]">
            <h2 class="text-3xl font-black italic sm:text-5xl">{t!(i18n, home.ghost.title)}</h2>
            <p class="mx-auto mt-4 max-w-2xl text-lg">{t!(i18n, home.ghost.text)}</p>
        </div>
    </section>
    <Section title=t!(i18n, home.field.title).into_any()>
    <div class="grid gap-6 md:grid-cols-2">
    <Card title=t!(i18n, home.field.pool).into_any()>{t!(i18n, home.field.pool_text)}</Card>
    <Card title=t!(i18n, home.field.land).into_any()>{t!(i18n, home.field.land_text)}</Card>
    </div>
    <p class="mt-6 text-center text-[var(--color-text-muted)]">{t!(i18n, home.field.ball)}</p>
    </Section>
    <section class="px-6 py-16 text-center">
        <h2 class="text-3xl font-black uppercase text-[var(--color-text)] sm:text-4xl">{t!(i18n, home.cta.title)}</h2>
        <p class="mt-4 text-lg text-[var(--color-text-muted)]">{t!(i18n, home.cta.text)}</p>
        <Buttons/>
    </section>
        }
}
