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
use crate::scaffold::page::Page;
use crate::scaffold::{LayerEntry, Manifest, PageEntry};
use crate::seat::{Flow, Shape};

pub(super) const W: u32 = 420;
pub(super) const H: u32 = 180;
pub(super) const DATE: &str = "2026-12-23";
pub(super) const BOOK: &str = "01-go-climbing";

type Block = (u32, u32, u32, u32, bool);

/// Where the dark block sits on each of the three spreads and the covers;
/// Pip is drawn on spreads 1 and 3 and the front cover only.
const BLOCKS: [(Page, Block); 5] = [
    (Page::Spread(1), (30, 20, 80, 120, true)),
    (Page::Spread(2), (300, 100, 100, 60, false)),
    (Page::Spread(3), (150, 10, 140, 40, true)),
    (Page::Front, (180, 110, 40, 60, true)),
    (Page::Back, (240, 20, 40, 150, false)),
];

pub(super) fn run<S: AsRef<str>>(args: &[S]) -> Result<()> {
    Cli::try_parse_from(std::iter::once("psy-ents").chain(args.iter().map(AsRef::as_ref)))?.run()
}

fn inside(x: u32, y: u32, (x0, y0, w, h, _): Block) -> bool {
    (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y)
}

/// A scaffold folder as `psy-ents art scaffold` writes it, drawn by hand.
#[expect(clippy::disallowed_methods, reason = "writes a test scaffold folder")]
pub(super) fn scaffolds(dir: &Path) -> Result<PathBuf> {
    let book = dir.join("scaffolds").join(BOOK);
    fs::create_dir_all(book.join("masks"))?;
    let mut manifest = Manifest {
        book: BOOK.into(),
        shape: Shape {
            width: W,
            height: H,
        },
        pages: Vec::new(),
    };
    for (page, block) in &BLOCKS {
        let stem = page.to_string();
        RgbaImage::from_fn(W, H, |x, y| {
            if inside(x, y, *block) {
                Rgba([40, 60, 30, 255])
            } else {
                Rgba([250, 250, 250, 255])
            }
        })
        .save(book.join(format!("{stem}.png")))?;
        // The layered file, 1575 x 675 units, with one egg.
        let [x, y, w, h] = [block.0, block.1, block.2, block.3].map(|n| f64::from(n) * 3.75);
        let pip = if block.4 { "figure-pip" } else { "front" };
        fs::write(
            book.join(format!("{stem}.svg")),
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1575 675" width="1575" height="675"><g id="layer-scene"><rect width="1575" height="675" fill="#fafafa"/></g><g id="layer-{pip}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#283c1e"/></g><g id="layer-eggs"><circle cx="900" cy="500" r="9" fill="red"/></g></svg>"##
            ),
        )?;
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
                coverage: f64::from(block.2 * block.3) / f64::from(W * H),
            });
        }
        manifest.pages.push(PageEntry {
            page: *page,
            svg: format!("{stem}.svg"),
            paint: format!("{stem}.png"),
            paint_sha256: String::new(),
            drift: 0.0,
            missing_figures: Vec::new(),
            absent_figures: Vec::new(),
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

/// `art batch` for the book [`scaffolds`] made in `dir`. The cast flow gets
/// no approved sheets, so it asks for everyone.
fn batch_args(dir: &Path, flow: &str) -> Vec<String> {
    let at = |name: &str| s(&dir.join(name));
    let mut args = vec![
        "art".to_owned(),
        "batch".into(),
        "--flow".into(),
        flow.into(),
        "--scaffolds".into(),
        s(&dir.join("scaffolds").join(BOOK)),
        "--date".into(),
        DATE.into(),
        "--books".into(),
        at("books.json"),
        "--out".into(),
        at("batches"),
        "--runs".into(),
        at("runs"),
    ];
    if flow != "cast" {
        args.extend(["--cast".into(), at("cast")]);
    }
    args
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "a test: makes folders in a temp folder"
)]
fn a_character_with_an_approved_sheet_is_not_asked_for_again() -> Result<()> {
    let dir = tempfile::tempdir()?;
    scaffolds(dir.path())?;
    let mut args = batch_args(dir.path(), "cast");
    args.extend(["--cast".into(), s(&dir.path().join("cast"))]);
    run(&args)?;
    let cast = dir
        .path()
        .join("batches")
        .join(format!("{DATE}-{BOOK}-cast"));
    assert!(cast.join("01-cast-kate/prompt.txt").exists());
    assert!(!cast.join("01-cast-pip").exists() && !cast.join("02-cast-pip").exists());

    // A book's own people have theirs in the book's folder.
    let own = dir.path().join("cast").join(BOOK);
    fs::create_dir_all(&own)?;
    RgbaImage::from_pixel(8, 8, Rgba([4, 5, 6, 255])).save(own.join("kate.png"))?;
    args.extend(["--out".into(), s(&dir.path().join("again"))]);
    let i = args.iter().position(|a| a == "--out").unwrap_or_default();
    args.drain(i..i + 2);
    assert!(run(&args).is_err(), "nobody is left to ask for");
    Ok(())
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
    scaffolds(dir.path())?;
    let (out, runs) = (dir.path().join("batches"), dir.path().join("runs"));
    let whole = batch_args(dir.path(), "whole");
    run(&whole)?;

    let batch = out.join(format!("{DATE}-{BOOK}-whole"));
    let page = fs::read_to_string(batch.join("batch.html"))?;
    assert!(page.contains("Go Climbing: whole batch"));
    assert!(batch.join("01-spread-01/upload.png").exists());
    assert!(batch.join("01-spread-01/ref-1-pip.png").exists());
    assert!(!batch.join("02-spread-02/ref-1-pip.png").exists());
    assert!(
        fs::read_to_string(batch.join("03-spread-03/prompt.txt"))?
            .contains("In this picture: Pip.")
    );
    assert!(
        fs::read_to_string(batch.join("04-cover-front/prompt.txt"))?
            .contains("as the front cover of")
    );
    assert!(batch.join("05-cover-back/upload.png").exists());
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

    // Flow's download of a whole project has folders, and his uploads too.
    let project = downloads.join("Go Climbing/uploads");
    fs::create_dir_all(&project)?;
    for name in ["spread-02.jpg", "key.jpg"] {
        fs::copy(batch.join("upload").join(name), project.join(name))?;
    }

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
        .item(Flow::Whole, "spread-02")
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

    Ok(())
}

#[test]
fn a_figures_batch_holds_only_the_pages_with_someone_on_them() -> Result<()> {
    let dir = tempfile::tempdir()?;
    scaffolds(dir.path())?;
    run(&batch_args(dir.path(), "figures"))?;
    let figures = dir
        .path()
        .join("batches")
        .join(format!("{DATE}-{BOOK}-figures"));
    assert!(figures.join("01-spread-01").exists() && figures.join("02-spread-03").exists());
    assert!(figures.join("03-cover-front").exists());
    assert!(!figures.join("04-cover-back").exists());
    Ok(())
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "reads and writes the test's folders"
)]
fn a_cast_batch_shows_each_character_alone_and_matches_by_name() -> Result<()> {
    let dir = tempfile::tempdir()?;
    scaffolds(dir.path())?;
    let (out, runs) = (dir.path().join("batches"), dir.path().join("runs"));
    run(&batch_args(dir.path(), "cast"))?;
    let cast = out.join(format!("{DATE}-{BOOK}-cast"));
    // Pip alone, whole and in the middle, on white.
    let pip = image::open(cast.join("01-cast-pip/upload.png"))?.to_rgba8();
    assert_eq!(pip.get_pixel(960, 540).0, [40, 60, 30, 255]);
    for (x, y) in [(5, 5), (1915, 5), (5, 1075), (1915, 1075), (960, 20)] {
        assert_eq!(pip.get_pixel(x, y).0, [255, 255, 255, 255], "{x}, {y}");
    }
    // Only its name says whose sheet a picture is.
    let sheets = dir.path().join("sheets");
    fs::create_dir_all(&sheets)?;
    let painted = repaint(&cast.join("01-cast-pip/upload.png"), Some(Flow::Cast))?;
    painted.save(sheets.join("image.png"))?;
    // Flow puts the character in the name it gives a download.
    painted.save(sheets.join("Character_sheet_for_Pip_744f4e67.png"))?;
    // The drawing itself, back in the downloaded project, is not a try.
    pip.save(sheets.join("cast-pip_1234abcd.png"))?;
    run(&[
        "art",
        "ingest",
        "--batch",
        &s(&cast),
        "--runs",
        &s(&runs),
        &s(&sheets),
    ])?;
    assert!(cast.join("results/cast-pip/try-1.png").exists());
    assert!(!cast.join("results/cast-pip/try-2.png").exists());
    assert!(cast.join("results/unsure/image.png").exists());
    assert!(!cast.join("02-cast-kate/upload.png").exists());
    let mut args = batch_args(dir.path(), "cast");
    args.extend(["--pose".into(), "kate=spread-02".into()]);
    for arg in &mut args {
        if *arg == s(&out) {
            *arg = s(&dir.path().join("posed"));
        }
    }
    let Err(refused) = run(&args) else {
        anyhow::bail!("a posed page must draw them whole");
    };
    let said = refused.to_string();
    assert!(said.contains("not drawn whole on spread-02"), "{said}");
    assert!(
        fs::read_to_string(cast.join("02-cast-kate/prompt.txt"))?
            .contains("Kate (a child who climbs)")
    );
    Ok(())
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "a test: makes and reads batches in a temp folder"
)]
fn two_books_go_up_together_and_come_back_apart() -> Result<()> {
    let dir = tempfile::tempdir()?;
    scaffolds(dir.path())?;
    let (out, runs) = (dir.path().join("batches"), dir.path().join("runs"));
    run(&batch_args(dir.path(), "cast"))?;
    let first = out.join(format!("{DATE}-{BOOK}-cast"));
    // Keep Pip only: a character no page draws has nothing to upload.
    let mut batch: crate::batch::BatchFile =
        toml::from_str(&fs::read_to_string(first.join("batch.toml"))?)?;
    batch.items.truncate(1);
    fs::write(first.join("batch.toml"), toml::to_string(&batch)?)?;
    // The same batch again, as if for book 5.
    let second = dir.path().join("fifth");
    batch.book = "05-go-storm-chasing".into();
    fs::create_dir_all(second.join("upload"))?;
    fs::write(second.join("batch.toml"), toml::to_string(&batch)?)?;
    let pip = "upload/cast-pip.jpg";
    fs::copy(first.join(pip), second.join(pip))?;
    let joined = dir.path().join("joined");
    let together = [
        "art",
        "together",
        "--batch",
        &s(&second),
        "--batch",
        &s(&first),
        "--out",
        &s(&joined),
    ];
    run(&together)?;
    for name in ["book-01-cast-pip", "book-05-cast-pip", "key"] {
        assert!(joined.join(format!("upload/{name}.jpg")).exists(), "{name}");
    }
    let words = fs::read_to_string(joined.join("prompt-for-all.txt"))?;
    assert!(words.contains("1. book-01-cast-pip: Pip."), "{words}");
    assert!(run(&together).is_err(), "never writes over an upload");

    // One download for both books: each takes only its own.
    let back = dir.path().join("back");
    fs::create_dir_all(&back)?;
    let painted = repaint(
        &joined.join("upload/book-01-cast-pip.jpg"),
        Some(Flow::Cast),
    )?;
    for name in [
        "book-01-cast-pip",
        "book_05_cast_pip",
        "key",
        "character-pip",
    ] {
        painted.save(back.join(format!("{name}-painted.png")))?;
    }
    run(&[
        "art",
        "ingest",
        "--batch",
        &s(&first),
        "--runs",
        &s(&runs),
        &s(&back),
    ])?;
    assert!(first.join("results/cast-pip/try-1.png").exists());
    assert!(!first.join("results/unsure").exists());
    let record = fs::read_dir(first.join("results/cast-pip"))?.count();
    assert_eq!(record, 2, "one try and its side-by-side");
    Ok(())
}

