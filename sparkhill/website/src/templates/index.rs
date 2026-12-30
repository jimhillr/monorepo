use perseus::prelude::*;
use sycamore::prelude::*;

/// Where people reach Spark Hill. The site has no contact page or form (it
/// is static files with no server), so "Contact Us" goes to the Nextdoor
/// page, which takes messages.
pub(crate) const CONTACT_URL: &str =
    "https://nextdoor.com/pages/private-reading-tutor-oceanside-ca/";

fn index_page<G: Html>(cx: Scope) -> View<G> {
    #[cfg(client)]
    on_mount(cx, scroll_to_url_section);
    page(cx, t!(cx, "tagline"), link!(cx, ""))
}

/// Scrolls to the section the URL's `#id` names, if the browser hasn't.
///
/// Perseus 0.4.2 doesn't hydrate the exported page: it builds the page's
/// view before it enters its hydration context, so the client renders new
/// nodes and replaces every exported one. The browser scrolls to a `#id` on
/// the exported node, and when the Wasm replaced the page before that
/// scroll began (a fast load, or a section link clicked just then) the
/// node was gone and the browser never scrolled. This runs once the new
/// page is in, and leaves alone a page that is already scrolled, so it
/// never moves a visitor who has scrolled since.
#[cfg(client)]
fn scroll_to_url_section() {
    let Some(window) = web_sys::window() else {
        return;
    };
    if window.scroll_y().unwrap_or(0.0) > 0.0 {
        return;
    }
    let Ok(hash) = window.location().hash() else {
        return;
    };
    let Some(id) = hash.strip_prefix('#').filter(|id| !id.is_empty()) else {
        return;
    };
    if let Some(section) = window.document().and_then(|doc| doc.get_element_by_id(id)) {
        section.scroll_into_view();
    }
}

/// A link to one of the page's sections, from `home`, the page's own URL
/// with its locale (`en-US/`). A bare `/#id` would send the Perseus router
/// to `/`, which redirects to the locale page at the top and loses the
/// section. `rel="external"` makes the router leave the click to the
/// browser, so it scrolls in place on `/en-US/`, or loads it from `/en-US`
/// (where Perseus's own redirect leaves the address).
fn section_link<G: Html>(cx: Scope, home: &str, id: &str, label: &'static str) -> View<G> {
    let href = format!("{home}#{id}");
    view! { cx,
        a(href=href, rel="external", class="text-sky-50 hover:text-teal-500 pr-4 pl-4 hidden md:flex") { (label) }
    }
}

/// The footer's copyright line, the same as every site's
/// (`standards/docs/copyright.md`).
fn copyright() -> String {
    design_system_copyright::notice(this_year())
}

/// The year on the visitor's device: the Wasm draws the page again as it
/// loads, so the line is right in the new year without a deploy.
#[cfg(target_arch = "wasm32")]
fn this_year() -> i64 {
    i64::from(js_sys::Date::new_0().get_full_year())
}

/// The year the site is built, for the exported page.
#[cfg(not(target_arch = "wasm32"))]
fn this_year() -> i64 {
    design_system_copyright::this_year()
}

