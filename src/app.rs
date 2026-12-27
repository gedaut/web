use leptos::prelude::*;
use leptos_i18n::{Locale as LocaleTrait, td_string};
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    ParamSegment, SsrMode, StaticSegment,
    components::{Outlet, ParentRoute, Route, Router, Routes},
    hooks::use_params_map,
    static_routes::{StaticParamsMap, StaticRoute},
};

use crate::components::layout::footer::Footer;
use crate::components::layout::navbar::Navbar;
use crate::i18n::{I18nContextProvider, Locale, use_i18n};
use crate::pages::home::HomePage;
use crate::pages::text::TextPageView;
use crate::site::{SITE_NAME, TEXT_PAGES};

fn prerender(with_pages: bool) -> SsrMode {
    SsrMode::Static(StaticRoute::new().prerender_params(move || async move {
        let mut params = StaticParamsMap::new();
        let locales = <Locale as LocaleTrait>::get_all()
            .iter()
            .map(|l| l.as_str().to_owned())
            .collect::<Vec<_>>();
        params.insert("lang", locales);
        if with_pages {
            let slugs = TEXT_PAGES
                .iter()
                .map(|p| p.slug.to_owned())
                .collect::<Vec<_>>();
            params.insert("page", slugs);
        }
        params
    }))
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/web.css"/>
        <Title text=SITE_NAME/>

        <I18nContextProvider>
            <Router>
                <Routes fallback=|| view! { <NotFound/> }.into_view()>
                    <Route
                        path=StaticSegment("")
                        view=RootRedirect
                        ssr=SsrMode::Static(StaticRoute::new())
                    />
                    <ParentRoute path=ParamSegment("lang") view=LocaleLayout>
                        <Route path=StaticSegment("") view=HomePage ssr=prerender(false)/>
                        <Route path=ParamSegment("page") view=TextPageView ssr=prerender(true)/>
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
                <link rel="icon" type="image/svg+xml" href="/favicon.svg"/>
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
        <a href=destination>{SITE_NAME}</a>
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

    if let Some(locale) = locale.get_untracked() {
        i18n.set_locale_untracked(locale);
    }

    Effect::new(move |_| {
        if let Some(locale) = locale.get() {
            i18n.set_locale(locale);
        }
    });

    view! {
        <Show when=move || locale.get().is_some() fallback=|| view! { <NotFound/> }>
            <header><Navbar/></header>
            <main><Outlet/></main>
            <Footer/>
        </Show>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    let links = <Locale as LocaleTrait>::get_all()
        .iter()
        .map(|locale| {
            view! {
                <a href=format!("/{}", locale.as_str()) class="underline">
                    {td_string!(*locale, layout.not_found)}
                </a>
            }
        })
        .collect_view();

    view! {
        <div class="min-h-screen flex flex-col items-center justify-center gap-4 bg-[var(--color-bg)] text-[var(--color-text)]">
            <h1 class="text-6xl font-black text-[var(--color-primary)]">"404"</h1>
            {links}
        </div>
    }
}
