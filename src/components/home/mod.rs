mod about;
mod benefits;
mod cta;
mod environments;
mod hero;

use leptos::prelude::*;

use about::About;
use benefits::Benefits;
use cta::Cta;
use environments::Environments;
use hero::Hero;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <main class="overflow-hidden pb-20">
            <Hero />
            <About />
            <Benefits />
            <Environments />
            <Cta />
        </main>
    }
}