/// What Flow sends back for an upload: resized to 16:9 and tinted by
/// `flow`, or left untinted.
pub(super) fn repaint(upload: &Path, flow: Option<Flow>) -> Result<RgbaImage> {
    let mut back = imageops::resize(
        &image::open(upload)?.to_rgba8(),
        320,
        180,
        FilterType::Triangle,
    );
    if let Some(flow) = flow {
        apply_tint(&mut back, tint(flow));
    }
    Ok(back)
}

/// The folders a Pieces run works in.
pub(super) struct Pieces {
    pub(super) book: PathBuf,
    pub(super) out: PathBuf,
    pub(super) runs: PathBuf,
}

pub(super) fn s(p: &Path) -> String {
    p.display().to_string()
}

impl Pieces {
    /// Make a batch of `flow`, its stitched pictures `from` for clean.
    pub(super) fn batch(&self, flow: &str, from: Option<&Path>) -> Result<PathBuf> {
        let mut args = vec![
            "art".to_owned(),
            "batch".into(),
            "--flow".into(),
            flow.into(),
            "--scaffolds".into(),
            s(&self.book),
            "--date".into(),
            DATE.into(),
            "--out".into(),
            s(&self.out),
            "--runs".into(),
            s(&self.runs),
        ];
        if let Some(from) = from {
            args.extend(["--from".to_owned(), s(from)]);
        }
        run(&args)?;
        Ok(self.out.join(format!("{DATE}-{BOOK}-{flow}")))
    }

