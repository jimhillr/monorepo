//! The iPad's own screens for files: where to save one, and which to choose.
//! The app sees only what the person picks there, so it needs no permission.

use super::window;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::{UIDocumentPickerDelegate, UIDocumentPickerViewController};
use objc2_uniform_type_identifiers::UTType;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use tokio::sync::oneshot::{Sender, channel};

define_class!(
    // SAFETY: NSObject asks nothing of a class made from it, and this one
    // does nothing when it is dropped.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Cell<Option<Sender<Vec<PathBuf>>>>]
    /// Hears what the person picked, or that they changed their mind.
    struct Hears;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for Hears {}

    // SAFETY: two of its methods, with the types Apple gives them.
    unsafe impl UIDocumentPickerDelegate for Hears {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn picked(&self, _: &UIDocumentPickerViewController, files: &NSArray<NSURL>) {
            self.say(files.iter().filter_map(|file| file.to_file_path()).collect());
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _: &UIDocumentPickerViewController) {
            self.say(Vec::new());
        }
    }
);

impl Hears {
    fn new(says: Sender<Vec<PathBuf>>, main: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(Cell::new(Some(says)));
        // SAFETY: `init` is how every NSObject is made ready.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![super(this), init]
        }
    }

    fn say(&self, files: Vec<PathBuf>) {
        if let Some(says) = self.ivars().take() {
            let _ = says.send(files);
        }
    }
}

/// Asks where to put a copy of `file`, and says whether there is one.
pub async fn save(file: &Path) -> bool {
    let Some((main, file)) = MainThreadMarker::new().zip(NSURL::from_file_path(file)) else {
        return false;
    };
    let files = NSArray::from_retained_slice(&[file]);
    let screen = UIDocumentPickerViewController::alloc(main);
    let screen = UIDocumentPickerViewController::initForExportingURLs_asCopy(screen, &files, true);
    !picked(&screen, main).await.is_empty()
}

/// Asks for a file of one of `kinds`, such as `application/pdf`, or more
/// than one if `many`. Each is a copy, for the app to delete.
pub async fn choose(kinds: &[String], many: bool) -> Vec<PathBuf> {
    let Some(main) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let kinds: Vec<_> = kinds
        .iter()
        .filter_map(|kind| UTType::typeWithMIMEType(&NSString::from_str(kind)))
        .collect();
    let kinds = NSArray::from_retained_slice(&kinds);
    let screen = UIDocumentPickerViewController::alloc(main);
    let screen =
        UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(screen, &kinds, true);
    screen.setAllowsMultipleSelection(many);
    picked(&screen, main).await
}

/// Shows `screen` over the app, and waits for what is picked there.
async fn picked(screen: &UIDocumentPickerViewController, main: MainThreadMarker) -> Vec<PathBuf> {
    let page = window(main).and_then(|window| window.rootViewController());
    let Some(page) = page.filter(|page| page.presentedViewController().is_none()) else {
        return Vec::new();
    };
    let (says, picked) = channel();
    // The screen doesn't keep it, so it is here until someone has picked.
    let hears = Hears::new(says, main);
    screen.setDelegate(Some(ProtocolObject::from_ref(&*hears)));
    // Left only by its own buttons: it says nothing when it is swiped away.
    screen.setModalInPresentation(true);
    page.presentViewController_animated_completion(screen, true, None);
    let picked = picked.await.unwrap_or_default();
    drop(hears);
    picked
}
