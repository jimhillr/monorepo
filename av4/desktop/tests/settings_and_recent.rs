//! What the program remembers between runs, in `AV4.INI`: the last
//! database, the last ten on the File menu, the tick boxes and whether it
//! was closed properly. Checked against `Gs_Save_Last_Used`,
//! `Gs_Get_Last_Used`, `mShowLastUsed`, `Form_Load` and `Ms_Shutdown`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_desktop::app::App;
use av4_desktop::layout::BackupChoice;
use av4_desktop::menus::{Command, Context, FILE, Line};
use av4_desktop::recent;
use av4_desktop::settings::{self, Settings};
use common::{drawn, file, folder, morning, new_database, words};

fn recent_lines(context: &Context) -> Vec<(String, Command)> {
    FILE.lines(context)
        .into_iter()
        .filter_map(|line| match line {
            Line::Entry {
                caption,
                command: command @ Command::OpenRecent(_),
                ..
            } => Some((caption, command)),
            _ => None,
        })
        .collect()
}

#[test]
fn avf_106_the_file_menu_lists_the_last_databases_used() {
    let mut settings = Settings::default();
    recent::remember(&mut settings, r"C:\Data\Oak.AV4DB");
    recent::remember(&mut settings, r"C:\Data\Elm.AV4DB");
    let context = Context {
        recent: recent::list(&settings),
        ..Context::default()
    };
    assert_eq!(
        recent_lines(&context),
        [
            (r"1: C:\Data\Elm.AV4DB".to_owned(), Command::OpenRecent(1)),
            (r"2: C:\Data\Oak.AV4DB".to_owned(), Command::OpenRecent(2)),
        ]
    );
    // The list is hidden while a database is open, as in the original.
    let open = Context {
        database_open: true,
        ..context
    };
    assert_eq!(recent_lines(&open), []);
}

#[test]
fn avf_106_the_list_is_drawn_between_exit_and_import() {
    let mut window = av4_desktop::window::MainWindow::default();
    window.recent = vec![r"C:\Data\Elm & Oak.AV4DB".to_owned()];
    let page = words(&drawn(window, Some(0)));
    assert!(
        page.contains(r"Exit|1: C:\Data\Elm &#38; Oak.AV4DB|Import Product Database")
            || page.contains(r"Exit|1: C:\Data\Elm &amp; Oak.AV4DB|Import Product Database"),
        "{page}"
    );
}

#[test]
fn avf_106_a_database_used_again_moves_to_the_top() {
    let mut settings = Settings::default();
    for name in ["Oak", "Elm", "Ash"] {
        recent::remember(&mut settings, &format!(r"C:\Data\{name}.AV4DB"));
    }
    // Upper and lower case do not make it a different file.
    recent::remember(&mut settings, r"c:\data\OAK.av4db");
    assert_eq!(
        recent::list(&settings),
        [
            r"c:\data\OAK.av4db",
            r"C:\Data\Ash.AV4DB",
            r"C:\Data\Elm.AV4DB"
        ]
    );
}

#[test]
fn avf_106_the_list_stops_at_ten() {
    let mut settings = Settings::default();
    for number in 1..=12 {
        recent::remember(&mut settings, &format!("Db{number}.AV4DB"));
    }
    let list = recent::list(&settings);
    assert_eq!(list.len(), 10);
    assert_eq!(list[0], "Db12.AV4DB");
    assert_eq!(list[9], "Db3.AV4DB");
}

#[test]
fn avf_106_a_name_saved_as_empty_shows_as_its_number_only() {
    let settings = Settings::parse("[Locations]\r\nLast1=\r\nLast2=Oak.AV4DB\r\n");
    let context = Context {
        recent: recent::list(&settings),
        ..Context::default()
    };
    let captions: Vec<String> = recent_lines(&context)
        .into_iter()
        .map(|(caption, _)| caption)
        .collect();
    assert_eq!(captions, ["1: ", "2: Oak.AV4DB"]);
}

#[test]
fn avf_106_closing_a_database_puts_it_on_the_list() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    assert!(app.window.recent.is_empty());
    app.close_database();
    assert_eq!(app.window.recent, [database.display().to_string()]);
}

#[test]
fn avf_108_the_program_reopens_the_database_it_closed_with() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);

    let mut first = App::load(Some(settings.clone()));
    assert_eq!(
        first.start(true),
        [
            "No Database has been Opened.\r\n\r\nWhen the AV4 Main Menu appears, please use the File Menu to:\r\n\r\nOpen an Existing Database.\r\nCreate a New Database.\r\nSelect a previously created database from the list at the bottom of the File Menu (if present)."
        ]
    );
    first.open_database(&database).unwrap();
    first.shut_down(morning());

    let mut second = App::load(Some(settings));
    assert_eq!(second.not_closed_properly_question(), None);
    assert_eq!(second.start(true), Vec::<String>::new());
    assert_eq!(second.database_path().unwrap(), database);
    assert_eq!(
        second.window.status,
        format!(
            "{} has been opened sucessfully.",
            database.display().to_string().to_uppercase()
        )
    );
}

