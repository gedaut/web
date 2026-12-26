use leptos_i18n::Locale as LocaleTrait;

use crate::i18n::Locale;

pub const DOMAIN: &str = "https://gedaut.org";
pub const SITE_NAME: &str = "Gedaut";

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Menu,
    Footer,
}

pub struct TextPage {
    pub slug: &'static str,
    pub place: Place,
    source: fn(Locale) -> &'static str,
}

pub struct Doc {
    pub title: &'static str,
    pub description: &'static str,
    pub label: &'static str,
    pub body: &'static str,
}

macro_rules! text_page {
    ($slug:literal, $file:literal, $place:ident) => {
        TextPage {
            slug: $slug,
            place: Place::$place,
            // nový jazyk bez obsahu = chyba překladu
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

// NOVÁ STRÁNKA = jeden řádek zde + Markdown pro každý jazyk
pub static TEXT_PAGES: &[TextPage] = &[
    text_page!("rules", "rules", Menu),
    text_page!("privacy-policy", "legal/privacy", Footer),
    text_page!("terms", "legal/terms", Footer),
    text_page!("cookies", "legal/cookies", Footer),
];

impl TextPage {
    pub fn doc(&self, locale: Locale) -> Doc {
        let (head, body) = (self.source)(locale)
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .unwrap_or_else(|| panic!("{}: chybí hlavička", self.slug));
        let field = |key: &str| {
            head.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
                .map(str::trim)
                .unwrap_or_else(|| panic!("{}: chybí pole {key}", self.slug))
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
    let slugs = std::iter::once("").chain(TEXT_PAGES.iter().map(|page| page.slug));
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