/// The whole home page: nav, the four sections and the footer. It takes the
/// translated tagline and the locale's home URL so tests can render it
/// without a translator.
fn page<G: Html>(cx: Scope, tagline: String, home: String) -> View<G> {
    let what_we_do = section_link(cx, &home, "what-we-do", "What we do");
    let who_we_are = section_link(cx, &home, "who-we-are", "Who we are");
    let how_we_do_it = section_link(cx, &home, "how-we-do-it", "How we do it");
    view! { cx,
        header {
            nav(class="bg-sky-900") {
                div(class="mx-auto pr-4 pl-4 2xl:p-0 2xl:max-w-screen-2xl") {
                    div(class="flex items-center justify-start flex-wrap pt-3 pb-3 md:pt-4 md:pb-4 md:justify-end") {
                        a(href="/", class="text-sky-50 text-2xl font-semibold pb-2") { "Spark Hill" }
                        div(class="flex-grow")
                        (what_we_do)
                        (who_we_are)
                        (how_we_do_it)
                        a(href=CONTACT_URL, target="_blank", rel="noopener noreferrer", class="p-2 pt-1 border-2 rounded-full text-sky-50 border-sky-50 hover:border-transparent hover:bg-teal-500") { "Contact Us" }
                    }
                }
            }
        }
        main(class="mr-4 ml-4 text-center md:text-left") {
            div(class="w-full bg-white pt-10") {
                div(class="container max-w-screen-2xl flex flex-wrap justify-around items-center") {
                    h1(class="text-7xl text-sky-700 text-center font-medium lg:w-1/2") { (tagline) }
                    img(src=".perseus/static/images/reading.382e285b.svg", alt="Person reading", width="649", height="600", class="lg:w-1/2")
                }
            }
            div(class="w-full bg-white pt-10") {
                div(class="container max-w-screen-2xl prose prose-stone") {
                    h2(id="what-we-do", class="section-heading text-sky-700") { "What we do" }
                    p {
                        "We provide a range of services to help individuals improve their reading skills. \
                        These services may include one-on-one tutoring or small group instruction, using \
                        specialized teaching methods and techniques to help individuals with dyslexia or \
                        other reading difficulties. We also offer assessments and evaluations to identify \
                        an individual’s specific needs and challenges, and then develop a personalized plan \
                        to address those needs. Additionally, we provide training and support for parents, \
                        teachers, and other professionals who work with individuals with reading \
                        difficulties, to help them understand how to effectively support and assist these \
                        individuals."
                    }
                }
            }
            div(class="w-full bg-white pt-10") {
                div(class="container max-w-screen-2xl flex flex-wrap justify-around items-center prose prose-stone") {
                    div(class="p-4 xl:w-1/4") {
                        img(src=".perseus/static/images/Classroom.e9004107.jpg", alt="Classroom", width="300", height="300")
                    }
                    div(class="xl:w-3/4") {
                        h2(id="who-we-are", class="section-heading text-sky-700") { "Who we are" }
                        p {
                            "Meagan has extensive experience working with struggling readers and readers \
                            who just need a little boost."
                        }
                        p {
                            "Her specialty is in reading remediation programs, meaning there is a strong \
                            focus on re-training the brain. This is done by filling in the gaps a reader \
                            has and bringing them up to their appropriate level at the pace they need."
                        }
                        p {
                            "Meagan worked as a Center Director at Lindamood-Bell Learning Processes in \
                            Chicago and worked at The Windward School for children with Dyslexia in New \
                            York. She developed a reading remediation program for struggling readers at \
                            the Rosalyn Yalow Charter School in the Bronx, New York and trained teachers to \
                            implement the programs."
                        }
                        p {
                            "Meagan has conducted online and in-person tutoring since 2010 and has \
                            initiated the development of a supplementary reading app."
                        }
                        p {
                            "She is a triathlete who just completed her first Ironman triathlon and \
                            recently relocated to Oceanside, CA with her husband."
                        }
                    }
                }
            }
            div(class="w-full bg-white pt-10") {
                div(class="container max-w-screen-2xl prose prose-stone") {
                    h2(id="how-we-do-it", class="section-heading text-sky-700") { "How we do it" }
                    p {
                        "There are several tests that are commonly used to diagnose dyslexia, including \
                        the Dyslexia Early Screening Test (DEST), the Phonological Awareness Test (PAT), \
                        and the Comprehensive Test of Phonological Processing (CTOPP). These tests are \
                        typically administered by a trained professional, such as a psychologist or \
                        speech-language pathologist. In addition to these standardized tests, the \
                        evaluation process may also include a review of the individual’s medical and \
                        educational history, as well as an assessment of their cognitive abilities and \
                        academic achievement. The evaluation process is typically tailored to the \
                        individual’s specific needs and may involve a combination of testing and other \
                        assessment methods."
                    }
                }
            }
            div(class="w-full bg-white pt-10") {
                div(class="container max-w-screen-2xl prose prose-stone text-center pb-10") {
                    h2(id="testimonials", class="section-heading text-sky-700") { "Testimonials" }
                    p { "Read what families say about us on Nextdoor." }
                    a(href=CONTACT_URL, target="_blank", rel="noopener noreferrer", class="not-prose no-underline text-2xl p-2 pt-1 rounded-full text-sky-700 border-2 border-sky-700 hover:border-transparent hover:bg-teal-500") { "Nextdoor" }
                }
            }
            div(class="w-full bg-white pt-10 pb-14") {
                div(class="container max-w-screen-2xl text-center") {
                    a(href=CONTACT_URL, target="_blank", rel="noopener noreferrer", class="not-prose no-underline text-5xl p-4 pt-2 rounded-full text-sky-700 border-8 border-sky-700 hover:border-transparent hover:bg-teal-500") { "Contact Us" }
                }
            }
        }
        footer(class="bg-sky-900") {
            div(class="mx-auto pr-4 pl-4 2xl:p-0 2xl:max-w-screen-2xl") {
                div(class="flex items-center justify-end flex-wrap pt-6 pb-6") {
                    a(href="https://dyslexiaida.org", target="_blank", rel="noopener noreferrer", class="text-sky-50 hover:text-teal-500 pr-4 pl-4") { "dyslexiaida.org" }
                    a(href="https://CHADD.org", target="_blank", rel="noopener noreferrer", class="text-sky-50 hover:text-teal-500 pr-4 pl-4") { "CHADD.org" }
                    a(href="https://ASHA.org", target="_blank", rel="noopener noreferrer", class="text-sky-50 hover:text-teal-500 pr-4 pl-4") { "ASHA.org" }
                    a(href="https://blue.eel.education", target="_blank", rel="noopener noreferrer", class="text-sky-50 hover:text-teal-500 pr-4 pl-4") { "Blue Eel" }
                }
                div(class="text-sky-100 text-right pb-2 mr-2") {
                    (copyright())
                }
            }
        }
    }
}