#[test]
fn avf_108_a_last_database_that_is_gone_is_said_so() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);
    let mut first = App::load(Some(settings.clone()));
    first.open_database(&database).unwrap();
    first.shut_down(morning());
    std::fs::remove_file(&database).unwrap();

    let mut second = App::load(Some(settings));
    let messages = second.start(true);
    assert_eq!(
        messages[0],
        format!(
            "{}\r\nNot Found.\r\nPlease use File/Open to open an existing database.",
            database.display()
        )
    );
    assert!(messages[1].starts_with("No Database has been Opened."));
    assert!(!second.is_open());
}

#[test]
fn avf_108_the_backup_choice_and_the_tick_box_are_remembered() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let mut first = App::load(Some(settings.clone()));
    assert_eq!(first.window.backup, BackupChoice::None);
    assert!(!first.window.compact_on_exit);
    first.set_backup(BackupChoice::Manual);
    first.set_compact_on_exit(true);
    first.shut_down(morning());

    let mut second = App::load(Some(settings.clone()));
    assert_eq!(second.window.backup, BackupChoice::Manual);
    assert!(second.window.compact_on_exit);
    // The tick box and one of the three choices are drawn chosen.
    assert_eq!(
        drawn(second.window.clone(), None)
            .matches("checked")
            .count(),
        2
    );
    second.set_backup(BackupChoice::Auto);
    second.set_compact_on_exit(false);
    second.shut_down(morning());

    let third = App::load(Some(settings.clone()));
    assert_eq!(third.window.backup, BackupChoice::Auto);
    assert!(!third.window.compact_on_exit);

    // The file keeps the original's sections and keys.
    let text = std::fs::read_to_string(&settings).unwrap();
    assert!(
        text.contains(
            "[AV4_MAIN]\r\nOptBackupAuto=True\r\nOptBackupManual=False\r\nOptBackupNone=False\r\nCompress=0\r\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("[ProgramStatus]\r\nLastStatus=Ended-OK\r\n"),
        "{text}"
    );
}

#[test]
fn avf_108_a_start_after_a_crash_asks_before_reopening() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);
    let mut first = App::load(Some(settings.clone()));
    first.open_database(&database).unwrap();
    first.shut_down(morning());

    // Started, then never closed properly.
    let mut crashed = App::load(Some(settings.clone()));
    crashed.start(true);
    drop(crashed);

    let mut next = App::load(Some(settings.clone()));
    let question = next.not_closed_properly_question().unwrap();
    assert!(
        question.starts_with("The previous execution of AV4 did not terminate normally.  \r\n")
    );
    assert!(question.ends_with(&format!(
        "Do you wish to open your current database: {}.\r\n\r\n",
        database.display()
    )));

    // Answering No starts with no database open.
    let messages = next.start(false);
    assert!(messages[0].starts_with("No Database has been Opened."));
    assert!(!next.is_open());
}

#[test]
fn avf_108_the_file_windows_remember_their_folders() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);
    let backups = folder.path().join("Backups");
    std::fs::create_dir(&backups).unwrap();

    let mut app = App::load(Some(settings.clone()));
    app.open_database(&database).unwrap();
    app.backup(&backups.join("MapleStreet_Backup.AV4DB"), morning())
        .unwrap();
    app.shut_down(morning());

    let again = App::load(Some(settings));
    assert_eq!(
        again
            .folder(av4_desktop::app::Folder::OpenDatabase)
            .unwrap(),
        folder.path()
    );
    assert_eq!(
        again.folder(av4_desktop::app::Folder::Backup).unwrap(),
        backups
    );
}

#[test]
fn avf_108_settings_read_the_way_windows_read_them() {
    let settings = Settings::parse(
        "; a note\r\n[Locations]\r\nLastDBName=C:\\Data\\Oak.AV4DB\r\nLast1=C:\\Data\\Oak.AV4DB\r\n\r\n[av4_main]\r\nCOMPRESS=1\r\nnot a setting\r\n",
    );
    assert_eq!(
        recent::last_database(&settings).unwrap(),
        r"C:\Data\Oak.AV4DB"
    );
    assert_eq!(recent::list(&settings), [r"C:\Data\Oak.AV4DB"]);
    assert!(
        settings.ticked("Compress"),
        "names ignore upper and lower case"
    );
    assert!(!settings.ticked("Other"));
    assert_eq!(Settings::parse(&settings.text()), settings);
    assert_eq!(
        settings::file_in(std::path::Path::new("Roaming")),
        std::path::Path::new("Roaming")
            .join("SierraSoftLtd")
            .join("AV4")
            .join("AV4.INI")
    );
}
