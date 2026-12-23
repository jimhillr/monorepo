//! Batch, then answer as the app would, then ingest: the whole hand-off
//! with the fake seat's tint standing in for Flow.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::Parser;
use image::imageops::{self, FilterType};
use image::{GrayImage, Luma, Rgba, RgbaImage};

use crate::commands::Cli;
use crate::fake_seat::{apply_tint, tint};
use crate::record::{RunRecord, Verdict};
use crate::scaffold::{LayerEntry, Manifest, SpreadEntry};
use crate::seat::{Flow, Shape};

const W: u32 = 420;
const H: u32 = 180;
const DATE: &str = "2026-12-23";
const BOOK: &str = "01-go-climbing";

/// Where the dark block sits on each of the three spreads; Pip is drawn
/// on spreads 1 and 3 only.
const BLOCKS: [(u32, u32, u32, u32, bool); 3] = [
    (30, 20, 80, 120, true),
    (300, 100, 100, 60, false),
    (150, 10, 140, 40, true),
];

fn run<S: AsRef<str>>(args: &[S]) -> Result<()> {
    Cli::try_parse_from(std::iter::once("psy-ents").chain(args.iter().map(AsRef::as_ref)))?.run()
}

fn inside(x: u32, y: u32, (x0, y0, w, h, _): (u32, u32, u32, u32, bool)) -> bool {
    (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y)
}

/// A scaffold folder as `psy-ents art scaffold` writes it, drawn by hand.
#[expect(clippy::disallowed_methods, reason = "writes a test scaffold folder")]
fn scaffolds(dir: &Path) -> Result<PathBuf> {
    let book = dir.join("scaffolds").join(BOOK);
    fs::create_dir_all(book.join("masks"))?;
    let mut manifest = Manifest {
        book: BOOK.into(),
        shape: Shape {
            width: W,
            height: H,
        },
        spreads: Vec::new(),
    };
    for (i, block) in BLOCKS.iter().enumerate() {
        let number = i + 1;
        let stem = format!("spread-{number:02}");
        RgbaImage::from_fn(W, H, |x, y| {
            if inside(x, y, *block) {
                Rgba([40, 60, 30, 255])
            } else {
                Rgba([250, 250, 250, 255])
            }
        })
        .save(book.join(format!("{stem}.png")))?;
        GrayImage::from_pixel(W, H, Luma([255]))
            .save(book.join(format!("masks/{stem}-scene.png")))?;
        let mut layers = vec![LayerEntry {
            name: "scene".into(),
            painted: true,
            mask: format!("masks/{stem}-scene.png"),
            mask_sha256: String::new(),
            coverage: 1.0,
        }];
        if block.4 {
            GrayImage::from_fn(W, H, |x, y| {
                Luma([if inside(x, y, *block) { 255 } else { 0 }])
            })
            .save(book.join(format!("masks/{stem}-figure-pip.png")))?;
            layers.push(LayerEntry {
                name: "figure:pip".into(),
                painted: true,
                mask: format!("masks/{stem}-figure-pip.png"),
                mask_sha256: String::new(),
                coverage: 0.1 * f64::from(u32::try_from(number).unwrap_or(1)),
            });
        }
        manifest.spreads.push(SpreadEntry {
            number,
            svg: format!("{stem}.svg"),
            paint: format!("{stem}.png"),
            paint_sha256: String::new(),
            drift: 0.0,
            missing_figures: Vec::new(),
            unknown_figures: Vec::new(),
            layers,
        });
    }
    fs::write(book.join("scaffold.toml"), toml::to_string(&manifest)?)?;
    let books = dir.join("books.json");
    fs::write(
        &books,
        r#"[{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing",
            "humans": "Kate (a child who climbs)", "cast": "Pip (can shrink)",
            "spreads": [{"lines": ["a"]}, {"lines": ["b"]}, {"lines": ["c"]}]}]"#,
    )?;
    let cast = dir.join("cast");
    fs::create_dir_all(&cast)?;
    RgbaImage::from_pixel(8, 8, Rgba([1, 2, 3, 255])).save(cast.join("pip.png"))?;
    Ok(book)
}

