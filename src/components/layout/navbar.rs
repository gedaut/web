use crate::components::ui::localized_a::LocalizedA;
use leptos::prelude::*;

use crate::components::layout::lang_toggler::LangToggle;
use crate::components::layout::logo::Logo;
use crate::components::ui::button::{Button, ButtonKind, Color};
use crate::i18n::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let i18n = use_i18n();
    let open = RwSignal::new(false);

    let toggle = move |_| open.update(|v| *v = !*v);
    let close = move |_| open.set(false);

    view! {
        <nav class="
            sticky top-0 z-50
            backdrop-blur-md
            bg-[var(--color-navbar)]
            border-b border-[var(--color-border)]
        ">

            // ================= TOP BAR =================
            <div class="
                mx-auto flex w-full max-w-7xl
                items-center justify-between
                px-6 py-3
            ">

                // LOGO
                <Logo />

                // ================= DESKTOP =================
                <div class="hidden md:flex items-center gap-2">

                    <LocalizedA href="/">
                        <Button kind=ButtonKind::Transparent(Color::Cyan)>
                            {t!(i18n, layout.nav.home)}
                        </Button>
                    </LocalizedA>

                    <LocalizedA href="/rules">
                        <Button kind=ButtonKind::Transparent(Color::Cyan)>
                            {t!(i18n, layout.nav.rules)}
                        </Button>
                    </LocalizedA>

                    <div class="ml-2">
                        <LangToggle/>
                    </div>
                </div>

                // ================= HAMBURGER =================
                <button
                    class="
                        md:hidden
                        text-[var(--color-text)]
                        text-2xl
                        transition-transform duration-200
                        active:scale-90
                    "
                    on:click=toggle
                >
                    {move || if open.get() { "✕" } else { "☰" }}
                </button>

            </div>

            // ================= MOBILE MENU =================
            <div
                class="
                    md:hidden
                    overflow-hidden
                    border-t border-[var(--color-border)]
                    bg-[var(--color-navbar)]
                    transition-all duration-300
                "
                class:max-h-96=move || open.get()
                class:opacity-100=move || open.get()
                class:max-h-0=move || !open.get()
                class:opacity-0=move || !open.get()
                class:pointer-events-none=move || !open.get()
            >

                <div class="flex flex-col gap-2 px-6 py-3">

                    <LocalizedA href="/" on:click=close>
                        <Button kind=ButtonKind::Transparent(Color::Cyan)>
                            {t!(i18n, layout.nav.home)}
                        </Button>
                    </LocalizedA>

                    <LocalizedA href="/rules" on:click=close>
                        <Button kind=ButtonKind::Transparent(Color::Cyan)>
                            {t!(i18n, layout.nav.rules)}
                        </Button>
                    </LocalizedA>

                    <div class="pt-2">
                        <LangToggle/>
                    </div>

                </div>
            </div>
        </nav>
    }
}
