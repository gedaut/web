use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

use crate::i18n::I18nContextProvider;

// import sites
use crate::pages::home::HomePage;
use crate::pages::legal::cookies::Cookies;
use crate::pages::legal::privacy::Privacy;
use crate::pages::legal::terms::Terms;
use crate::pages::rules::Rules;

// import layouts
use crate::components::layout::footer::Footer;
use crate::components::layout::navbar::Navbar;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <link rel="shortcut icon" type="image/svg" href="/favicon.svg"/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/web.css"/>

        // sets the document title
        <Title text="Gedaut"/>

        // content for this welcome page
        <I18nContextProvider>
            <Router>
                <header>
                    <Navbar />
                </header>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage/>
                        <Route path=StaticSegment("rules") view=Rules/>

                        <Route path=StaticSegment("privacy-policy") view=Privacy/>
                        <Route path=StaticSegment("terms") view=Terms/>
                        <Route path=StaticSegment("cookies") view=Cookies/>
                    </Routes>
                </main>
                <footer>
                    <Footer />
                </footer>
            </Router>
        </I18nContextProvider>
    }
}
