mod error_views;
mod site;
mod templates;

use perseus::prelude::*;

// Export only: the site is built into static files (`perseus export`) and
// served by Cloudflare Pages, so it needs no server at runtime.
#[perseus::main_export]
pub fn main<G: Html>() -> PerseusApp<G> {
    let app = PerseusApp::new()
        .index_view(crate::templates::index::shell)
        .template(crate::templates::index::get_template())
        .error_views(crate::error_views::get_error_views())
        // Browsers ask for /favicon.ico on pages with no icon link, such as
        // the 404 page, so the export puts a copy there too.
        .static_alias("/favicon.ico", "static/favicon.ico")
        .locales_and_translations_manager("en-US", &[])
        // The security headers Cloudflare Pages sends, at the export's root.
        .static_alias("/_headers", "_headers")
        // The 301 from / to the home page, which Pages reads there too.
        .static_alias("/_redirects", "_redirects");
    // robots.txt, sitemap.xml and llms.txt, written into the export once it
    // succeeds (src/site.rs). The browser never runs it.
    #[cfg(engine)]
    let app =
        app.plugins(perseus::plugins::Plugins::new().plugin(crate::site::agent_files_plugin, ()));
    app
}
