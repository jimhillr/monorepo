use super::*;
use image::Luma;

const W: u32 = 630;
const H: u32 = 270;
/// The sky's calm area, Pip, and an egg.
const CALM: [u32; 4] = [20, 20, 250, 80];
const PIP: [u32; 4] = [400, 120, 80, 100];
const EGG: [u32; 4] = [100, 220, 24, 20];

fn inside(x: u32, y: u32, [x0, y0, w, h]: [u32; 4]) -> bool {
    (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y)
}

fn mask(r: [u32; 4]) -> GrayImage {
    GrayImage::from_fn(W, H, |x, y| Luma([if inside(x, y, r) { 255 } else { 0 }]))
}

/// Sky, ground, Pip `moved` right with a dark hat, and the egg or not.
fn spread(moved: u32, egg: bool) -> RgbaImage {
    RgbaImage::from_fn(W, H, |x, y| {
        let pip = x.checked_sub(moved).is_some_and(|x| inside(x, y, PIP));
        Rgba(if egg && inside(x, y, EGG) {
            [180, 60, 30, 255]
        } else if pip && y < PIP[1] + 30 {
            [230, 120, 20, 255]
        } else if pip {
            [90, 60, 40, 255]
        } else if y < 150 {
            [150, 200, 240, 255]
        } else {
            [110, 160, 70, 255]
        })
    })
}

fn limits() -> Limits {
    Limits {
        min_side: 200,
        ..Limits::default()
    }
}

struct Case {
    figures: Vec<(String, GrayImage)>,
    calm: GrayImage,
    eggs: GrayImage,
}

fn case() -> Case {
    Case {
        figures: vec![("pip".into(), mask(PIP))],
        calm: mask(CALM),
        eggs: mask(EGG),
    }
}

fn subject<'a>(case: &'a Case, sent: &'a RgbaImage, result: &'a RgbaImage) -> Subject<'a> {
    Subject {
        flow: Flow::Whole,
        sent: Some(sent),
        result,
        figures: &case.figures,
        diagram: None,
        front: None,
        calm: Some(&case.calm),
        eggs: None,
        changed: None,
    }
}

#[test]
fn a_faithful_repaint_passes_even_at_another_shape() {
    let (c, sent) = (case(), spread(0, false));
    let result = imageops::resize(&sent, 480, 270, FilterType::Triangle);
    let got = check(&subject(&c, &sent, &result), &limits());
    assert_eq!(got.failed(), None, "{:?}", got.findings);
    assert_eq!(got.paint.dimensions(), (W, H));
}

#[test]
fn small_or_square_pictures_fail() {
    let (c, sent) = (case(), spread(0, false));
    let tiny = imageops::resize(&sent, 200, 86, FilterType::Triangle);
    let wrong = check(&subject(&c, &sent, &tiny), &limits()).failed();
    assert!(wrong.is_some_and(|w| w.contains("too small")));
    let square = imageops::resize(&sent, 270, 270, FilterType::Triangle);
    let wrong = check(&subject(&c, &sent, &square), &limits()).failed();
    assert!(wrong.is_some_and(|w| w.contains("wrong shape")));
}

#[test]
fn a_moved_figure_fails_by_name() {
    let (c, sent) = (case(), spread(0, false));
    let result = spread(60, false);
    let wrong = check(&subject(&c, &sent, &result), &limits()).failed();
    assert!(
        wrong.as_ref().is_some_and(|w| w.starts_with("Pip moved")),
        "{wrong:?}"
    );
}

#[test]
fn a_busy_calm_area_fails_unless_the_scaffold_drew_there() {
    let (c, sent) = (case(), spread(0, false));
    let mut busy = sent.clone();
    for (x, y, px) in busy.enumerate_pixels_mut() {
        if inside(x, y, CALM) && (x / 6 + y / 6) % 2 == 0 {
            *px = Rgba([40, 60, 90, 255]);
        }
    }
    let mut s = subject(&c, &sent, &busy);
    let wrong = check(&s, &limits()).failed();
    assert!(wrong.is_some_and(|w| w.contains("kept for the words")));
    let front = mask(CALM);
    s.front = Some(&front);
    let got = check(&s, &limits());
    assert_eq!(got.failed(), None, "{:?}", got.findings);
}

#[test]
fn a_lost_egg_is_put_back_not_failed() {
    let (c, sent) = (case(), spread(0, true));
    for (result, says) in [
        (spread(0, true), "eggs 1 found, 0 put back"),
        (spread(0, false), "eggs 0 found, 1 put back"),
    ] {
        let mut s = subject(&c, &sent, &result);
        s.flow = Flow::Clean;
        s.eggs = Some(&c.eggs);
        let got = check(&s, &limits());
        assert_eq!(got.failed(), None, "{:?}", got.findings);
        assert!(
            got.findings.iter().any(|f| f.measured == says),
            "{:?}",
            got.findings
        );
        assert_eq!(got.paint.get_pixel(112, 230).0, [180, 60, 30, 255]);
    }
}

#[test]
fn paint_on_the_white_around_the_figures_fails() {
    let c = case();
    let on_white = |stray: bool| {
        RgbaImage::from_fn(W, H, |x, y| {
            Rgba(if inside(x, y, PIP) && y < PIP[1] + 30 {
                [230, 120, 20, 255]
            } else if inside(x, y, PIP) {
                [90, 60, 40, 255]
            } else if stray && y > 240 {
                [110, 160, 70, 255]
            } else {
                [255, 255, 255, 255]
            })
        })
    };
    let sent = on_white(false);
    for (stray, ok) in [(false, true), (true, false)] {
        let result = on_white(stray);
        let mut s = subject(&c, &sent, &result);
        s.flow = Flow::Figures;
        let got = check(&s, &limits());
        assert_eq!(got.failed().is_none(), ok, "{:?}", got.findings);
    }
}

#[test]
fn clean_change_only_fails_once_a_limit_is_set() {
    let (c, sent) = (case(), spread(0, false));
    let mut s = subject(&c, &sent, &sent);
    s.flow = Flow::Clean;
    s.changed = Some(0.4);
    assert_eq!(check(&s, &limits()).failed(), None);
    let strict = Limits {
        max_clean_change: Some(0.1),
        ..limits()
    };
    let wrong = check(&s, &strict).failed();
    assert!(wrong.is_some_and(|w| w.starts_with("too much was changed")));
}

#[test]
fn the_committed_settings_read_and_match_the_defaults_they_state() -> anyhow::Result<()> {
    let settings: Settings = toml::from_str(include_str!("../../v4/pipeline.toml"))?;
    assert_eq!(settings, Settings::default());
    assert!(toml::from_str::<Settings>("[check]\nmin_syde = 1").is_err());
    Ok(())
}
