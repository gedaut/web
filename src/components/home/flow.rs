use leptos::prelude::*;

use super::{Card, Section};
use crate::i18n::*;

#[component]
pub fn Flow() -> impl IntoView {
    let i18n = use_i18n();
    view! {
    <Section title=t!(i18n, home.flow.title).into_any()>
    <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
    <Card title=t!(i18n, home.flow.s1.title).into_any()>{t!(i18n, home.flow.s1.text)}</Card>
    <Card title=t!(i18n, home.flow.s2.title).into_any()>{t!(i18n, home.flow.s2.text)}</Card>
    <Card title=t!(i18n, home.flow.s3.title).into_any()>{t!(i18n, home.flow.s3.text)}</Card>
    <Card title=t!(i18n, home.flow.s4.title).into_any()>{t!(i18n, home.flow.s4.text)}</Card>
    </div>
    </Section>
        }
}
