//! What the page does on a tablet and nowhere else: saving, choosing a file
//! and hearing what the app was opened with (`../run.js`). Stand-ins play
//! `../../../android/MainActivity.kt` and the iPad's screens in the real
//! window, so most of it is checked without an emulator or a simulator;
//! `../../../tests/android_tablet` and `../../../tests/ipad` have the rest.

use super::*;
use crate::native::chosen_files::use_chosen_files;
use crate::native::links::Window;

/// Saves what it is asked to unless its name has "no" in it, and was opened
/// with one address before the page asked.
const TABLET: &str = "window.wrote = []; \
    window.opened = 'first'; \
    window.BlueEelAndroid = { \
      save: (name, type, data) => { window.wrote.push([name, type, atob(data)]); \
        setTimeout(() => window.blueEelSaved(!name.includes('no')), 20); }, \
      returned: () => { const address = window.opened; window.opened = null; return address; }, \
    }; return null;";

#[test]
fn the_page_saves_and_chooses_as_a_tablet_does() {
    if Command::new("xvfb-run").arg("--help").output().is_err() {
        assert!(std::env::var_os("CI").is_none(), "CI needs xvfb-run");
        return;
    }
    let home = std::env::temp_dir().join(format!("blue-eel-tablet-{}", std::process::id()));
    let _alone = one_window();
    let run = Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1024x768x24"])
        .arg(std::env::current_exe().expect("this test program"))
        .args(["--exact", "native::window_test::tablet::in_the_window"])
        .args(["--ignored", "--nocapture"])
        .env("HOME", &home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .output()
        .expect("xvfb-run");
    let _ = std::fs::remove_dir_all(&home);
    let said = String::from_utf8_lossy(&run.stdout);
    let error = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success() && said.contains(WORKED),
        "{said}\n{error}"
    );
}

#[test]
#[ignore = "the_page_saves_and_chooses_as_a_tablet_does starts it on its own display"]
fn in_the_window() {
    launch(Tablet);
}

/// A field for files, which says what Blue Eel's pages would read.
#[component]
fn Tablet() -> Element {
    use_hook(|| provide_context(Window(document())));
    use_chosen_files();
    let mut read = use_signal(String::new);
    use_page(|page| async move { use_it(&page).await });
    rsx! {
        input {
            r#type: "file",
            multiple: true,
            onchange: move |event| async move {
                let mut words = String::new();
                for file in event.files() {
                    let size = file.size();
                    let start = file.read_string().await.unwrap_or_default();
                    let start: String = start.chars().take(9).collect();
                    words += &format!("{} {size} {start}; ", file.name());
                }
                read.set(words);
            },
        }
        p { "{read}" }
    }
}

