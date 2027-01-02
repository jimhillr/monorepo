//! What the original set in Options as layouts went by
//! (`Gs_Set_Defaults_Options` in `Av4_Load.bas`).

use crate::Answers;
use crate::report::Note;
use crate::table::Table;
use crate::value::Value;

/// Applies each step the database's old layout had not had yet, and
/// adds what the original told the person.
pub fn defaults(options: &mut Table, before: i64, answers: &Answers, notes: &mut Vec<Note>) {
    let text = |text: &str| Value::Text(text.to_owned());
    if before < 3 {
        options.set_where_null("Options Last Campaign Number Of Year", &Value::Int(30));
        notes.push(Note::SetLastCampaignOfYear);
    }
    if before < 4 {
        print_options(options, answers);
    }
    if before < 5 {
        options.set_where_null("Options Use Baseline Price", &text("N"));
    }
    if before < 7 {
        options.set_where_null("Options Print Invoice Show Delivery Info", &text("N"));
    }
    if before < 8 {
        options.set_where_null("Options Print Invoice Show Savings", &text("N"));
    }
    if before < 9 {
        options.set_where_null("Options Paper Type", &text("U"));
    }
    if before < 13 {
        options.set_all("Options Baseline Price Update Flag", &text("N"));
    }
    if before < 18 {
        for number in 1..=9 {
            options.set_all(
                &format!("Options Points Title{number}"),
                &text(&format!("Points {number}")),
            );
        }
        for column in [
            "Options Rep State",
            "Options Rep Zip",
            "Options Rep Country",
        ] {
            options.set_all(column, &text(""));
        }
    }
}

/// Layout 4 moved the order print choices out of a settings file and
/// into Options, and added the email texts.
fn print_options(options: &mut Table, answers: &Answers) {
    let text = |text: &str| Value::Text(text.to_owned());
    let yes_no = |yes: bool| text(if yes { "Y" } else { "N" });
    let print = &answers.print_options;
    let set = [
        (
            "Options Print Invoice Show Customer Number",
            yes_no(print.customer_number),
        ),
        (
            "Options Print Invoice Show Reporting Area",
            yes_no(print.reporting_area),
        ),
        (
            "Options Print Invoice Use Second Address",
            yes_no(print.second_address),
        ),
        ("Options Print Invoice Show Helper Name", text("N")),
        (
            "Options Print Invoice Show Brochure Count",
            yes_no(print.brochure_count),
        ),
        ("Options Print Invoice Top Margin", text(&print.top_margin)),
        (
            "Options Print Invoice Bottom Margin",
            text(&print.bottom_margin),
        ),
    ];
    for (column, value) in &set {
        options.set_where_null(column, value);
    }
    options.set_all("Options Order Entry Dash", &text("N"));
    options.set_all("Options Print Invoice Show Item Count", &text("Y"));
    options.set_all(
        "Options Email Subject",
        &text("Customize Your Default Subject at Main Menu/Options"),
    );
    options.set_all(
        "Options Email Body",
        &text("Customize Your Default Message Body at Main Menu/Options"),
    );
}
