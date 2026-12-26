//! A driver with no program behind it.
//!
//! It keeps a tiny pretend AV4 (which window is open, the campaign
//! number, a customers table in a real SQLite file) and answers each
//! step the way a program would: windows with words on them, a message
//! box before a delete, a database file at each export. The suite's own
//! tests run on it, and `av4-parity rehearse` makes a results folder
//! with it so the folder's shape can be seen without Windows.
//!
//! It can be told to get something wrong ([`Fault`]), which is how the
//! tests show that the comparer catches it.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::driver::{Driver, MessageBox, Seen, Trouble, Window};
use crate::plan::{Action, Answer, Step};
use crate::screens;

/// A mistake the pretend program makes on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// None: it behaves.
    None,
    /// Deleting a customer leaves the row in the database.
    KeepsDeletedCustomers,
    /// The delete question is worded differently.
    AsksDifferently,
}

/// The pretend program.
pub struct Rehearsal {
    version: String,
    fault: Fault,
    database: PathBuf,
    connection: Option<Connection>,
    open: Option<String>,
    campaign: u32,
    status: String,
}

impl Rehearsal {
    /// A pretend program that calls itself `version` and keeps its
    /// database at `database`.
    #[must_use]
    pub fn new(version: &str, database: &Path, fault: Fault) -> Self {
        Self {
            version: version.to_owned(),
            fault,
            database: database.to_path_buf(),
            connection: None,
            open: None,
            campaign: 1,
            status: String::new(),
        }
    }

    fn title(&self) -> String {
        format!(
            "AV4  (Campaign {} For 2026) - Version {}",
            self.campaign, self.version
        )
    }

    fn windows(&self) -> Vec<Window> {
        let main = Window {
            title: self.title(),
            texts: vec!["Main Menu".to_owned(), self.status.clone()],
        };
        match &self.open {
            Some(name) => vec![
                Window {
                    title: name.clone(),
                    texts: Vec::new(),
                },
                main,
            ],
            None => vec![main],
        }
    }

    fn connect(&mut self) -> Result<&Connection, Trouble> {
        if self.connection.is_none() {
            let connection = Connection::open(&self.database).map_err(stopped)?;
            connection
                .execute_batch(
                    "CREATE TABLE IF NOT EXISTS customers (key INTEGER PRIMARY KEY, last_name TEXT, discount INTEGER);",
                )
                .map_err(stopped)?;
            self.connection = Some(connection);
        }
        self.connection
            .as_ref()
            .ok_or_else(|| Trouble::Stopped("no database".to_owned()))
    }

    fn press(&mut self, screen: &str, caption: &str) -> Result<(), Trouble> {
        let known = screens::screen(screen)
            .is_some_and(|known| known.targets.iter().any(|target| target.caption == caption));
        if !known {
            return Err(Trouble::CouldNot(format!(
                "{screen} has nothing captioned {caption}"
            )));
        }
        match caption {
            "&Next ####" => self.campaign = (self.campaign + 1).min(30),
            "&Previous ####" => self.campaign = self.campaign.saturating_sub(1).max(1),
            _ => {}
        }
        self.status = format!("Pressed {caption}");
        Ok(())
    }
}

fn stopped(error: rusqlite::Error) -> Trouble {
    Trouble::Stopped(error.to_string())
}

impl Driver for Rehearsal {
    fn program(&self) -> String {
        format!("rehearsal {}", self.version)
    }

    fn perform(&mut self, step: &Step) -> Result<Seen, Trouble> {
        let mut seen = Seen::default();
        match &step.action {
            Action::Open { screen } => self.open = Some(screen.clone()),
            Action::Close { .. } => self.open = None,
            Action::Press {
                screen, caption, ..
            } => self.press(screen, caption)?,
            Action::AddCustomer { key, customer } | Action::ChangeCustomer { key, customer } => {
                self.connect()?
                    .execute(
                        "INSERT OR REPLACE INTO customers (key, last_name, discount) VALUES (?1, ?2, ?3)",
                        (key, &customer.last, customer.discount),
                    )
                    .map_err(stopped)?;
            }
            Action::DeleteCustomer { key } => {
                seen.boxes.push(MessageBox {
                    title: "Customer Management System".to_owned(),
                    text: if self.fault == Fault::AsksDifferently {
                        "Remove this customer?".to_owned()
                    } else {
                        "Delete this customer and all of their orders?".to_owned()
                    },
                    pressed: "Yes".to_owned(),
                });
                if self.fault != Fault::KeepsDeletedCustomers {
                    self.connect()?
                        .execute("DELETE FROM customers WHERE key = ?1", [key])
                        .map_err(stopped)?;
                }
            }
            Action::Export { .. } => {
                self.connect()?;
                // Closed before it is copied, as the real program's file
                // must be.
                self.connection = None;
                seen.database = Some(self.database.clone());
            }
            Action::Begin { .. } | Action::Look | Action::End => {}
            // The pretend program has no orders, products, stock or
            // expenses. It says so the same way every time.
            _ => {
                return Err(Trouble::CouldNot(
                    "the rehearsal has no such screen".to_owned(),
                ));
            }
        }
        if let Action::Press {
            answer: Answer::Refuse,
            caption,
            ..
        } = &step.action
            && caption.contains("Backup")
        {
            seen.boxes.push(MessageBox {
                title: "Customer Management System".to_owned(),
                text: "Backup Database".to_owned(),
                pressed: "Cancel".to_owned(),
            });
        }
        seen.windows = self.windows();
        Ok(seen)
    }
}
