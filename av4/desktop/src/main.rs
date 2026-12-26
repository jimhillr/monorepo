//! AV4, the program: opens the main window and wires its buttons, menus
//! and keys to the rules in the library. File windows and message boxes
//! are the system's own, as the original's were.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use av4_desktop::app::{App, Folder};
use av4_desktop::keys::{self, AltKey, Control};
use av4_desktop::layout::{self, BackupChoice, Screen};
use av4_desktop::menus::Command;
use av4_desktop::ui::{MENU_BAR_HEIGHT, MainWindowView, STYLESHEET};
use av4_desktop::window::{self, MESSAGE_TITLE, PROGRAM};
use av4_desktop::{VERSION, disk, files, settings};
use chrono::{Local, NaiveDateTime};
use dioxus::desktop::{Config, LogicalSize, WindowBuilder, WindowEvent, tao::event::Event};
use dioxus::prelude::*;
use rfd::{AsyncFileDialog, AsyncMessageDialog, MessageButtons, MessageDialogResult};

fn main() {
    let (width, height) = layout::CLIENT.pixels();
    let size = LogicalSize::new(f64::from(width), f64::from(height + MENU_BAR_HEIGHT));
    // The original would not shrink below its designed size divided by 1.3.
    let smallest = LogicalSize::new(size.width / 1.3, size.height / 1.3);
    let window = WindowBuilder::new()
        .with_title(PROGRAM)
        .with_inner_size(size)
        .with_min_inner_size(smallest);
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_disable_context_menu(true)
        .with_background_color((0xd4, 0xd0, 0xc8, 0xff))
        .with_custom_head(format!("<style>{STYLESHEET}</style>"));
    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(Root);
}

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

#[component]
fn Root() -> Element {
    let mut app =
        use_signal(|| App::load(disk::settings_folder().map(|folder| settings::file_in(&folder))));
    let mut clock = use_signal(now);
    let mut open_menu = use_signal(|| None::<usize>);
    let mut mounted = use_signal(HashMap::<Control, Rc<MountedData>>::new);
    let mut focused = use_signal(|| None::<Control>);

    use_future(move || start(app));
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            clock.set(now());
        }
    });
    use_effect(move || {
        dioxus::desktop::window().set_title(&app.read().window.title(VERSION));
    });
    // Closing the window by its own button is Exit, as in the original.
    dioxus::desktop::use_wry_event_handler(move |event, _| {
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            app.write().shut_down(now());
        }
    });

    let on_key = move |event: KeyboardEvent| {
        let letter = match event.key() {
            Key::Character(text) => text.chars().next(),
            _ => None,
        };
        if event.modifiers().alt() {
            let Some(letter) = letter else { return };
            event.prevent_default();
            let target = keys::alt_key(letter, &app.read().window, focused());
            match target {
                AltKey::Menu(menu) => open_menu.set(Some(menu)),
                AltKey::Press(control) => press(control, app),
                AltKey::Focus(control) => {
                    if let Some(element) = mounted.read().get(&control).cloned() {
                        spawn(async move {
                            // A control that cannot take the keyboard stays as it is.
                            let _ = element.set_focus(true).await;
                        });
                    }
                }
                AltKey::Nothing => {}
            }
        } else if let Some(menu) = open_menu() {
            if event.key() == Key::Escape {
                open_menu.set(None);
            } else if let Some(letter) = letter {
                let command = keys::menu_key(letter, menu, &app.read().window.menu_context());
                if let Some(command) = command {
                    open_menu.set(None);
                    spawn(run(command, app));
                }
            }
        } else if event.key() == Key::Escape {
            // Exit is the form's Cancel button.
            press(Control::Screen(Screen::Exit), app);
        } else if event.key() == Key::F1 {
            spawn(run(Command::Help, app));
        }
    };

    rsx! {
        MainWindowView {
            window: app.read().window.clone(),
            clock: app.read().window.clock_lines(clock()),
            open_menu: open_menu(),
            on_menu: move |menu| open_menu.set(menu),
            on_command: move |command| {
                spawn(run(command, app));
            },
            on_press: move |control| press(control, app),
            on_your_name: move |()| {
                spawn(tell(your_name_message()));
            },
            on_link: move |address: &'static str| {
                spawn(tell(format!("{address} is not opened from this version of {PROGRAM} yet.")));
            },
            on_key,
            on_mounted: move |(control, element)| {
                mounted.write().insert(control, element);
            },
            on_focus: move |control| focused.set(Some(control)),
        }
    }
}

