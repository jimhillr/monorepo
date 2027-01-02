//! Blue Eel's page on a tablet, for the tests that use the built app on one
//! (`../android_tablet`, `../ipad`). Each has its own way to ask the page
//! something and its own hands; buttons and tracing are touched on the
//! screen, not here.

use super::Worked;
use serde::Deserialize;
use serde_json::Value;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// How long anything may take: a pretend tablet is slow, above all at first.
pub const PATIENCE: Duration = Duration::from_secs(90);

/// How long a touch may take to be felt.
const FELT: Duration = Duration::from_secs(8);

const CHECK: &str = ".grown-up-check";

/// The page's own answers.
pub trait Answers {
    /// Runs `js`, the inside of an `async` function, and reads what it
    /// returns.
    fn answer(&mut self, js: &str) -> Worked<Value>;
}

/// A person's hands, on the tablet's screen in the screen's own units.
pub trait Hands {
    fn tap(&self, at: (f64, f64)) -> Worked;

    /// One finger down at the first of `points`, along the rest, and up.
    fn draw(&self, points: &[(f64, f64)]) -> Worked;

    /// Where to touch to find out where the page is. One place is enough
    /// when a unit is a pixel of the page's `devicePixelRatio`; with two,
    /// far apart, the page's size on the screen is measured.
    fn feels_for_the_page(&self) -> Worked<Vec<(f64, f64)>>;
}

#[derive(Deserialize)]
struct Point {
    x: f64,
    y: f64,
    #[serde(default, rename = "type")]
    kind: String,
}

pub struct Page {
    answers: Box<dyn Answers>,
    place: Option<Place>,
}

/// How far the page is from the screen's corner, and how many of the screen's
/// units one of its own pixels is.
#[derive(Clone, Copy)]
struct Place {
    left: f64,
    top: f64,
    scale: f64,
}

impl Place {
    fn of(self, at: &Point) -> (f64, f64) {
        (self.left + at.x * self.scale, self.top + at.y * self.scale)
    }
}

impl Page {
    pub fn new(answers: impl Answers + 'static) -> Self {
        Self {
            answers: Box::new(answers),
            place: None,
        }
    }

    /// Runs `js` in the page and reads what it returns.
    pub fn run<T: serde::de::DeserializeOwned>(&mut self, js: &str) -> Worked<T> {
        let answer = self.answers.answer(js)?;
        let read = serde_json::from_value(answer.clone());
        Ok(read.map_err(|e| format!("{js}: {e}: {answer}"))?)
    }

    pub fn until(&mut self, js: &str) -> Worked {
        let started = Instant::now();
        loop {
            match self.run::<bool>(js) {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                // The page was still opening.
                Err(e) if e.to_string().contains("navigated") => {}
                Err(e) => return Err(e),
            }
            if started.elapsed() > PATIENCE {
                let shown: String = self.run("return document.body.innerText;")?;
                return Err(format!("never: {js}\nOn screen:\n{shown}").into());
            }
            sleep(Duration::from_millis(100));
        }
    }

    pub fn wait_for(&mut self, words: &str) -> Worked {
        self.until(&format!(
            "return (document.body?.innerText ?? '').includes({words:?});"
        ))
    }

    /// Whether it shows `words` now.
    #[allow(dead_code, reason = "only the iPad's test asks")]
    pub fn shows(&mut self, words: &str) -> Worked<bool> {
        self.run(&format!(
            "return (document.body?.innerText ?? '').includes({words:?});"
        ))
    }

    /// Where the page is, from touches it never acts on.
    fn place(&mut self, hands: &impl Hands) -> Worked<Place> {
        if let Some(place) = self.place {
            return Ok(place);
        }
        self.run::<()>(
            "window.touched = null; \
             const kinds = ['pointerdown', 'pointerup', 'touchstart', 'touchend', 'mousedown', 'mouseup', 'click']; \
             const stop = (e) => { e.preventDefault(); e.stopImmediatePropagation(); \
               if (e.type === 'pointerdown') window.touched = { x: e.clientX, y: e.clientY, type: e.pointerType }; }; \
             for (const kind of kinds) window.addEventListener(kind, stop, { capture: true, passive: false }); \
             window.stopStopping = () => { for (const kind of kinds) window.removeEventListener(kind, stop, { capture: true }); }; \
             return null;",
        )?;
        let touches = hands.feels_for_the_page()?;
        let felt: Worked<Vec<Point>> = touches.iter().map(|at| self.feels(hands, *at)).collect();
        // A touch's click can come well after it on a slow tablet.
        sleep(Duration::from_secs(2));
        self.run::<()>("window.stopStopping(); return null;")?;
        let felt = felt?;
        let (Some(at), Some(touched)) = (touches.first(), felt.first()) else {
            return Err("nowhere to touch".into());
        };
        let scale = match (touches.get(1), felt.get(1)) {
            (Some(at_2), Some(touched_2)) => {
                (at_2.0 - at.0).hypot(at_2.1 - at.1)
                    / (touched_2.x - touched.x).hypot(touched_2.y - touched.y)
            }
            _ => self.run("return devicePixelRatio;")?,
        };
        let place = Place {
            left: at.0 - touched.x * scale,
            top: at.1 - touched.y * scale,
            scale,
        };
        self.place = Some(place);
        Ok(place)
    }

