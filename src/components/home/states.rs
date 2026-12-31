use leptos::prelude::*;

use super::{Card, Section};
use crate::i18n::*;

#[component]
pub fn States() -> impl IntoView {
    let i18n = use_i18n();
    view! {
    <Section title=t!(i18n, home.states.title).into_any()>
    <div class="grid gap-6 md:grid-cols-2">
    <Card title=view! { <span class="mr-2 opacity-50">"🛡️"</span>{t!(i18n, home.states.shield.name)} }.into_any()>
    <p>{t!(i18n, home.states.shield.text)}</p>
    <p class="mt-4"><strong class="text-[var(--color-text)]">{t!(i18n, home.states.gain)}": "</strong>{t!(i18n, home.states.shield.gain)}</p>
    <p class="mt-2"><strong class="text-[var(--color-text)]">{t!(i18n, home.states.lose)}": "</strong>{t!(i18n, home.states.shield.lose)}</p>
    </Card>
    <Card title=view! { <span class="mr-2 opacity-50">"⛓️"</span>{t!(i18n, home.states.bind.name)} }.into_any()>
    <p>{t!(i18n, home.states.bind.text)}</p>
    <p class="mt-4"><strong class="text-[var(--color-text)]">{t!(i18n, home.states.gain)}": "</strong>{t!(i18n, home.states.bind.gain)}</p>
    <p class="mt-2"><strong class="text-[var(--color-text)]">{t!(i18n, home.states.lose)}": "</strong>{t!(i18n, home.states.bind.lose)}</p>
    </Card>
    <Card title=t!(i18n, home.states.fuse.title).into_any()>{t!(i18n, home.states.fuse.text)}</Card>
    <Card title=t!(i18n, home.states.chain.title).into_any()>{t!(i18n, home.states.chain.text)}</Card>
    </div>
    </Section>
        }
}