/// What the program does when it starts: asks about a start after a
/// crash, reopens the last database, and says what the original said.
async fn start(mut app: Signal<App>) {
    let question = app.read().not_closed_properly_question();
    let reopen = match question {
        Some(question) => ask(question, MESSAGE_TITLE).await,
        None => true,
    };
    let messages = app.write().start(reopen);
    for message in messages {
        tell(message).await;
    }
}

/// A button was pressed or a tick box clicked.
fn press(control: Control, mut app: Signal<App>) {
    match control {
        Control::NextCampaign | Control::PreviousCampaign => {
            let stepped = app.write().step_campaign(control == Control::NextCampaign);
            if let Err(error) = stepped {
                spawn(tell(error.to_string()));
            }
        }
        Control::Backup(choice) => app.write().set_backup(choice),
        Control::CompactOnExit => {
            let ticked = !app.read().window.compact_on_exit;
            app.write().set_compact_on_exit(ticked);
        }
        Control::Screen(Screen::Exit) => {
            spawn(exit(app));
        }
        Control::Screen(screen) => {
            spawn(tell(not_yet(&screen.name())));
        }
    }
}

/// A menu entry was chosen.
async fn run(command: Command, mut app: Signal<App>) {
    match command {
        Command::NewDatabase => new_database(app).await,
        Command::OpenDatabase => {
            let folder = app.read().folder(Folder::OpenDatabase);
            let title = format!("Open Existing {PROGRAM} Database");
            if let Some(path) = pick(&title, folder, false).await {
                open_database(app, &path).await;
            }
        }
        Command::OpenRecent(number) => {
            let path = app
                .read()
                .window
                .recent
                .get(usize::from(number.saturating_sub(1)))
                .cloned();
            if let Some(path) = path {
                open_database(app, Path::new(&path)).await;
            }
        }
        Command::CloseDatabase => app.write().close_database(),
        Command::BackupDatabase => backup(app).await,
        Command::RestoreBackup => restore(app).await,
        Command::Exit => exit(app).await,
        Command::RepairDatabase => tell(not_yet("Repair Database")).await,
        Command::CompactDatabase => tell(not_yet("Compact Database")).await,
        Command::ImportProductDatabase => tell(not_yet("Import Product Database")).await,
        Command::PrintScreen => tell(not_yet("Print Screen")).await,
        Command::ResetScreenSize | Command::ResetAllScreenSizes => {
            tell(not_yet("Reset Screen Size")).await;
        }
        Command::ResetGrids => tell(not_yet("Reset All Grids")).await,
        Command::Help => tell(not_yet("Help")).await,
        Command::About => tell(not_yet("About")).await,
        Command::OrderThisSoftware => tell(not_yet("Order This Software")).await,
        Command::EnterRegistrationCode => tell(not_yet("Enter Registration Code")).await,
        // Left out of the port; never on the menu.
        Command::Upload | Command::Download => {}
    }
    // After any File menu command the original warned about the sample
    // database.
    let file_menu = matches!(
        command,
        Command::NewDatabase
            | Command::OpenDatabase
            | Command::OpenRecent(_)
            | Command::BackupDatabase
            | Command::ImportProductDatabase
    );
    let warning = app.read().sample_database_warning();
    if let (true, Some(warning)) = (file_menu, warning) {
        tell(warning).await;
    }
}

async fn new_database(mut app: Signal<App>) {
    let folder = app.read().folder(Folder::OpenDatabase);
    let title = format!("Create New {PROGRAM} Database");
    let Some(path) = save_as(&title, folder, files::NEW_DATABASE_NAME).await else {
        return;
    };
    if let Err(error) = files::check_name(&path) {
        tell(error.to_string()).await;
        return;
    }
    if files::is_on_desktop(&path) && !ask(window::DESKTOP_QUESTION.to_owned(), MESSAGE_TITLE).await
    {
        return;
    }
    let made = app.write().new_database(&path, now());
    if let Err(error) = made {
        tell(error.to_string()).await;
    }
}

