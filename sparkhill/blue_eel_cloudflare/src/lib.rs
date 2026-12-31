//! Builds the files around Blue Eel's release bundle, and checks that bundle.
//!
//! It holds no application code, only the wrangler and mise config that
//! publish the Blue Eel web app (`../blue_eel`) as static files, and
//! [`site`], which writes the files search engines and agents read
//! (`robots.txt`, `sitemap.xml`, `llms.txt`) and each route's copy of the
//! page with its own canonical address. [`split`] and [`pulled_in`] check a
//! build before the site gets it.

pub mod pulled_in;
pub mod site;
pub mod split;
