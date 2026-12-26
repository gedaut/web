use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    ParamSegment, SsrMode, StaticSegment,
    components::{Outlet, ParentRoute, Route, Router, Routes},
    hooks::use_params_map,
    static_routes::{StaticParamsMap, StaticRoute},
};

use leptos_i18n::Locale as LocaleTrait;

use crate::i18n::{I18nContextProvider, Locale, use_i18n};

// import sites
use crate::pages::home::HomePage;
use crate::pages::legal::cookies::Cookies;
use crate::pages::legal::privacy::Privacy;
use crate::pages::legal::terms::Terms;
use crate::pages::rules::Rules;

// import layouts
use crate::components::layout::footer::Footer;
use crate::components::layout::navbar::Navbar;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let locales = <Locale as LocaleTrait>::get_all()
        .iter()
        .copied()
        .map(|locale| locale.as_str().to_owned())
        .collect::<Vec<_>>();

    view! {
        <Stylesheet id="leptos" href="/pkg/web.css"/>
        <Title text="Gedaut"/>

        <I18nContextProvider>
            <Router>
                <Routes fallback=|| view! { <NotFound/> }.into_view()>

                    // / -> default locale
                    <Route
                        path=StaticSegment("")
                        view=RootRedirect
                        ssr=SsrMode::Static(StaticRoute::new())
                    />

                    // /:lang/...
                    <ParentRoute
                        path=ParamSegment("lang")
                        view=LocaleLayout
                        ssr=SsrMode::Static(
                            StaticRoute::new().prerender_params(move || {
                                let locales = locales.clone();

                                async move {
                                    let mut params = StaticParamsMap::new();
                                    params.insert("lang", locales);
                                    params
                                }
                            })
                        )
                    >
                        <Route path=StaticSegment("") view=HomePage/>
                        <Route path=StaticSegment("rules") view=Rules/>
                        <Route path=StaticSegment("privacy-policy") view=Privacy/>
                        <Route path=StaticSegment("terms") view=Terms/>
                        <Route path=StaticSegment("cookies") view=Cookies/>
                    </ParentRoute>
                </Routes>
            </Router>
        </I18nContextProvider>
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>

                <AutoReload options=options.clone() />
                <HydrationScripts options/>

                <link
                    rel="icon"
                    type="image/svg+xml"
                    href="/favicon.svg"
                />

                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
fn RootRedirect() -> impl IntoView {
    let destination = format!("/{}", Locale::default().as_str());

    view! {
        <Meta http_equiv="refresh" content=format!("0; url={destination}")/>
        <a href=destination>"Gedaut"</a>
    }
}

#[component]
fn LocaleLayout() -> impl IntoView {
    let params = use_params_map();
    let i18n = use_i18n();

    let locale = Memo::new(move |_| {
        let params = params.read();
        let code = params.get_str("lang")?;

        <Locale as LocaleTrait>::get_all()
            .iter()
            .copied()
            .find(|locale| locale.as_str() == code)
    });

    // Set the initial locale synchronously before rendering children.
    if let Some(locale) = locale.get_untracked() {
        i18n.set_locale_untracked(locale);
    }

    // Keep the locale synchronized during client-side navigation.
    Effect::new(move |_| {
        if let Some(locale) = locale.get() {
            i18n.set_locale(locale);
        }
    });

    view! {
        <Show
            when=move || locale.get().is_some()
            fallback=|| view! { <NotFound/> }
        >
            <header>
                <Navbar/>
            </header>

            <main>
                <Outlet/>
            </main>

            <footer>
                <Footer/>
            </footer>
        </Show>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="min-h-screen flex items-center justify-center">
            <h1 class="text-3xl font-bold">
                "404 – Page not found"
            </h1>
        </div>
    }
}
