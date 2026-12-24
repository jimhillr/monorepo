//! Looking messages up along the locale chain.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};

use crate::{Catalog, Direction, Locale, Message};

type Bundle = FluentBundle<FluentResource>;
type Args<'a> = [(&'static str, FluentValue<'a>)];

/// A locale's messages. A trait, so that only [`I18n::load`] brings Fluent
/// into an app's download: one that ships only `en-US` never calls it.
trait Translation {
    /// The text of `id`, or `None` when it isn't here or can't be filled in:
    /// whole en-US beats a sentence with a hole in it.
    fn text(&self, id: &str, args: &Args) -> Option<String>;
}

impl Translation for Bundle {
    fn text(&self, id: &str, args: &Args) -> Option<String> {
        format(self, id, args).and_then(|(text, whole)| whole.then_some(text))
    }
}

thread_local! {
    /// The `en-US` files read so far, by the address of their [`Catalog`].
    /// Each is read once, when a page first needs a message of it.
    static EN_US: RefCell<Vec<(usize, Rc<Bundle>)>> = const { RefCell::new(Vec::new()) };
}

/// A page's locale and its messages. Cheap to clone.
#[derive(Clone)]
pub struct I18n {
    locale: Locale,
    /// What was loaded, best locale first. `en-US` isn't here: each
    /// message brings its own.
    loaded: Rc<[Box<dyn Translation>]>,
}

/// Why a locale's messages couldn't be loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// A file is for a locale the page's locale doesn't fall back to.
    NotInChain(Locale),
    /// A file isn't Fluent, with the first problem.
    Unreadable(Locale, String),
    /// Two files of one locale have the same message.
    Repeated(Locale, String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::NotInChain(locale) => {
                write!(f, "{locale} isn't one the page's locale falls back to")
            }
            LoadError::Unreadable(locale, why) => {
                write!(f, "a {locale} file isn't Fluent: {why}")
            }
            LoadError::Repeated(locale, why) => write!(f, "two {locale} files clash: {why}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl I18n {
    /// `en-US`, which is compiled in.
    #[must_use]
    pub fn en_us() -> Self {
        I18n {
            locale: Locale::en_us(),
            loaded: Rc::new([]),
        }
    }

    /// `locale`, from the text of its Fluent files and those of the locales
    /// it falls back to, in any order. A message none of them has shows in
    /// `en-US`. Pass only reviewed messages (decision 0002, point 10): this
    /// shows whatever it is given.
    ///
    /// # Errors
    ///
    /// When a file can't be used, so the page can stay in `en-US` rather
    /// than show half of it.
    pub fn load(locale: Locale, files: &[(Locale, &str)]) -> Result<Self, LoadError> {
        let chain = locale.chain();
        if let Some((other, _)) = files.iter().find(|(l, _)| !chain.contains(l)) {
            return Err(LoadError::NotInChain(other.clone()));
        }
        let mut loaded: Vec<Box<dyn Translation>> = Vec::new();
        for link in chain {
            let texts: Vec<&str> = files
                .iter()
                .filter(|(of, _)| *of == link)
                .map(|(_, text)| *text)
                .collect();
            if !texts.is_empty() {
                loaded.push(Box::new(bundle(&link, &texts)?));
            }
        }
        Ok(I18n {
            locale,
            loaded: loaded.into(),
        })
    }

    /// The page's locale, for `<html lang>`.
    #[must_use]
    pub fn locale(&self) -> &Locale {
        &self.locale
    }

    /// Which way the page runs, for `<html dir>`.
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.locale.direction()
    }

    /// `message` in the best locale that has it. `tr!` and `tr_in!` call
    /// this and check the arguments first; call it directly only for a
    /// message chosen at run time.
    #[must_use]
    pub fn text(&self, message: Message, args: &Args) -> String {
        let mut translations = self.loaded.iter();
        translations
            .find_map(|locale| locale.text(message.id(), args))
            .unwrap_or_else(|| message.en_us(args))
    }
}

/// Reads the files of one locale.
fn bundle(locale: &Locale, files: &[&str]) -> Result<Bundle, LoadError> {
    let mut bundle = empty(locale);
    for text in files {
        let file = FluentResource::try_new((*text).to_string())
            .map_err(|(_, errors)| LoadError::Unreadable(locale.clone(), first(&errors)))?;
        bundle
            .add_resource(file)
            .map_err(|errors| LoadError::Repeated(locale.clone(), first(&errors)))?;
    }
    Ok(bundle)
}

/// The first problem, in words.
fn first(errors: &[impl ToString]) -> String {
    errors.first().map_or_else(String::new, ToString::to_string)
}

fn empty(locale: &Locale) -> Bundle {
    let mut bundle = Bundle::new(vec![locale.id().clone()]);
    // Marks that keep a name's direction from spilling into the sentence
    // around it. Our names are Latin, so only right-to-left text needs
    // them, and en-US stays free of invisible characters.
    bundle.set_use_isolating(locale.direction() == Direction::Rtl);
    // `NUMBER()`, for ordinals and digits. It fails only when added twice.
    let _ = bundle.add_builtins();
    bundle
}

/// The `en-US` text of a message that needs Fluent.
pub(crate) fn en_us_text(catalog: &'static Catalog, id: &str, args: &Args) -> String {
    format(&en_us(catalog), id, args).map_or_else(|| id.to_string(), |(text, _)| text)
}

/// The bundle of a compiled-in file, read on first use.
fn en_us(catalog: &'static Catalog) -> Rc<Bundle> {
    let key = std::ptr::from_ref(catalog) as usize;
    EN_US.with_borrow_mut(|read| {
        if let Some((_, bundle)) = read.iter().find(|(k, _)| *k == key) {
            return Rc::clone(bundle);
        }
        // The build script parsed this text, so nothing is left out here.
        let file = FluentResource::try_new(catalog.ftl().to_string());
        let mut bundle = empty(&Locale::en_us());
        bundle.add_resource_overriding(file.unwrap_or_else(|(file, _)| file));
        let bundle = Rc::new(bundle);
        read.push((key, Rc::clone(&bundle)));
        bundle
    })
}

/// A bundle's text for `id`, and whether every part of it could be filled
/// in. `None` when the bundle doesn't have it.
fn format(bundle: &Bundle, id: &str, args: &Args) -> Option<(String, bool)> {
    let pattern = bundle.get_message(id)?.value()?;
    let mut fluent = FluentArgs::with_capacity(args.len());
    for (name, value) in args {
        fluent.set(*name, value.clone());
    }
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(&fluent), &mut errors);
    Some((text.into_owned(), errors.is_empty()))
}