#[engine_only_fn]
fn head(cx: Scope) -> View<SsrNode> {
    use crate::site::{json_ld, DESCRIPTION, HOME_URL, SITE_URL};
    let image = format!("{SITE_URL}/.perseus/static/images/Classroom.e9004107.jpg");
    view! { cx,
        title { "Spark Hill - Reading Instruction" }
        meta(name="description", content=DESCRIPTION)
        // One canonical URL (WEB-103): the locale page `/` redirects to.
        link(rel="canonical", href=HOME_URL)
        meta(property="og:type", content="website")
        meta(property="og:title", content="Spark Hill - Reading Instruction")
        meta(property="og:description", content=DESCRIPTION)
        meta(property="og:url", content=HOME_URL)
        meta(property="og:image", content=image)
        // The site and who runs it, for search engines and agents (WEB-205).
        script(type="application/ld+json", dangerously_set_inner_html=&json_ld())
    }
}

/// The HTML shell every page is exported into, with the icon and the
/// stylesheets in its `<head>`.
///
/// They live here, not in `head` above, because Perseus swaps a page's own
/// head for a fresh copy whenever it draws the page again (on load, and
/// when a section link changes the address). Stylesheets in that head were
/// removed and loaded again each time, so the page went unstyled for a
/// moment, came out shorter, and a section link scrolled short of its
/// section. The shell's head is never swapped.
pub fn shell(cx: Scope) -> View<SsrNode> {
    view! { cx,
        html {
            head {
                meta(charset = "UTF-8")
                meta(name = "viewport", content = "width=device-width, initial-scale=1.0")
                link(rel = "icon", type = "image/svg+xml", href = ".perseus/static/favicon.svg")
                link(rel = "icon", type = "image/x-icon", href = ".perseus/static/favicon.ico")
                // The page's font, fetched at once rather than once theme.css
                // asks for it, so the text rarely reflows after the page has
                // scrolled to a section.
                link(rel = "preload", href = ".perseus/static/fonts/Niramit-Regular.ttf", as = "font", type = "font/ttf", crossorigin = "")
                link(rel = "stylesheet", href = ".perseus/static/css/reset.css")
                link(rel = "stylesheet", href = ".perseus/static/css/theme.css")
                link(rel = "stylesheet", href = ".perseus/static/css/index.css")
            }
            body {
                div(id = "root")
            }
        }
    }
}

pub fn get_template<G: Html>() -> Template<G> {
    Template::build("index").view(index_page).head(head).build()
}