async fn open_database(mut app: Signal<App>, path: &Path) {
    let opened = app.write().open_database(path);
    if let Err(error) = opened {
        tell(error.to_string()).await;
        return;
    }
    let product_file = app.read().looks_like_product_file();
    if product_file
        && !ask(
            window::PRODUCT_FILE_QUESTION.to_owned(),
            window::PRODUCT_FILE_TITLE,
        )
        .await
    {
        app.write().close_database();
    }
}

async fn backup(mut app: Signal<App>) {
    let Some(database) = app.read().database_path() else {
        return;
    };
    let folder = app.read().folder(Folder::Backup);
    let title = format!("Create {PROGRAM} Backup Database");
    let Some(to) = save_as(&title, folder, &files::backup_file_name(&database)).await else {
        return;
    };
    let done = app.write().backup(&to, now());
    match done {
        Ok(done) => tell(done.message()).await,
        Err(error) => tell(error.to_string()).await,
    }
}

async fn restore(mut app: Signal<App>) {
    let folder = app.read().folder(Folder::RestoreFrom);
    let title = format!("Select {PROGRAM} Backup Database To RESTORE FROM.");
    let Some(from) = pick(&title, folder, true).await else {
        return;
    };
    let folder = app.read().folder(Folder::RestoreTo);
    let title = format!("Enter NEW {PROGRAM} Database Name To Create.");
    let Some(to) = save_as(&title, folder, "").await else {
        return;
    };
    if !ask(files::restore_question(&from, &to), MESSAGE_TITLE).await {
        return;
    }
    let restored = app.write().restore(&from, &to);
    match restored {
        Ok(()) => {
            tell(window::restore_complete_message()).await;
            exit(app).await;
        }
        Err(error) => tell(error.to_string()).await,
    }
}

async fn exit(mut app: Signal<App>) {
    // With "Backup Options" on Manual the Backup window comes up first.
    let manual = app.read().window.backup == BackupChoice::Manual;
    if manual && app.read().is_open() {
        backup(app).await;
    }
    let problems = app.write().shut_down(now());
    for problem in problems {
        tell(problem).await;
    }
    dioxus::desktop::window().close();
}

/// A message box with OK, under the original's title.
async fn tell(text: String) {
    AsyncMessageDialog::new()
        .set_title(MESSAGE_TITLE)
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show()
        .await;
}

/// A message box with Yes and No. Only Yes is yes.
async fn ask(text: String, title: &str) -> bool {
    AsyncMessageDialog::new()
        .set_title(title)
        .set_description(text)
        .set_buttons(MessageButtons::YesNo)
        .show()
        .await
        == MessageDialogResult::Yes
}

fn file_window(title: &str, folder: Option<PathBuf>, with_archives: bool) -> AsyncFileDialog {
    let kinds: &[&str] = if with_archives {
        &[files::EXTENSION, "MDB", files::ARCHIVE_EXTENSION]
    } else {
        &[files::EXTENSION, "MDB"]
    };
    let window = AsyncFileDialog::new()
        .set_title(title)
        .add_filter("Av4 Database", kinds)
        .add_filter("All Files", &["*"]);
    match folder {
        Some(folder) => window.set_directory(folder),
        None => window,
    }
}

/// The system's Open window.
async fn pick(title: &str, folder: Option<PathBuf>, with_archives: bool) -> Option<PathBuf> {
    file_window(title, folder, with_archives)
        .pick_file()
        .await
        .map(|file| file.path().to_owned())
}

/// The system's Save As window, which asks before a file is replaced.
async fn save_as(title: &str, folder: Option<PathBuf>, name: &str) -> Option<PathBuf> {
    let file = file_window(title, folder, false)
        .set_file_name(name)
        .save_file()
        .await?;
    let path = file.path().to_owned();
    // The original added the database ending when none was typed.
    Some(if path.extension().is_none() {
        path.with_extension(files::EXTENSION)
    } else {
        path
    })
}

/// What a part of the program that is not ported yet says for now.
fn not_yet(name: &str) -> String {
    format!("{name} is not in this version of {PROGRAM} yet.")
}

/// What the "<== Your Name ?" button says.
fn your_name_message() -> String {
    format!(
        "If this is your name, then Thank You for registering this program.\r\n\r\nIf this is not your name, then this copy of {PROGRAM} may not be registered for legal use.\r\n\r\nPlease go to www.SierraSoftLtd.com to purchase an Authentic registration code.\r\n\r\nUse of unregistered copies of this software reduce the resources required to improve and support the product."
    )
}
