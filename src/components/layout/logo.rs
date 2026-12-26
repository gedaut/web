use crate::components::ui::localized_a::LocalizedA;
use leptos::prelude::*;

#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <LocalizedA href="/" attr:class="flex items-center gap-2">
            <img
                src="/favicon.svg"
                alt=""
                class="h-8 w-8 transition-transform hover:scale-105 duration-200"
            />
            <span class="font-black tracking-wide text-[var(--color-primary)] text-xl">
                "GEDAUT"
            </span>
        </LocalizedA>
    }
}
