//! Builds the Blue Eel letters fonts from the letter files in
//! `sparkhill_tracing`, one per letter set: `public/assets/fonts/blue-eel-letters.ttf`
//! from the traced set (`../../tracing/letters/`) and
//! `public/assets/fonts/blue-eel-letters-rigid.ttf` from the rigid set
//! (`../../tracing/rigid-letters/`) and `public/assets/fonts/blue-eel-letters-ideal.ttf`
//! from the ideal set (`../../tracing/ideal-letters/`), so text in the app can use the very
//! shapes the demonstration draws. Each set also has a font of its letters
//! aligned to the guide lines (the `aligned` mode), named the same with
//! `-aligned` before `.ttf`, picked when a learner has both the `font` and
//! `aligned` modes on. Each font's version string names its lettering
//! version, such as `v1 (rigid) aligned`.
//!
//! Each stroke's centreline is widened into an outline with round ends
//! (kurbo's stroker), turned into quadratic curves, and written as a
//! TrueType glyph (write-fonts). Only `a` to `z`, `A` to `Z` and the space
//! are in it; the browser draws every other character in the next font of
//! the stack. A test fails when a committed font is out of date; rewrite
//! them with `UPDATE_LETTERS_FONT=1 cargo test letters_font` here.

use kurbo::{
    Affine, BezPath, Cap, CubicBez, Join, PathEl, Point as KPoint, Shape, Stroke, StrokeOpts,
    cubics_to_quadratic_splines,
};
use sparkhill_tracing::letters::{Letter, Letters, letter};
use write_fonts::{
    FontBuilder,
    tables::{
        cmap::Cmap,
        glyf::{GlyfLocaBuilder, Glyph, SimpleGlyph},
        head::Head,
        hhea::Hhea,
        hmtx::{Hmtx, LongMetric},
        maxp::Maxp,
        name::{Name, NameRecord},
        os2::Os2,
        post::Post,
    },
    types::{Fixed, GlyphId, LongDateTime, NameId, Tag},
};

use crate::modes::letters_font_family;
/// Font units a line unit is (the cap line to the base line is 100 line
/// units, so capitals are 700 units tall in a 1000-unit em).
const SCALE: f64 = 7.0;
/// The pen's width, in line units: about the learner's ink on the canvas.
const PEN: f64 = 12.0;
/// Space either side of a letter's ink, in line units (half the gap the
/// demonstration leaves between letters, `layout.rs`).
const SIDE: f64 = 7.5;
/// Where the beard line sits below the base line, in line units.
const BEARD: f64 = 50.0;
const UNITS_PER_EM: u16 = 1000;

/// A letter as one font outline in font units, y up, ink starting at
/// `SIDE`, and its advance width.
fn outline(shape: &Letter) -> (BezPath, f64) {
    let max_x = shape
        .strokes
        .iter()
        .flatten()
        .flat_map(|seg| seg.iter().map(|p| p.0))
        .fold(0.0_f64, f64::max);
    let place = Affine::new([
        SCALE,
        0.0,
        0.0,
        -SCALE,
        (SIDE + PEN / 2.0) * SCALE,
        100.0 * SCALE,
    ]);
    let pen = Stroke::new(PEN * SCALE)
        .with_caps(Cap::Round)
        .with_join(Join::Round);
    let mut glyph = BezPath::new();
    for stroke in &shape.strokes {
        let Some(first) = stroke.first() else {
            continue;
        };
        let mut centre = BezPath::new();
        centre.move_to(first[0]);
        for seg in stroke {
            centre.curve_to(seg[1], seg[2], seg[3]);
        }
        let outline = kurbo::stroke(place * centre, &pen, &StrokeOpts::default(), 0.25);
        for el in quadratic(&outline).elements() {
            glyph.push(*el);
        }
    }
    (glyph, (max_x + PEN + 2.0 * SIDE) * SCALE)
}

