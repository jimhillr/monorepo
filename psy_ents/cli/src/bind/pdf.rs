//! Write sheets as a PDF: words stay text, drawings stay vector, and a
//! picture used on several pages is stored once. The same book gives the
//! same bytes.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use krilla::Document;
use krilla::geom::{Rect, Size, Transform};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla_svg::{SurfaceExt, SvgSettings};
use usvg::{ImageHrefResolver, ImageKind, Options, Tree};

use super::covers::AUTHOR;
use super::lettering::Lettering;
use super::sheets::{Part, Sheet};

/// Points in a hundredth of an inch.
const POINT: f64 = 0.72;
/// A filter can't be vector in a PDF. What uses one is drawn at this many
/// pixels a hundredth of an inch: 300 dpi.
const FILTER_SCALE: f32 = 3.0;

/// The book's pictures as JPEG or PNG, by the name the pages use for them.
pub type Pictures = BTreeMap<String, Arc<Vec<u8>>>;

#[expect(clippy::cast_possible_truncation, reason = "a length on a page")]
const fn pt(units: f64) -> f32 {
    (units * POINT) as f32
}

fn read(part: &Part, pictures: &Pictures, letters: &Lettering) -> Result<Tree> {
    let lost = Mutex::new(None);
    let options = Options {
        font_family: "Fredoka".into(),
        fontdb: letters.fonts(),
        image_href_resolver: ImageHrefResolver {
            resolve_string: Box::new(|name, _| {
                let found = pictures.get(name).map(|p| {
                    let bytes = Arc::clone(p);
                    if bytes.starts_with(b"\x89PNG") {
                        ImageKind::PNG(bytes)
                    } else {
                        ImageKind::JPEG(bytes)
                    }
                });
                if found.is_none()
                    && let Ok(mut lost) = lost.lock()
                {
                    *lost = Some(name.to_owned());
                }
                found
            }),
            ..ImageHrefResolver::default()
        },
        ..Options::default()
    };
    let tree = Tree::from_str(&part.svg, &options).context("reading a page's drawing")?;
    drop(options);
    if let Some(name) = lost.into_inner().ok().flatten() {
        bail!("a page uses the picture {name:?}, which the book doesn't have");
    }
    Ok(tree)
}

/// Set the sheets as a PDF.
///
/// # Errors
///
/// When a drawing can't be read, a picture is missing, or the PDF can't be
/// made.
pub fn write(
    title: &str,
    sheets: &[Sheet],
    pictures: &Pictures,
    letters: &Lettering,
) -> Result<Vec<u8>> {
    let mut pdf = Document::new();
    pdf.set_metadata(
        Metadata::new()
            .title(title.to_owned())
            .authors(vec![AUTHOR.to_owned()])
            .language("en-US".to_owned()),
    );
    for sheet in sheets {
        let (w, h) = (pt(sheet.width), pt(sheet.height));
        let mut settings = PageSettings::from_wh(w, h).context("an empty page")?;
        if sheet.trim > 0.0 {
            let t = pt(sheet.trim);
            settings = settings
                .with_bleed_box(Rect::from_xywh(0.0, 0.0, w, h))
                .with_trim_box(Rect::from_xywh(
                    t,
                    t,
                    2.0f32.mul_add(-t, w),
                    2.0f32.mul_add(-t, h),
                ));
        }
        let mut page = pdf.start_page_with(settings);
        let mut surface = page.surface();
        for part in &sheet.parts {
            let tree = read(part, pictures, letters)?;
            let [x, y, w, h] = part.at.map(pt);
            surface.push_transform(&Transform::from_translate(x, y));
            surface
                .draw_svg(
                    &tree,
                    Size::from_wh(w, h).context("an empty part of a page")?,
                    SvgSettings {
                        embed_text: true,
                        filter_scale: FILTER_SCALE,
                    },
                )
                .context("drawing a page")?;
            surface.pop();
        }
        surface.finish();
        page.finish();
    }
    pdf.finish().map_err(|e| anyhow!("making the PDF: {e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(svg: &str) -> Sheet {
        Sheet {
            width: 675.0,
            height: 675.0,
            trim: 12.5,
            parts: vec![Part {
                svg: svg.into(),
                at: [0.0, 0.0, 675.0, 675.0],
            }],
        }
    }

    #[test]
    fn stores_a_picture_once_and_is_repeatable() -> Result<()> {
        let picture = image::RgbImage::from_fn(64, 64, |x, y| {
            image::Rgb([
                u8::try_from(x * 4).unwrap_or(0),
                u8::try_from(y * 4).unwrap_or(0),
                9,
            ])
        });
        let jpeg = super::super::pictures::jpeg(&picture)?;
        let pictures = Pictures::from([("front".to_owned(), Arc::new(jpeg))]);
        let letters = Lettering::new()?;
        let page = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 675 675" width="675" height="675"><image href="front" width="675" height="675"/><text x="9" y="99" font-family="Fredoka" font-size="20">Pip</text></svg>"#;
        let two = [sheet(page), sheet(page)];
        let pdf = write("Go", &two, &pictures, &letters)?;
        assert_eq!(pdf, write("Go", &two, &pictures, &letters)?);
        let count = |what: &[u8]| pdf.windows(what.len()).filter(|w| *w == what).count();
        assert_eq!(count(b"/DCTDecode"), 1, "one picture");
        assert_eq!(count(b"/TrimBox"), 2);
        assert!(count(b"Fredoka") > 0, "the words are text in the font");

        let err = write("Go", &two, &Pictures::new(), &letters)
            .err()
            .map_or_default(|e| e.to_string());
        assert!(err.contains("front"), "{err}");
        Ok(())
    }
}
