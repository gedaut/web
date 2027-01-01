use leptos::prelude::AnyView;
use leptos_i18n::Locale as LocaleTrait;

use crate::i18n::Locale;
use crate::pages::{article::article, home::home};

pub const DOMAIN: &str = "https://gedaut.org";
pub const SITE_NAME: &str = "Gedaut";

pub const SOCIALS: &[(&str, &str)] = &[
    ("YouTube", "https://www.youtube.com/@gedaut"),
    ("Discord", "https://discord.gedaut.org"),
    ("Instagram", "https://www.instagram.com/gedaut.sport"),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Menu,
    Footer,
}

pub struct Page {
    pub slug: &'static str,
    pub place: Place,
    source: fn(Locale) -> &'static str,
    pub view: fn(&'static str) -> AnyView,
}

pub struct Doc {
    pub title: &'static str,
    pub description: &'static str,
    pub label: &'static str,
    pub body: &'static str,
}

macro_rules! page {
    ($slug:literal, $file:literal, $place:ident, $view:expr) => {
        Page {
            slug: $slug,
            place: Place::$place,
            view: $view,

            source: |locale| match locale {
                Locale::cs => include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/locales/cs/",
                    $file,
                    ".md"
                )),
                Locale::en => include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/locales/en/",
                    $file,
                    ".md"
                )),
            },
        }
    };
}

pub static HOME: Page = page!("", "home", Menu, home);
pub static TUTORIAL: Page = page!("tutorial", "tutorial", Menu, article);
pub static RULES: Page = page!("rules", "rules", Menu, article);
pub static PRIVACY: Page = page!("privacy-policy", "legal/privacy", Footer, article);
pub static TERMS: Page = page!("terms", "legal/terms", Footer, article);
pub static COOKIES: Page = page!("cookies", "legal/cookies", Footer, article);

pub static PAGES: &[&Page] = &[&HOME, &TUTORIAL, &RULES, &PRIVACY, &TERMS, &COOKIES];

impl Page {
    pub fn doc(&self, locale: Locale) -> Doc {
        let (head, body) = (self.source)(locale)
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .unwrap_or_else(|| panic!("{}: missing header", self.slug));
        let field = |key: &str| {
            head.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
                .map(str::trim)
                .unwrap_or_else(|| panic!("{}: missing field {key}", self.slug))
        };
        Doc {
            title: field("title"),
            description: field("description"),
            label: field("label"),
            body,
        }
    }
}

pub fn url(locale: Locale, slug: &str) -> String {
    let lang = locale.as_str();
    if slug.is_empty() {
        format!("{DOMAIN}/{lang}")
    } else {
        format!("{DOMAIN}/{lang}/{slug}")
    }
}

pub fn sitemap() -> String {
    let slugs = PAGES.iter().map(|page| page.slug);
    let urls: String = slugs
        .flat_map(|slug| {
            <Locale as LocaleTrait>::get_all()
                .iter()
                .map(move |locale| format!("  <url><loc>{}</loc></url>\n", url(*locale, slug)))
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}

pub fn robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {DOMAIN}/sitemap.xml\n")
}