/// `path` with every cubic replaced by quadratics within a font unit, and
/// every contour turned clockwise, as TrueType expects.
fn quadratic(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    let mut contour = BezPath::new();
    let mut last = KPoint::ZERO;
    let flush = |contour: &mut BezPath, out: &mut BezPath| {
        if contour.elements().is_empty() {
            return;
        }
        if contour.area() > 0.0 {
            *contour = contour.reverse_subpaths();
        }
        out.extend(contour.elements().iter().copied());
        *contour = BezPath::new();
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                flush(&mut contour, &mut out);
                contour.move_to(p);
                last = p;
            }
            PathEl::LineTo(p) => {
                contour.line_to(p);
                last = p;
            }
            PathEl::QuadTo(a, p) => {
                contour.quad_to(a, p);
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                let cubic = CubicBez::new(last, a, b, p);
                match cubics_to_quadratic_splines(&[cubic], 1.0) {
                    Some(splines) => {
                        for spline in splines {
                            for quad in spline.to_quads() {
                                contour.quad_to(quad.p1, quad.p2);
                            }
                        }
                    }
                    None => contour.line_to(p),
                }
                last = p;
            }
            PathEl::ClosePath => contour.close_path(),
        }
    }
    flush(&mut contour, &mut out);
    out
}

/// The font's names; its version string ends with the lettering version,
/// such as `Version 1.000; lettering v1 (rigid) aligned`.
fn name_table(letters: Letters) -> Name {
    let family = letters_font_family(letters);
    let record = |id: NameId, text: &str| NameRecord::new(3, 1, 0x409, id, text.to_string().into());
    let postscript: String = family.chars().filter(|c| !c.is_whitespace()).collect();
    let mut records = vec![
        record(NameId::new(1), family),
        record(NameId::new(2), "Regular"),
        record(NameId::new(3), &format!("jimhillr: {family} Regular")),
        record(NameId::new(4), &format!("{family} Regular")),
        record(
            NameId::new(5),
            &format!("Version 1.000; lettering {}", letters.version()),
        ),
        record(NameId::new(6), &format!("{postscript}-Regular")),
    ];
    records.sort_by_key(|r| r.name_id);
    Name::new(records)
}

/// Why the font couldn't be built.
fn failed(what: &str) -> impl Fn(&dyn std::fmt::Debug) -> String + '_ {
    move |e| format!("{what}: {e:?}")
}

/// Every glyph with its metrics and the characters that map to it.
struct Glyphs {
    glyf: write_fonts::tables::glyf::Glyf,
    loca: write_fonts::tables::loca::Loca,
    loca_format: write_fonts::tables::loca::LocaFormat,
    metrics: Vec<LongMetric>,
    map: Vec<(char, GlyphId)>,
    /// x min, y min, x max, y max over every glyph.
    bounds: [i16; 4],
    /// The most points and contours in one glyph.
    most: (u16, u16),
}

