//! "Is this person already signed in?", asked without leaving the page.
//!
//! Every app shares one sign-in page, which remembers who signed in on this
//! browser. An app asks it in a hidden frame (`prompt=none`): the page
//! answers with a code to finish the sign-in with, or that nobody is signed
//! in, and never shows a form. Only a browser somebody signed in to this app
//! with is asked about ([`remembered`]), so a visitor who never signs in
//! never reaches the sign-in page (decision 0011).

use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use web_sys::wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{HtmlIFrameElement, MessageEvent, Window};

use crate::flow::{self, Ask};
use crate::provider::{AuthError, ProviderConfig};
use crate::silent::{Answer, TIMEOUT, parse_answer};
use crate::web::WebAuthProvider;

/// The `localStorage` key of the note that somebody signed in to this app on
/// this browser. It says only that, never who.
pub const REMEMBERED_KEY: &str = "auth_signed_in_here";

/// Whether somebody signed in to this app on this browser and hasn't signed
/// out of it since.
///
/// An app reads it once, as it starts, and only then calls [`resume`]:
/// whatever must never run beside a sign-in's token stays off for the whole
/// page load when this is true.
#[must_use]
pub fn remembered() -> bool {
    storage().is_some_and(|s| matches!(s.get_item(REMEMBERED_KEY), Ok(Some(_))))
}

/// Notes that somebody signed in here. Without storage the next visit starts
/// signed out, as it always did.
pub(super) fn remember() {
    if let Some(storage) = storage() {
        let _ = storage.set_item(REMEMBERED_KEY, "1");
    }
}

/// Takes the note back, when the person signs out.
pub(super) fn forget() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(REMEMBERED_KEY);
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Signs in whoever is already signed in on the shared sign-in page, without
/// leaving this one. `audience` is the API the access token is for, if any.
///
/// `None` when nobody is, and when anything at all goes wrong: the person
/// asked for nothing, so there is no error to show them, and the Sign in
/// button still works. Call it only when [`remembered`] said so as the app
/// started. The page's policy has to allow the sign-in page in `frame-src`.
pub async fn resume(config: ProviderConfig, audience: Option<&str>) -> Option<WebAuthProvider> {
    match ask(config, audience).await {
        Ok(provider) => provider,
        Err(error) => {
            tracing::warn!("couldn't tell whether anyone is signed in: {error}");
            None
        }
    }
}

async fn ask(
    config: ProviderConfig,
    audience: Option<&str>,
) -> Result<Option<WebAuthProvider>, AuthError> {
    let client = flow::discover(&config).await?;
    let (url, pending) = flow::begin(&client, &Ask::silent(audience));
    let Some(Answer { code, state }) = ask_in_frame(url.as_str(), &client.sign_in_origin()).await?
    else {
        return Ok(None);
    };
    let signed_in = flow::finish(&client, &code, &state, pending).await?;
    Ok(Some(WebAuthProvider::resumed(client, config, signed_in)))
}

/// What the frame's listener and timer leave for the future that waits.
#[derive(Default)]
struct Waiting {
    answer: Option<Result<Option<Answer>, AuthError>>,
    waker: Option<Waker>,
}

impl Waiting {
    fn settle(this: &Rc<RefCell<Self>>, answer: Result<Option<Answer>, AuthError>) {
        let mut waiting = this.borrow_mut();
        waiting.answer.get_or_insert(answer);
        let waker = waiting.waker.take();
        drop(waiting);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// The frame, its listener and its timer, all taken away when dropped.
struct Frame {
    window: Window,
    element: HtmlIFrameElement,
    timer: Option<i32>,
    on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_timeout: Closure<dyn FnMut()>,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.window.remove_event_listener_with_callback(
            "message",
            self.on_message.as_ref().unchecked_ref(),
        );
        if let Some(timer) = self.timer {
            self.window.clear_timeout_with_handle(timer);
        }
        self.element.remove();
    }
}

/// Opens `url` in a hidden frame and waits for its answer, which only that
/// frame, showing a page of `origin`, can give.
async fn ask_in_frame(url: &str, origin: &str) -> Result<Option<Answer>, AuthError> {
    let waiting = Rc::new(RefCell::new(Waiting::default()));
    let frame = open_frame(url, origin, &waiting)
        .map_err(|e| AuthError::BrowserApiError(format!("the sign-in frame: {e:?}")))?;
    let answer = poll_fn(|cx| {
        let mut waiting = waiting.borrow_mut();
        if let Some(answer) = waiting.answer.take() {
            return Poll::Ready(answer);
        }
        waiting.waker = Some(cx.waker().clone());
        Poll::Pending
    })
    .await;
    drop(frame);
    answer
}

fn open_frame(url: &str, origin: &str, waiting: &Rc<RefCell<Waiting>>) -> Result<Frame, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let body = document.body().ok_or("no body")?;
    let element: HtmlIFrameElement = document.create_element("iframe")?.dyn_into()?;
    // `hidden`, since the apps' policies refuse a `style` attribute.
    element.set_attribute("hidden", "")?;
    element.set_attribute("title", "Checking whether you are signed in")?;
    element.set_src(url);

    let on_message = Closure::<dyn FnMut(MessageEvent)>::new({
        let (waiting, element, origin) = (Rc::clone(waiting), element.clone(), origin.to_string());
        move |event: MessageEvent| {
            let ours = element.content_window().map(JsValue::from);
            if event.origin() != origin || event.source().map(JsValue::from) != ours {
                return;
            }
            let data = js_sys::JSON::stringify(&event.data())
                .ok()
                .and_then(|json| json.as_string());
            if let Some(answer) = data.as_deref().and_then(parse_answer) {
                Waiting::settle(&waiting, answer);
            }
        }
    });
    let on_timeout = Closure::<dyn FnMut()>::new({
        let waiting = Rc::clone(waiting);
        move || {
            let late = AuthError::Unreachable("the sign-in frame never answered".to_string());
            Waiting::settle(&waiting, Err(late));
        }
    });
    // From here on, dropping the frame takes everything away again.
    let mut frame = Frame {
        window,
        element,
        timer: None,
        on_message,
        _on_timeout: on_timeout,
    };
    frame
        .window
        .add_event_listener_with_callback("message", frame.on_message.as_ref().unchecked_ref())?;
    let timer = frame
        .window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            frame._on_timeout.as_ref().unchecked_ref(),
            i32::try_from(TIMEOUT.as_millis()).unwrap_or(i32::MAX),
        )?;
    frame.timer = Some(timer);
    body.append_child(&frame.element)?;
    Ok(frame)
}