#[cfg(test)]
mod tests {
    use super::{head, page, shell, CONTACT_URL};
    use crate::site::{HOME_URL, SECTIONS, SITE_URL};
    use std::collections::HashSet;
    use std::path::Path;

    const HOME: &str = "en-US/";

    fn render() -> String {
        sycamore::render_to_string(|cx| page(cx, "Everyone deserves to read".into(), HOME.into()))
    }

    /// Every value of `attr="..."` in the HTML, in order.
    fn attr_values(html: &str, attr: &str) -> Vec<String> {
        let needle = format!(" {attr}=\"");
        html.split(&needle)
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .map(str::to_string)
            .collect()
    }

    /// Each opening tag in the HTML, as the text between `<` and `>`.
    fn tags(html: &str) -> Vec<&str> {
        html.split('<')
            .skip(1)
            .filter_map(|rest| rest.split('>').next())
            .filter(|tag| !tag.starts_with('/') && !tag.starts_with('!'))
            .collect()
    }

    #[test]
    fn shows_the_tagline_and_every_section() {
        let html = render();
        assert!(html.contains("Everyone deserves to read"));
        for heading in [
            "What we do",
            "Who we are",
            "How we do it",
            "Testimonials",
            "Contact Us",
        ] {
            assert!(html.contains(heading), "missing {heading}");
        }
        assert!(html.contains("<header"));
        assert!(html.contains("<footer"));
    }

    #[test]
    fn has_one_h1_and_a_h2_per_section() {
        let html = render();
        assert_eq!(html.matches("<h1").count(), 1);
        assert_eq!(html.matches("<h2").count(), 4);
    }