    /// Answer every item of a batch the way `make` says, named by item so
    /// the test doesn't lean on layout matching, then ingest.
    #[expect(
        clippy::disallowed_methods,
        reason = "reads and writes the test's folders"
    )]
    pub(super) fn answer_all(
        &self,
        batch: &Path,
        make: &dyn Fn(&Path) -> Result<RgbaImage>,
    ) -> Result<()> {
        let downloads = batch.with_extension("downloads");
        fs::create_dir_all(&downloads)?;
        for entry in fs::read_dir(batch)? {
            let folder = entry?.path();
            let upload = folder.join("upload.png");
            if !upload.exists() {
                continue;
            }
            let name = folder
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            make(&upload)?.save(downloads.join(format!("{name}.png")))?;
        }
        run(&[
            "art",
            "ingest",
            "--batch",
            &s(batch),
            "--runs",
            &s(&self.runs),
            &s(&downloads),
        ])
    }

    pub(super) fn stitch(
        &self,
        scene: &Path,
        figures: &Path,
        out: &Path,
        pick: &[&str],
    ) -> Result<()> {
        let mut args = vec![
            "art".to_owned(),
            "stitch".into(),
            "--scaffolds".into(),
            s(&self.book),
            "--plate".into(),
            s(scene),
            "--figures".into(),
            s(figures),
            "--out".into(),
            s(out),
        ];
        for p in pick {
            args.extend(["--pick".to_owned(), (*p).to_owned()]);
        }
        run(&args)
    }
}