/// What Flow sends back: the upload repainted (tinted) at 16:9.
fn answer(upload: &Path) -> Result<RgbaImage> {
    let mut back = imageops::resize(
        &image::open(upload)?.to_rgba8(),
        320,
        180,
        FilterType::Triangle,
    );
    apply_tint(&mut back, tint(Flow::Whole));
    Ok(back)
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "reads and writes the test's folders"
)]
fn batch_then_ingest_matches_pictures_by_layout() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let book = scaffolds(dir.path())?;
    let (out, runs) = (dir.path().join("batches"), dir.path().join("runs"));
    let s = |p: &Path| p.display().to_string();
    let batch_args = |flow: &'static str| {
        vec![
            "art".to_owned(),
            "batch".into(),
            "--flow".into(),
            flow.into(),
            "--scaffolds".into(),
            s(&book),
            "--date".into(),
            DATE.into(),
            "--books".into(),
            s(&dir.path().join("books.json")),
            "--cast".into(),
            s(&dir.path().join("cast")),
            "--out".into(),
            s(&out),
            "--runs".into(),
            s(&runs),
        ]
    };
    let whole = batch_args("whole");
    run(&whole)?;

    let batch = out.join(format!("{DATE}-{BOOK}-whole"));
    let page = fs::read_to_string(batch.join("batch.md"))?;
    assert!(page.starts_with("# Go Climbing: whole batch"), "{page}");
    assert!(batch.join("01-spread-01/upload.png").exists());
    assert!(batch.join("01-spread-01/ref-1-pip.png").exists());
    assert!(!batch.join("02-spread-02/ref-1-pip.png").exists());
    assert!(
        fs::read_to_string(batch.join("03-spread-03/prompt.txt"))?
            .contains("In this picture: Pip.")
    );
    // A second batch for the same day and flow would overwrite the first.
    assert!(run(&whole).is_err());

    // Jim downloads in another order, with the app's own names, two tries
    // of spread 2, and one picture from something else.
    let downloads = dir.path().join("downloads");
    fs::create_dir_all(&downloads)?;
    answer(&batch.join("03-spread-03/upload.png"))?.save(downloads.join("image (1).png"))?;
    image::DynamicImage::ImageRgba8(answer(&batch.join("01-spread-01/upload.png"))?)
        .to_rgb8()
        .save(downloads.join("Gemini_Generated_Image_a.jpg"))?;
    answer(&batch.join("02-spread-02/upload.png"))?.save(downloads.join("image.png"))?;
    let mut again = answer(&batch.join("02-spread-02/upload.png"))?;
    apply_tint(&mut again, tint(Flow::Scene));
    again.save(downloads.join("image (2).webp"))?;
    RgbaImage::from_fn(320, 180, |x, y| {
        if (x / 9 + y / 9) % 2 == 0 {
            Rgba([0, 0, 0, 255])
        } else {
            Rgba([255, 255, 255, 255])
        }
    })
    .save(downloads.join("other.png"))?;

    let ingest = [
        "art",
        "ingest",
        "--batch",
        &s(&batch),
        "--runs",
        &s(&runs),
        &s(&downloads),
    ];
    run(&ingest)?;
    let results = batch.join("results");
    assert!(results.join("spread-01/try-1.jpg").exists());
    assert!(results.join("spread-03/try-1.png").exists());
    assert!(results.join("spread-02/side-by-side.png").exists());
    assert!(results.join("unsure/other.png").exists());
    let record = RunRecord::open(&runs, BOOK, DATE)?;
    let two = record
        .item("spread-02")
        .ok_or_else(|| anyhow::anyhow!("no spread-02"))?;
    assert_eq!(two.tries.len(), 2);
    assert!(
        two.tries
            .iter()
            .all(|t| t.verdict == Verdict::Unchecked && t.seat == "person-flow")
    );

    // Ingesting the same folder again adds nothing.
    run(&ingest)?;
    let same = RunRecord::open(&runs, BOOK, DATE)?;
    assert_eq!(same, record);

    // Figures only goes where Pip is drawn; cast makes one sheet per character.
    run(&batch_args("figures"))?;
    let figures = out.join(format!("{DATE}-{BOOK}-figures"));
    assert!(figures.join("01-spread-01").exists() && figures.join("02-spread-03").exists());
    assert!(!figures.join("03-spread-02").exists());
    run(&batch_args("cast"))?;
    let cast = out.join(format!("{DATE}-{BOOK}-cast"));
    assert!(cast.join("01-cast-pip/upload.png").exists());
    assert!(!cast.join("02-cast-kate/upload.png").exists());
    assert!(
        fs::read_to_string(cast.join("02-cast-kate/prompt.txt"))?
            .contains("Kate (a child who climbs)")
    );
    Ok(())
}