    #[test]
    fn every_image_in_static_is_used() {
        // Unused images would still be exported and deployed.
        let sources = attr_values(&render(), "src");
        let dir = Path::new("static/images");
        let files = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir:?}: {e}"));
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            let src = format!(".perseus/static/images/{name}");
            assert!(sources.contains(&src), "{name} isn't used by the page");
        }
    }

    #[test]
    fn head_has_a_description_and_link_preview() {
        let html = sycamore::render_to_string(head);
        for tag in [
            "name=\"description\"",
            "property=\"og:title\"",
            "property=\"og:description\"",
            "property=\"og:url\"",
            "property=\"og:image\"",
        ] {
            assert!(html.contains(tag), "no {tag} in {html}");
        }
        // Link previews need absolute URLs, and the image must exist.
        let image = attr_values(&html, "content")
            .into_iter()
            .find(|c| c.ends_with(".jpg"))
            .unwrap_or_else(|| panic!("no og:image in {html}"));
        let file = image
            .strip_prefix(&format!("{SITE_URL}/.perseus/static/"))
            .unwrap_or_else(|| panic!("{image} isn't an absolute static URL"));
        assert!(Path::new("static").join(file).exists(), "{image} missing");
    }

    #[test]
    fn the_shell_loads_the_icon_and_stylesheets() {
        let html = sycamore::render_to_string(shell);
        for href in [
            "favicon.svg",
            "favicon.ico",
            "css/reset.css",
            "css/theme.css",
            "css/index.css",
        ] {
            let href = format!("href=\".perseus/static/{href}\"");
            assert!(html.contains(&href), "no {href} in {html}");
        }
        assert!(html.contains("id=\"root\""), "{html}");
    }

    #[test]
    fn the_page_head_loads_no_stylesheets() {
        // Perseus swaps the page's head on every redraw; see `shell`. Its
        // only link is the canonical one.
        let html = sycamore::render_to_string(head);
        let links: Vec<_> = tags(&html)
            .into_iter()
            .filter(|t| t.starts_with("link"))
            .collect();
        assert_eq!(links.len(), 1, "{html}");
        assert!(
            links[0].contains(&format!("rel=\"canonical\" href=\"{HOME_URL}\"")),
            "{html}"
        );
    }

    #[test]
    fn head_names_one_canonical_url_that_og_url_matches() {
        let html = sycamore::render_to_string(head);
        assert_eq!(html.matches("rel=\"canonical\"").count(), 1, "{html}");
        assert!(
            html.contains(&format!("property=\"og:url\" content=\"{HOME_URL}\"")),
            "{html}"
        );
    }

    #[test]
    fn head_has_the_json_ld_unescaped() {
        let html = sycamore::render_to_string(head);
        let json = html
            .split("type=\"application/ld+json\">")
            .nth(1)
            .and_then(|rest| rest.split("</script>").next())
            .unwrap_or_else(|| panic!("no JSON-LD in {html}"));
        let value: serde_json::Value =
            serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}: {json}"));
        assert_eq!(value["@graph"][0]["@type"], "WebSite");
    }

    #[test]
    fn llms_txt_sections_are_the_page_sections() {
        let ids: HashSet<_> = attr_values(&render(), "id").into_iter().collect();
        for (id, heading, _) in SECTIONS {
            assert!(
                ids.contains(id),
                "llms.txt links #{id}, which the page lacks"
            );
            assert!(render().contains(heading), "no {heading} on the page");
        }
    }

    #[test]
    fn the_footer_has_this_years_copyright_line() {
        let line = design_system_copyright::notice(design_system_copyright::this_year());
        let html = render();
        assert!(html.contains(&line), "{html}");
        assert_eq!(html.matches('©').count(), 1);
    }

    #[test]
    fn has_one_main_landmark() {
        assert_eq!(render().matches("<main").count(), 1);
    }

    #[test]
    fn section_ids_are_unique() {
        let ids = attr_values(&render(), "id");
        let unique: HashSet<_> = ids.iter().collect();
        assert_eq!(ids.len(), unique.len(), "duplicate ids in {ids:?}");
    }

    #[test]
    fn every_page_anchor_has_a_section() {
        let html = render();
        let ids: HashSet<_> = attr_values(&html, "id").into_iter().collect();
        for href in attr_values(&html, "href") {
            if let Some(anchor) = href.strip_prefix(&format!("{HOME}#")) {
                assert!(ids.contains(anchor), "no section for {href}");
            }
        }
    }

    #[test]
    fn links_only_to_pages_that_exist() {
        // The site has one page, so internal links are "/" or its anchors.
        for href in attr_values(&render(), "href") {
            assert!(
                href == "/"
                    || href.starts_with(&format!("{HOME}#"))
                    || href.starts_with("https://"),
                "{href} goes to a page the site doesn't have"
            );
        }
    }

    #[test]
    fn contact_us_goes_somewhere_that_takes_messages() {
        let html = render();
        let contact = format!("href=\"{CONTACT_URL}\"");
        assert!(html.matches(&contact).count() >= 2);
    }

    #[test]
    fn has_no_placeholder_testimonials() {
        let html = render();
        assert!(!html.contains("Ms. Smith"));
        assert!(!html.contains("Ms. Jones"));
    }

    #[test]
    fn section_links_are_left_to_the_browser() {
        let html = render();
        let section_links: Vec<_> = tags(&html)
            .into_iter()
            .filter(|t| t.contains(&format!("href=\"{HOME}#")))
            .collect();
        assert_eq!(section_links.len(), 3);
        for tag in section_links {
            assert!(tag.contains("rel=\"external\""), "{tag}");
        }
    }

    #[test]
    fn new_tab_links_dont_expose_the_opener() {
        for tag in tags(&render()) {
            if tag.contains("target=\"_blank\"") {
                assert!(tag.contains("rel=\"noopener noreferrer\""), "{tag}");
            }
        }
    }

    #[test]
    fn images_have_alt_text_and_exist() {
        let html = render();
        let images: Vec<_> = tags(&html)
            .into_iter()
            .filter(|t| t.starts_with("img"))
            .collect();
        assert_eq!(images.len(), 2);
        for img in images {
            assert!(img.contains(" alt=\""), "{img} has no alt text");
            // Its size, so the page keeps its layout while the image loads
            // and a section link doesn't land short of its section.
            assert!(
                img.contains(" width=\"") && img.contains(" height=\""),
                "{img} has no size"
            );
        }
        for src in attr_values(&html, "src") {
            let file = src
                .strip_prefix(".perseus/static/")
                .unwrap_or_else(|| panic!("{src} isn't a static file"));
            assert!(Path::new("static").join(file).exists(), "{src} missing");
        }
    }
}