    /// Touches the screen at `at` until the page feels it, and says where.
    /// The first touch can be lost: it may only bring the window forward.
    fn feels(&mut self, hands: &impl Hands, at: (f64, f64)) -> Worked<Point> {
        let started = Instant::now();
        while started.elapsed() < PATIENCE {
            self.run::<()>("window.touched = null; return null;")?;
            hands.tap(at)?;
            let touched = Instant::now();
            while touched.elapsed() < FELT {
                if let Some(point) = self.run::<Option<Point>>("return window.touched;")? {
                    return if point.kind == "touch" {
                        Ok(point)
                    } else {
                        Err(format!("the page felt a {}, not a touch", point.kind).into())
                    };
                }
                sleep(Duration::from_millis(100));
            }
        }
        Err(format!("the page never felt a touch at {at:?}").into())
    }

    /// Touches the button, link or label named `name`, once it is there,
    /// ready and still. A page can still move under a finger on a slow tablet, so,
    /// as a person would, it touches again when the button felt nothing.
    pub fn press(&mut self, hands: &impl Hands, name: &str) -> Worked {
        let place = self.place(hands)?;
        let find = format!(
            "if ([...document.querySelectorAll('link[rel=stylesheet]')].some((l) => !l.sheet)) return null; \
             const named = [...document.querySelectorAll('main button, main a, main label')].find((e) => \
             !e.disabled && (e.getAttribute('aria-label') || e.innerText).trim().split('\\n')[0] === {name:?}); \
             if (!named) return null; \
             named.scrollIntoView({{ block: 'center' }}); \
             if (window.watched !== named) {{ window.watched = named; window.felt = false; \
               const feel = (e) => {{ if (!named.contains(e.target)) return; \
                 window.felt = true; window.watched = null; window.removeEventListener('click', feel, true); }}; \
               window.addEventListener('click', feel, true); }} \
             const box = named.getBoundingClientRect(); \
             return {{ x: box.x + box.width / 2, y: box.y + box.height / 2 }};"
        );
        let started = Instant::now();
        let mut last = None;
        while started.elapsed() < PATIENCE {
            match self.run::<Option<Point>>(&find)? {
                Some(at) if last == Some((at.x, at.y)) => {
                    hands.tap(place.of(&at))?;
                    let touched = Instant::now();
                    while touched.elapsed() < FELT {
                        if self.run("return window.felt === true;")? {
                            return Ok(());
                        }
                        sleep(Duration::from_millis(100));
                    }
                    eprintln!("{name:?} felt no touch at {:?}", place.of(&at));
                    last = None;
                }
                at => last = at.map(|at| (at.x, at.y)),
            }
            sleep(Duration::from_millis(200));
        }
        let shown: String = self.run("return document.body.innerText;")?;
        Err(format!("never could press {name:?}\nOn screen:\n{shown}").into())
    }

    /// Draws each stroke of the letter on show, along its demonstration.
    pub fn trace(&mut self, hands: &impl Hands) -> Worked {
        let place = self.place(hands)?;
        let path: Vec<Point> = self.run(
            "const box = document.querySelector('#eel-canvas').getBoundingClientRect(); \
             return window.eelCanvas.demonstrationPath().map((p) => \
             ({ x: box.x + p.x, y: box.y + p.y, type: p.type || '' }));",
        )?;
        let mut strokes: Vec<Vec<(f64, f64)>> = Vec::new();
        for point in &path {
            match strokes.last_mut() {
                Some(stroke) if point.kind != "start" => stroke.push(place.of(point)),
                _ => strokes.push(vec![place.of(point)]),
            }
        }
        if strokes.is_empty() {
            return Err("there is no letter to trace".into());
        }
        strokes.iter().try_for_each(|stroke| hands.draw(stroke))
    }

    /// Follows a link to `address`, written as Blue Eel's pages write them.
    pub fn link(&mut self, address: &str) -> Worked {
        self.run(&format!(
            "const link = document.createElement('a'); link.href = {address:?}; \
             document.body.append(link); link.click(); link.remove(); return null;"
        ))
    }

    /// Presses what `selector` finds, once it is there.
    pub fn follow(&mut self, selector: &str) -> Worked {
        self.until(&format!(
            "const found = document.querySelector({selector:?}); found?.click(); return !!found;"
        ))
    }

    /// Opens Blue Eel's page at `path`, and waits for it.
    pub fn go(&mut self, path: &str) -> Worked {
        const HEADING: &str = "return document.querySelector('main h1')?.innerText ?? '';";
        let before: String = self.run(HEADING)?;
        self.link(path)?;
        self.until(&format!("return {before:?} !== (() => {{ {HEADING} }})();"))
    }

    /// Types `text` into the field `selector` finds.
    pub fn write(&mut self, selector: &str, text: &str) -> Worked {
        self.until(&format!(
            "const field = document.querySelector({selector:?}); if (!field) return false; \
             field.value = {text:?}; \
             field.dispatchEvent(new Event('input', {{ bubbles: true }})); return true;"
        ))
    }

    /// Waits for the grown-up check and reads its two numbers.
    pub fn asked(&mut self) -> Worked<(u32, u32)> {
        self.until("return document.activeElement?.name === 'grown-up-check';")?;
        let question: String = self.run(&format!(
            "return document.querySelector('{CHECK} [role=status]').innerText;"
        ))?;
        let mut numbers = question
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|number| number.parse().ok());
        match (numbers.next(), numbers.next()) {
            (Some(a), Some(b)) => Ok((a, b)),
            _ => Err(format!("the check asked {question:?}").into()),
        }
    }

    pub fn check_closed(&mut self) -> Worked {
        self.until(&format!("return !document.querySelector('{CHECK}');"))
    }

    /// A grown-up answers it.
    pub fn answers(&mut self) -> Worked {
        let (a, b) = self.asked()?;
        self.write("[name=grown-up-check]", &(a * b).to_string())?;
        self.run::<()>(&format!(
            "document.querySelector('{CHECK} [type=submit]').click(); return null;"
        ))?;
        self.check_closed()
    }
}