fn glyphs(letters: Letters) -> Result<Glyphs, String> {
    let mut builder = GlyfLocaBuilder::new();
    let mut metrics = Vec::new();
    let mut map = Vec::new();
    let mut bounds = [0_i16; 4];
    let mut most = (0_u16, 0_u16);

    // Glyph 0, .notdef, and glyph 1, the space: empty.
    for _ in 0..2 {
        builder
            .add_glyph(&Glyph::Empty)
            .map_err(|e| failed("an empty glyph")(&e))?;
        metrics.push(LongMetric::new(round_u16(40.0 * SCALE), 0));
    }
    map.push((' ', GlyphId::new(1)));

    for (gid, c) in (2_u32..).zip(('a'..='z').chain('A'..='Z')) {
        let shape = letter(letters, c).ok_or(format!("no letter file for {c}"))?;
        let (path, advance) = outline(shape);
        let glyph = SimpleGlyph::from_bezpath(&path).map_err(|e| failed("an outline")(&e))?;
        let bbox = path.bounding_box();
        bounds[0] = bounds[0].min(round_i16(bbox.x0));
        bounds[1] = bounds[1].min(round_i16(bbox.y0));
        bounds[2] = bounds[2].max(round_i16(bbox.x1));
        bounds[3] = bounds[3].max(round_i16(bbox.y1));
        let on_curve: usize = glyph
            .contours
            .iter()
            .map(write_fonts::tables::glyf::Contour::len)
            .sum();
        most.0 = most.0.max(u16::try_from(on_curve).unwrap_or(u16::MAX));
        most.1 = most
            .1
            .max(u16::try_from(glyph.contours.len()).unwrap_or(u16::MAX));
        metrics.push(LongMetric::new(round_u16(advance), round_i16(bbox.x0)));
        builder
            .add_glyph(&glyph)
            .map_err(|e| failed("a glyph")(&e))?;
        map.push((c, GlyphId::new(gid)));
    }
    let (glyf, loca, loca_format) = builder.build();
    Ok(Glyphs {
        glyf,
        loca,
        loca_format,
        metrics,
        map,
        bounds,
        most,
    })
}

/// `maxp` for a TrueType font with no hinting.
fn maxp(count: u16, (points, contours): (u16, u16)) -> Maxp {
    let mut maxp = Maxp::new(count);
    maxp.max_points = Some(points);
    maxp.max_contours = Some(contours);
    maxp.max_composite_points = Some(0);
    maxp.max_composite_contours = Some(0);
    maxp.max_zones = Some(1);
    maxp.max_twilight_points = Some(0);
    maxp.max_storage = Some(0);
    maxp.max_function_defs = Some(0);
    maxp.max_instruction_defs = Some(0);
    maxp.max_stack_elements = Some(0);
    maxp.max_size_of_instructions = Some(0);
    maxp.max_component_elements = Some(0);
    maxp.max_component_depth = Some(0);
    maxp
}

fn os2(metrics: &[LongMetric], ascent: i16, descent: i16) -> Os2 {
    let widths: u32 = metrics.iter().map(|m| u32::from(m.advance)).sum();
    let count = u32::try_from(metrics.len()).unwrap_or(1).max(1);
    Os2 {
        x_avg_char_width: round_i16(f64::from(widths) / f64::from(count)),
        us_weight_class: 400,
        us_width_class: 5,
        ach_vend_id: Tag::new(b"NONE"),
        fs_selection: write_fonts::tables::os2::SelectionFlags::REGULAR
            | write_fonts::tables::os2::SelectionFlags::USE_TYPO_METRICS,
        us_first_char_index: 0x20,
        us_last_char_index: u16::from(b'z'),
        s_typo_ascender: ascent,
        s_typo_descender: descent,
        s_typo_line_gap: 0,
        us_win_ascent: ascent.unsigned_abs(),
        us_win_descent: descent.unsigned_abs(),
        ul_unicode_range_1: 1,
        ul_code_page_range_1: Some(1),
        ul_code_page_range_2: Some(0),
        sx_height: Some(round_i16(50.0 * SCALE)),
        s_cap_height: Some(round_i16(100.0 * SCALE)),
        us_default_char: Some(0),
        us_break_char: Some(0x20),
        us_max_context: Some(0),
        ..Default::default()
    }
}

