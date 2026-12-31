//! What only an iPad's own code can do for Blue Eel (sparkhill decision
//! 0009). Apple's code is called through functions `objc2` marks unsafe,
//! so all of it is here (LIN-002, `../../../../standards/docs/rust.md`).

use objc2::MainThreadMarker;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL, NSURLIsExcludedFromBackupKey};
use objc2_ui_kit::UIApplication;
use std::io;
use std::path::Path;

/// Has iPadOS leave `folder`, and everything ever put in it, out of iCloud
/// and computer backups: a learner's name must not reach either (SPRK-006).
pub fn never_back_up(folder: &Path) -> io::Result<()> {
    let folder = folder.to_str().ok_or(io::ErrorKind::InvalidFilename)?;
    let folder = NSURL::fileURLWithPath(&NSString::from_str(folder));
    let yes = NSNumber::new_bool(true);
    // SAFETY: the key is one of Apple's constants, there for as long as the
    // app runs, and its value is a yes or no in an `NSNumber`, as Apple asks.
    #[allow(unsafe_code)]
    let marked =
        unsafe { folder.setResourceValue_forKey_error(Some(&yes), NSURLIsExcludedFromBackupKey) };
    marked.map_err(|e| io::Error::other(e.localizedDescription().to_string()))
}

/// Opens `url` in the iPad's browser or mail app. Only the app's main
/// thread may ask, which is the one its pages are drawn on.
pub fn open(url: &str) {
    let app = MainThreadMarker::new().map(UIApplication::sharedApplication);
    let url = NSURL::URLWithString(&NSString::from_str(url));
    if let Some((app, url)) = app.zip(url) {
        // SAFETY: the options are empty, so none has a wrong type.
        #[allow(unsafe_code)]
        unsafe {
            app.openURL_options_completionHandler(&url, &NSDictionary::new(), None);
        }
    }
}
