mod flow;
mod hero;
mod practice;
mod states;

use leptos::prelude::*;

#[component]
fn Card(title: AnyView, children: Children) -> impl IntoView {
    view! {
        <article class="rounded-2xl border border-white/10 bg-gradient-to-br from-white/5 to-transparent p-7 transition hover:-translate-y-1 hover:border-[var(--color-primary)]/50">
            <h3 class="text-xl font-black text-[var(--color-primary)]">{title}</h3>
            <div class="mt-3 leading-relaxed text-[var(--color-text-muted)]">{children()}</div>
        </article>
    }
}

#[component]
fn Section(title: AnyView, children: Children) -> impl IntoView {
    view! {
        <section class="mx-auto w-full max-w-7xl px-6 py-20">
            <h2 class="mb-10 text-center text-3xl font-black uppercase text-[var(--color-text)] sm:text-4xl">{title}</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div class="overflow-hidden bg-[var(--color-surface-950)] pb-12">
            <hero::Hero/>
            <flow::Flow/>
            <states::States/>
            <practice::Practice/>
        </div>
    }
}