/// The bytes of the font file for `letters`.
pub fn build(letters: Letters) -> Result<Vec<u8>, String> {
    use write_fonts::tables::head::{Flags, MacStyle};
    let g = glyphs(letters)?;
    let count = u16::try_from(g.metrics.len()).unwrap_or(u16::MAX);
    let [x_min, y_min, x_max, y_max] = g.bounds;
    let ascent = round_i16((100.0 + PEN) * SCALE);
    let descent = -round_i16((BEARD + PEN) * SCALE);
    let head = Head::new(
        Fixed::from_f64(1.0),
        0,
        Flags::BASELINE_AT_Y_0 | Flags::LSB_AT_X_0,
        UNITS_PER_EM,
        LongDateTime::new(0),
        LongDateTime::new(0),
        x_min,
        y_min,
        x_max,
        y_max,
        MacStyle::empty(),
        8,
        g.loca_format as i16,
    );
    let widest = g.metrics.iter().map(|m| m.advance).max().unwrap_or(0);
    let hhea = Hhea::new(
        ascent.into(),
        descent.into(),
        0.into(),
        widest.into(),
        0.into(),
        0.into(),
        x_max.into(),
        1,
        0,
        0,
        count,
    );
    let post = Post::new(Fixed::from_f64(0.0), (-75).into(), 50.into(), 0, 0, 0, 0, 0);
    let os2 = os2(&g.metrics, ascent, descent);
    let cmap = Cmap::from_mappings(g.map).map_err(|e| failed("cmap")(&e))?;
    let hmtx = Hmtx::new(g.metrics, Vec::new());

    let mut font = FontBuilder::new();
    let add = |e| failed("a table")(&e);
    font.add_table(&head).map_err(add)?;
    font.add_table(&hhea).map_err(add)?;
    font.add_table(&maxp(count, g.most)).map_err(add)?;
    font.add_table(&os2).map_err(add)?;
    font.add_table(&hmtx).map_err(add)?;
    font.add_table(&cmap).map_err(add)?;
    font.add_table(&g.loca).map_err(add)?;
    font.add_table(&g.glyf).map_err(add)?;
    font.add_table(&name_table(letters)).map_err(add)?;
    font.add_table(&post).map_err(add)?;
    Ok(font.build())
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "font units are well inside i16"
)]
fn round_i16(v: f64) -> i16 {
    v.round() as i16
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "advances are positive and well inside u16"
)]
fn round_u16(v: f64) -> u16 {
    v.round().max(0.0) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{LetterSet, every_letters};

    /// The committed font file for `letters`.
    fn file(letters: Letters) -> String {
        let stem = match letters.set {
            LetterSet::Traced => "blue-eel-letters",
            LetterSet::Rigid => "blue-eel-letters-rigid",
            LetterSet::Ideal => "blue-eel-letters-ideal",
        };
        let aligned = if letters.aligned { "-aligned" } else { "" };
        format!(
            "{}/public/assets/fonts/{stem}{aligned}.ttf",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    #[test]
    fn letters_fonts_are_current() -> Result<(), String> {
        for letters in every_letters() {
            let fresh = build(letters)?;
            if std::env::var_os("UPDATE_LETTERS_FONT").is_some() {
                std::fs::write(file(letters), &fresh).map_err(|e| e.to_string())?;
            }
            let committed = std::fs::read(file(letters)).unwrap_or_default();
            assert!(
                committed == fresh,
                "{} is out of date: run UPDATE_LETTERS_FONT=1 cargo test letters_font",
                file(letters)
            );
        }
        Ok(())
    }

    #[test]
    fn the_fonts_are_small() -> Result<(), String> {
        for letters in every_letters() {
            let size = build(letters)?.len();
            assert!(size < 60_000, "{letters:?}: {size} bytes");
        }
        Ok(())
    }

    #[test]
    fn each_font_names_its_lettering_version() -> Result<(), String> {
        for letters in every_letters() {
            let font = build(letters)?;
            let version = format!("lettering {}", letters.version());
            // Name records are UTF-16BE in the Windows platform.
            let wide: Vec<u8> = version.encode_utf16().flat_map(u16::to_be_bytes).collect();
            assert!(
                font.windows(wide.len()).any(|w| w == wide.as_slice()),
                "{letters:?}: no {version:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn an_aligned_font_differs_from_its_set_s() -> Result<(), String> {
        for set in LetterSet::ALL {
            assert_ne!(
                build(Letters::of(set))?,
                build(Letters::aligned(set))?,
                "{set:?}"
            );
        }
        Ok(())
    }
}
