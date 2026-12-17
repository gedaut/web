use leptos::prelude::*;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <main class="overflow-hidden pb-20">

            // HERO
            <section class="
                relative isolate overflow-hidden
                min-h-[620px]
                flex items-center
                bg-[var(--color-surface-950)]
            ">
                // Dekorativní pozadí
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
                    rounded-full
                    bg-[var(--color-primary)]
                    opacity-10 blur-[120px]
                "></div>

                <div class="
                    absolute -bottom-40 -left-20 -z-10
                    h-[400px] w-[400px]
                    rounded-full
                    bg-[var(--color-accent)]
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
                            rounded-full border border-[var(--color-primary)]/30
                            bg-[var(--color-primary)]/10
                            px-4 py-2
                            text-xs font-bold uppercase tracking-[0.18em]
                            text-[var(--color-primary)]
                        ">
                            "Týmový míčový sport"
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
                            leading-snug
                            text-[var(--color-primary)]
                            sm:text-3xl
                        ">
                            "Jeden míč. Týmy proti sobě. Hra plná zvratů."
                        </p>

                        <p class="
                            mx-auto mt-5 max-w-xl
                            text-base leading-relaxed
                            text-[var(--color-text-muted)]
                            lg:mx-0 lg:text-lg
                        ">
                            "Dynamický týmový sport, ve kterém rozhoduje postřeh,
                            spolupráce a správné načasování. Ať už jsi v bazénu,
                            nebo mimo něj."
                        </p>

                        <div class="
                            mt-9 flex flex-col justify-center
                            gap-4 sm:flex-row
                            lg:justify-start
                        ">
                            <a
                                href="/rules"
                                class="
                                    inline-flex items-center justify-center
                                    gap-3 rounded-xl
                                    bg-[var(--color-primary)]
                                    px-7 py-4
                                    font-bold
                                    text-[var(--color-surface-950)]
                                    transition hover:scale-[1.03]
                                "
                            >
                                "Poznat pravidla"
                                <span aria-hidden="true">"→"</span>
                            </a>

                            <a
                                href="#o-hre"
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
                                "Co je Gedaut?"
                            </a>
                        </div>
                    </div>

                    // Dekorativní grafika místo vodní fotografie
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
                            <p class="text-xs font-bold uppercase tracking-wider text-[var(--color-text-muted)]">
                                "Prostředí"
                            </p>
                            <p class="mt-1 font-black text-[var(--color-primary)]">
                                "Voda i souš"
                            </p>
                        </div>

                        <div class="
                            absolute bottom-1/4 left-0
                            rounded-xl border border-white/10
                            bg-[var(--color-surface-900)]
                            px-4 py-3 shadow-xl
                        ">
                            <p class="text-xs font-bold uppercase tracking-wider text-[var(--color-text-muted)]">
                                "Rozhoduje"
                            </p>
                            <p class="mt-1 font-black text-[var(--color-primary)]">
                                "Týmová hra"
                            </p>
                        </div>
                    </div>
                </div>
            </section>


            // O HŘE
            <section
                id="o-hre"
                class="mx-auto max-w-6xl px-6 py-24"
            >
                <div class="mx-auto max-w-3xl text-center">
                    <p class="
                        text-sm font-bold uppercase
                        tracking-[0.2em]
                        text-[var(--color-primary)]
                    ">
                        "Seznam se s Gedautem"
                    </p>

                    <h2 class="
                        mt-4 text-3xl font-black uppercase
                        leading-tight text-[var(--color-text)]
                        sm:text-4xl md:text-5xl
                    ">
                        "Sport, ve kterém záleží na každém okamžiku."
                    </h2>

                    <p class="
                        mt-6 text-lg leading-relaxed
                        text-[var(--color-text-muted)]
                    ">
                        "Gedaut je týmový míčový sport, ve kterém se střetává
                        rychlost, přesnost, taktika a spolupráce. Hráči musí
                        sledovat dění kolem sebe, správně reagovat a využívat
                        příležitosti, které se během hry naskytnou."
                    </p>

                    <p class="
                        mt-4 text-lg leading-relaxed
                        text-[var(--color-text-muted)]
                    ">
                        "Nestačí jen dobře zahrát míč. Důležité je také
                        porozumět hře, spolupracovat s týmem a předvídat
                        následující situaci."
                    </p>
                </div>
            </section>


            // PROČ HRÁT
            <section class="
                border-y border-white/5
                bg-[var(--color-surface-900)]
                px-6 py-24
            ">
                <div class="mx-auto max-w-6xl">
                    <div class="mb-14 text-center">
                        <p class="
                            text-sm font-bold uppercase
                            tracking-[0.2em]
                            text-[var(--color-primary)]
                        ">
                            "Více než jen míč"
                        </p>

                        <h2 class="
                            mt-4 text-3xl font-black uppercase
                            text-[var(--color-text)]
                            sm:text-4xl
                        ">
                            "Proč hrát Gedaut?"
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
                                "Týmová spolupráce"
                            </h3>
                            <p class="
                                mt-3 leading-relaxed
                                text-[var(--color-text-muted)]
                            ">
                                "Úspěch není jen o jednotlivci. Sleduj svůj tým,
                                komunikuj a hraj společně."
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
                                "Postřeh a rychlost"
                            </h3>
                            <p class="
                                mt-3 leading-relaxed
                                text-[var(--color-text-muted)]
                            ">
                                "Situace se mění a ty musíš být připraven
                                rychle reagovat."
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
                                "Taktika a rozhodování"
                            </h3>
                            <p class="
                                mt-3 leading-relaxed
                                text-[var(--color-text-muted)]
                            ">
                                "Rozhoduje nejen to, co uděláš, ale také kdy
                                a jak to uděláš."
                            </p>
                        </article>
                    </div>
                </div>
            </section>


            // KDE HRÁT
            <section class="mx-auto max-w-6xl px-6 py-24">
                <div class="mb-14 text-center">
                    <p class="
                        text-sm font-bold uppercase
                        tracking-[0.2em]
                        text-[var(--color-primary)]
                    ">
                        "Žádné hranice bazénu"
                    </p>

                    <h2 class="
                        mt-4 text-3xl font-black uppercase
                        text-[var(--color-text)]
                        sm:text-4xl md:text-5xl
                    ">
                        "Gedaut se přizpůsobí prostředí."
                    </h2>

                    <p class="
                        mx-auto mt-5 max-w-2xl
                        text-lg leading-relaxed
                        text-[var(--color-text-muted)]
                    ">
                        "Gedaut není omezený pouze na vodní prostředí.
                        Hrát ho můžeš v bazénu i mimo něj."
                    </p>
                </div>

                <div class="grid gap-6 md:grid-cols-2">
                    <article class="
                        relative overflow-hidden rounded-3xl
                        border border-white/10
                        bg-gradient-to-br
                        from-sky-500/10
                        to-[var(--color-surface-900)]
                        p-8 sm:p-10
                    ">
                        <div class="text-5xl">"🌊"</div>
                        <h3 class="
                            mt-8 text-2xl font-black
                            text-[var(--color-text)]
                        ">
                            "Ve vodě"
                        </h3>
                        <p class="
                            mt-3 max-w-md leading-relaxed
                            text-[var(--color-text-muted)]
                        ">
                            "Bazénové prostředí nabízí vlastní dynamiku
                            a specifický způsob pohybu při hře."
                        </p>
                    </article>

                    <article class="
                        relative overflow-hidden rounded-3xl
                        border border-white/10
                        bg-gradient-to-br
                        from-emerald-500/10
                        to-[var(--color-surface-900)]
                        p-8 sm:p-10
                    ">
                        <div class="text-5xl">"🏟️"</div>
                        <h3 class="
                            mt-8 text-2xl font-black
                            text-[var(--color-text)]
                        ">
                            "Mimo bazén"
                        </h3>
                        <p class="
                            mt-3 max-w-md leading-relaxed
                            text-[var(--color-text-muted)]
                        ">
                            "Gedaut lze hrát i na suchu. K jeho hraní
                            tedy nemusíš mít k dispozici bazén."
                        </p>
                    </article>
                </div>
            </section>


            // ZÁVĚREČNÁ VÝZVA
            <section class="px-6 pb-12">
                <div class="
                    relative mx-auto max-w-6xl
                    overflow-hidden rounded-3xl
                    bg-gradient-to-br
                    from-[var(--color-primary)]
                    to-[var(--color-accent)]
                    px-8 py-16 text-center
                    sm:px-16
                ">
                    <div class="
                        absolute -right-20 -top-28
                        h-72 w-72 rounded-full
                        border-[40px] border-black/5
                    "></div>

                    <div class="relative">
                        <h2 class="
                            text-3xl font-black uppercase
                            text-[var(--color-surface-950)]
                            sm:text-4xl md:text-5xl
                        ">
                            "Chceš poznat Gedaut?"
                        </h2>

                        <p class="
                            mx-auto mt-5 max-w-xl
                            text-lg leading-relaxed
                            text-[var(--color-surface-950)]/80
                        ">
                            "Zjisti, jak se hraje, poznej pravidla
                            a připrav se na první hru."
                        </p>

                        <a
                            href="/rules"
                            class="
                                mt-8 inline-flex items-center
                                justify-center gap-3
                                rounded-xl
                                bg-[var(--color-surface-950)]
                                px-8 py-4 font-bold
                                text-[var(--color-text)]
                                transition hover:scale-[1.03]
                            "
                        >
                            "Přejít na pravidla"
                            <span aria-hidden="true">"→"</span>
                        </a>
                    </div>
                </div>
            </section>

        </main>
    }
}