async fn use_it(page: &Page) -> Result<(), String> {
    page.until("return !!window.blueEelOnChosen;").await?;
    page.run::<()>(TABLET).await?;

    let saved: Vec<String> = page
        .run(
            "const run = (...step) => window.blueEelRun(dioxus, [['device', ...step]]); \
             return [await run('file.saveBase64', ['a.zip', btoa('PK'), 'application/zip']), \
             await run('file.saveText', ['b.txt', 'bé', 'text/plain;charset=utf-8', false]), \
             await run('file.saveText', ['no.json', '{}', 'application/json', true])];",
        )
        .await?;
    if saved != ["saved", "saved", ""] {
        return Err(format!("saving answered {saved:?}"));
    }
    let wrote: Vec<(String, String, String)> = page.run("return window.wrote;").await?;
    let stamped = wrote.get(2).is_some_and(|(name, ..)| {
        let time = name
            .strip_prefix("no-")
            .and_then(|n| n.strip_suffix(".json"));
        time.is_some_and(|time| time.parse::<u64>().is_ok())
    });
    let file = |name: &str, kind: &str, data: &str| (name.into(), kind.into(), data.into());
    if wrote[..2]
        != [
            file("a.zip", "application/zip", "PK"),
            // UTF-8, as bytes.
            file("b.txt", "text/plain", "b\u{c3}\u{a9}"),
        ]
        || !stamped
    {
        return Err(format!("it saved {wrote:?}"));
    }

    // The press is the web view's own: Dioxus doesn't stop it.
    let let_through: bool = page
        .run(
            "return document.querySelector('input').dispatchEvent(\
             new MouseEvent('click', { bubbles: true, cancelable: true }));",
        )
        .await?;
    if !let_through {
        return Err("Dioxus took the press on the field for files".to_owned());
    }
    // Android may say 1601 for a time it doesn't know.
    let choose = "const chosen = new DataTransfer(); \
         for (const [name, text] of files) chosen.items.add( \
         new File([text], name, { lastModified: -11644473600000 })); \
         const field = document.querySelector('input'); field.files = chosen.files; \
         for (const kind of ['input', 'change']) \
         field.dispatchEvent(new Event(kind, { bubbles: true })); return null;";
    page.run::<()>(&format!(
        "const files = [['signed.pdf', '%PDF-1.7'], ['signed.pdf', 'x'.repeat(3e6)]]; {choose}"
    ))
    .await?;
    page.wait_for("signed.pdf 8 %PDF-1.7; signed.pdf 2000000 xxxxxxxxx;")
        .await?;
    // Again, as when the first one was refused.
    page.run::<()>(&format!("const files = [['b.png', 'png']]; {choose}"))
        .await?;
    page.wait_for("b.png 3 png;").await?;

    let heard: Vec<(String, bool)> = page
        .run(
            "const heard = []; window.blueEelReturned(); \
             window.blueEelOnReturn((back) => heard.push(back)); \
             window.opened = 'second'; window.blueEelReturned(); window.blueEelReturned(); \
             return heard;",
        )
        .await?;
    if heard != [("first".to_owned(), true), ("second".to_owned(), false)] {
        return Err(format!("the page heard {heard:?}"));
    }
    as_an_ipad_does(page).await
}

/// The same page, with the iPad's ways to save and to choose in place of
/// Android's.
async fn as_an_ipad_does(page: &Page) -> Result<(), String> {
    let file = std::env::temp_dir().join(format!("blue-eel-ipad-{}.pdf", std::process::id()));
    std::fs::write(&file, "%PDF-1.7").map_err(|e| e.to_string())?;
    let path = serde_json::json!(file);
    let saved: (Vec<String>, Vec<(String, String)>) = page
        .run(
            "const wrote = []; \
             window.blueEelOnSave(async ([name, data]) => { \
               wrote.push([name, atob(data)]); return !name.includes('no'); }); \
             const run = (...step) => window.blueEelRun(dioxus, [['device', ...step]]); \
             const said = [await run('file.saveBase64', ['a.zip', btoa('PK'), 'application/zip']), \
             await run('file.saveText', ['no.txt', 'b', 'text/plain', false])]; \
             return [said, wrote];",
        )
        .await?;
    let wrote = [("a.zip", "PK"), ("no.txt", "b")].map(|(n, d)| (n.to_owned(), d.to_owned()));
    if saved.0 != ["saved", ""] || saved.1 != wrote {
        return Err(format!("an iPad saved {saved:?}"));
    }

    let (let_through, asked): (bool, (Vec<String>, bool)) = page
        .run(&format!(
            "let asked; window.blueEelOnChoose(async (field) => {{ \
               asked = field; return [{{ path: {path}, size: 8 }}]; }}); \
             const field = document.querySelector('input'); \
             field.accept = '.pdf,application/pdf, image/png'; \
             const through = field.dispatchEvent(\
             new MouseEvent('click', {{ bubbles: true, cancelable: true }})); \
             return [through, asked];"
        ))
        .await?;
    if let_through || asked.0 != ["application/pdf", "image/png"] || !asked.1 {
        return Err(format!(
            "an iPad was asked {asked:?}, its own menu: {let_through}"
        ));
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let read = page.wait_for(&format!("{name} 8 %PDF-1.7;")).await;
    let _ = std::fs::remove_file(&file);
    read
}