/// Pip shows the figures' tint, the paper around him the scene's.
fn check_stitched(done: &Path) -> Result<()> {
    let picture = image::open(done.join("spread-01.png"))?.to_rgba8();
    let tinted = |c: [u8; 4], flow: Flow| {
        let mut one = RgbaImage::from_pixel(1, 1, Rgba(c));
        apply_tint(&mut one, tint(flow));
        one.get_pixel(0, 0).0
    };
    let close = |a: [u8; 4], b: [u8; 4]| (0..3).all(|c| a[c].abs_diff(b[c]) <= 6);
    let pip = picture.get_pixel(70, 80).0;
    let paper = picture.get_pixel(300, 150).0;
    assert!(
        close(pip, tinted([40, 60, 30, 255], Flow::Figures)),
        "{pip:?}"
    );
    assert!(
        close(paper, tinted([250, 250, 250, 255], Flow::Scene)),
        "{paper:?}"
    );
    Ok(())
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "reads and writes the test's folders"
)]
fn pieces_stitch_then_clean_is_measured_away_from_the_seams() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let p = Pieces {
        book: scaffolds(dir.path())?,
        out: dir.path().join("batches"),
        runs: dir.path().join("runs"),
    };
    let stitched = dir.path().join("stitched");
    let scene = p.batch("scene", None)?;
    p.answer_all(&scene, &|u| repaint(u, Some(Flow::Scene)))?;
    let figures = p.batch("figures", None)?;
    p.answer_all(&figures, &|u| repaint(u, Some(Flow::Figures)))?;
    // Each flow numbers its own tries and keeps its own prompt.
    assert!(figures.join("results/spread-01/try-1.png").exists());
    let run = RunRecord::open(&p.runs, BOOK, DATE)?;
    for flow in [Flow::Scene, Flow::Figures] {
        let item = run
            .item(flow, "spread-01")
            .ok_or_else(|| anyhow::anyhow!("no {flow}/spread-01"))?;
        assert_eq!(item.tries.len(), 1, "{}", item.key());
        assert_eq!(item.tries[0].number, 1, "{}", item.key());
    }
    assert_ne!(
        run.item(Flow::Scene, "spread-01").map(|i| &i.prompt),
        run.item(Flow::Figures, "spread-01").map(|i| &i.prompt)
    );
    p.stitch(&scene, &figures, &stitched, &[])?;
    let done = stitched.join(BOOK);
    let record: crate::commands::art::stitch::StitchFile =
        toml::from_str(&fs::read_to_string(done.join("stitch.toml"))?)?;
    assert_eq!(record.pages.len(), 5);
    assert_eq!(record.pages[0].pieces.len(), 2, "plate and Pip");
    assert_eq!(record.pages[1].pieces.len(), 1, "no one on spread 2");
    assert!(record.pages[0].seam_share > 0.0);
    assert!(record.pages[1].seam_share.abs() < f64::EPSILON);
    assert!(
        record.pages[0]
            .pieces
            .iter()
            .all(|p| p.placement == crate::stitch::Placement::Stretched && p.score > 0.9)
    );
    check_stitched(&done)?;
    // Asking for a try that isn't there is an error, not a silent pick.
    assert!(
        p.stitch(&scene, &figures, &stitched, &["figures:1=9"])
            .is_err()
    );

    // The clean batch sends the stitched spreads and keeps their seams
    // beside it, out of the folders Jim uploads from.
    let clean = p.batch("clean", Some(&done))?;
    assert!(clean.join("seams/spread-01.png").exists());
    assert!(!clean.join("01-spread-01/seams.png").exists());
    p.answer_all(&clean, &|u| {
        let mut back = repaint(u, None)?;
        if u.to_string_lossy().contains("spread-02") {
            // A clean pass that repainted everything.
            for px in back.pixels_mut() {
                px.0 = [255 - px.0[0], 255 - px.0[1], 255 - px.0[2], 255];
            }
        }
        Ok(back)
    })?;
    let record = RunRecord::open(&p.runs, BOOK, DATE)?;
    let moved = |id: &str| {
        record
            .item(Flow::Clean, id)
            .and_then(|i| i.tries.last())
            .and_then(|t| t.changed_outside_seams)
    };
    let gentle = moved("spread-01").unwrap_or(1.0);
    let harsh = moved("spread-02").unwrap_or(0.0);
    assert!(gentle < 0.02, "{gentle}");
    assert!(harsh > 0.9, "{harsh}");
    Ok(())
}
