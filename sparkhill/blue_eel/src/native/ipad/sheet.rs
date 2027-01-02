//! The iPad's own sign-in sheet, `ASWebAuthenticationSession`: Safari over
//! the app, which the app can't look into. It hands the answer to this app
//! alone, so no other app or page can send one, and nothing is opened by an
//! address as on Android.
//!
//! **It remembers nobody.** The sheet has cookies of its own, gone when it
//! closes, so there is no browser to sign out afterwards.

use super::window;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_authentication_services::{
    ASWebAuthenticationPresentationContextProviding, ASWebAuthenticationSession,
    ASWebAuthenticationSessionErrorCode,
};
use objc2_foundation::{NSError, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::UIWindow;
use std::sync::Mutex;
use tokio::sync::oneshot::channel;

/// How a sheet ended.
pub enum Ended {
    /// At this address of the app's.
    CameBack(String),
    /// The person closed it.
    Closed,
    /// The iPad wouldn't open it.
    NeverOpened,
}

define_class!(
    // SAFETY: NSObject asks nothing of a class made from it, and this one
    // does nothing when it is dropped.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Retained<UIWindow>]
    /// Says which window the sheet opens over.
    struct Over;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for Over {}

    // SAFETY: the one method it has, with the types Apple gives it.
    unsafe impl ASWebAuthenticationPresentationContextProviding for Over {
        #[unsafe(method_id(presentationAnchorForWebAuthenticationSession:))]
        fn window(&self, _: &ASWebAuthenticationSession) -> Retained<UIWindow> {
            self.ivars().clone()
        }
    }
);

impl Over {
    fn new(window: Retained<UIWindow>, main: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(window);
        // SAFETY: `init` is how every NSObject is made ready.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![super(this), init]
        }
    }
}

/// Shows `address` over the app until it leads to an address of `scheme`'s
/// or the person closes it.
pub async fn sign_in(address: &str, scheme: &str) -> Ended {
    let Some(main) = MainThreadMarker::new() else {
        return Ended::NeverOpened;
    };
    let url = NSURL::URLWithString(&NSString::from_str(address));
    let Some((url, window)) = url.zip(window(main)) else {
        return Ended::NeverOpened;
    };
    let (says, ended) = channel();
    // Apple calls it once, and doesn't promise on which thread.
    let says = Mutex::new(Some(says));
    let done = RcBlock::new(move |address: *mut NSURL, error: *mut NSError| {
        // SAFETY: each is null or Apple's own object, there for this call.
        #[allow(unsafe_code)]
        let (address, error) = unsafe { (address.as_ref(), error.as_ref()) };
        let says = says.lock().ok().and_then(|mut says| says.take());
        if let Some(says) = says {
            let _ = says.send(how(address, error));
        }
    });
    let over = Over::new(window, main);
    // SAFETY: `done` is a whole block that takes what Apple gives it, and
    // `over`, which the sheet doesn't keep, is here until the sheet ends.
    #[allow(unsafe_code)]
    #[allow(deprecated, reason = "what replaces it needs iPadOS 17.4")]
    let (sheet, opened) = unsafe {
        let sheet = ASWebAuthenticationSession::initWithURL_callbackURLScheme_completionHandler(
            ASWebAuthenticationSession::alloc(),
            &url,
            Some(&NSString::from_str(scheme)),
            RcBlock::as_ptr(&done),
        );
        sheet.setPresentationContextProvider(Some(ProtocolObject::from_ref(&*over)));
        sheet.setPrefersEphemeralWebBrowserSession(true);
        let opened = sheet.start();
        (sheet, opened)
    };
    let ended = if opened {
        ended.await.unwrap_or(Ended::NeverOpened)
    } else {
        Ended::NeverOpened
    };
    drop((sheet, over));
    ended
}

fn how(address: Option<&NSURL>, error: Option<&NSError>) -> Ended {
    if let Some(address) = address.and_then(NSURL::absoluteString) {
        return Ended::CameBack(address.to_string());
    }
    let closed = ASWebAuthenticationSessionErrorCode::CanceledLogin.0;
    match error {
        Some(error) if error.code() == closed => Ended::Closed,
        _ => Ended::NeverOpened,
    }
}
