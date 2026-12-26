//! The suite end to end on the rehearsal driver: a plan is made, played
//! twice, and compared.

use std::path::Path;

use av4_parity::compare::compare;
use av4_parity::plan::{self, Action, MOST_CUSTOMERS, Size, Step};
use av4_parity::rehearsal::{Fault, Rehearsal};
use av4_parity::run;

fn play(steps: &[Step], folder: &Path, version: &str, fault: Fault) -> run::Run {
    let mut driver = Rehearsal::new(version, &folder.join("scratch.av4db"), fault);
    run::play(steps, &mut driver, &folder.join("results")).unwrap()
}

#[test]
fn the_same_seed_makes_the_same_plan() {
    assert_eq!(
        plan::generate(42, Size::SMOKE),
        plan::generate(42, Size::SMOKE)
    );
    assert_ne!(
        plan::generate(42, Size::SMOKE),
        plan::generate(43, Size::SMOKE)
    );
}

#[test]
fn a_plan_survives_its_file() {
    let steps = plan::generate(7, Size::SMOKE);
    let text = plan::to_text(&steps).unwrap();
    assert_eq!(plan::from_text(&text).unwrap(), steps);
    assert!(text.lines().next().unwrap().contains("\"do\":\"begin\""));
}

#[test]
fn every_pressable_target_is_pressed() {
    let steps = plan::generate(1, Size::SMOKE);
    let unpressed: Vec<_> = plan::coverage(&steps)
        .into_iter()
        .filter(|(_, count)| *count == 0)
        .collect();
    assert!(unpressed.is_empty(), "never pressed: {unpressed:?}");
}

#[test]
fn the_full_plan_presses_everything_many_times_and_is_big() {
    let steps = plan::generate(1, Size::FULL);
    assert!(steps.len() > 5_000, "{} steps", steps.len());
    assert!(plan::coverage(&steps).values().all(|&count| count >= 4));
}

#[test]
fn a_plan_never_has_more_customers_than_the_demo_allows() {
    for seed in 0..20 {
        let mut alive = 0_usize;
        for step in plan::generate(seed, Size::FULL) {
            match step.action {
                Action::AddCustomer { .. } => alive += 1,
                Action::DeleteCustomer { .. } => alive -= 1,
                _ => {}
            }
            assert!(alive <= MOST_CUSTOMERS, "seed {seed} step {}", step.n);
        }
    }
}

#[test]
fn later_steps_only_name_what_earlier_steps_made() {
    let mut customers = Vec::new();
    let mut orders = Vec::new();
    for step in plan::generate(9, Size::FULL) {
        match step.action {
            Action::AddCustomer { key, .. } => customers.push(key),
            Action::ChangeCustomer { key, .. } => assert!(customers.contains(&key)),
            Action::DeleteCustomer { key } => {
                assert!(customers.contains(&key));
                customers.retain(|&known| known != key);
            }
            Action::EnterOrder {
                key,
                customer,
                ref lines,
            } => {
                assert!(customers.contains(&customer));
                assert!(!lines.is_empty());
                orders.push(key);
            }
            Action::ChangeOrder { key, .. } => assert!(orders.contains(&key)),
            Action::TakePayment { customer, .. } => assert!(customers.contains(&customer)),
            _ => {}
        }
    }
}

#[test]
fn a_plan_begins_ends_and_keeps_a_database_copy_every_round() {
    let steps = plan::generate(3, Size::SMOKE);
    assert!(matches!(
        steps.first().unwrap().action,
        Action::Begin { seed: 3, .. }
    ));
    assert_eq!(steps.last().unwrap().action, Action::End);
    let stages: Vec<u32> = steps
        .iter()
        .filter_map(|step| match step.action {
            Action::Export { stage } => Some(stage),
            _ => None,
        })
        .collect();
    assert_eq!(stages, vec![1, 2, 3]);
    assert!(steps.iter().zip(1..).all(|(step, n)| step.n == n));
}

#[test]
fn two_runs_of_a_program_that_behaves_do_not_differ_but_for_the_version() {
    let steps = plan::generate(42, Size::SMOKE);
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let run = play(&steps, old.path(), "5.12.8", Fault::None);
    play(&steps, new.path(), "6.0.0", Fault::None);
    assert_eq!(run.played, steps.len());
    assert!(run.stopped.is_none());

    let comparison = compare(&old.path().join("results"), &new.path().join("results")).unwrap();
    assert!(comparison.same(), "{}", comparison.report());
    assert_eq!(comparison.steps, steps.len());
    assert_eq!(comparison.stages, 3);
    assert!(comparison.report().contains("Nothing differs."));
}

/// A plan with a delete in it, whatever the seed's draws.
fn plan_with_a_delete() -> Vec<Step> {
    (0..200)
        .map(|seed| plan::generate(seed, Size::SMOKE))
        .find(|steps| {
            steps
                .iter()
                .any(|step| matches!(step.action, Action::DeleteCustomer { .. }))
        })
        .unwrap()
}

#[test]
fn a_row_one_program_keeps_and_the_other_deletes_is_reported() {
    let steps = plan_with_a_delete();
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    play(&steps, old.path(), "5.12.8", Fault::None);
    play(&steps, new.path(), "6.0.0", Fault::KeepsDeletedCustomers);

    let comparison = compare(&old.path().join("results"), &new.path().join("results")).unwrap();
    assert!(!comparison.same());
    let rows = comparison
        .differences
        .iter()
        .find(|difference| difference.what == "number of rows")
        .unwrap();
    assert!(rows.place.contains("table customers"), "{}", rows.place);
    assert!(
        comparison
            .differences
            .iter()
            .any(|difference| difference.what == "a row")
    );
    assert!(
        comparison
            .differences
            .iter()
            .all(|difference| difference.place.starts_with("stage"))
    );
}

#[test]
fn a_message_box_worded_differently_is_reported_at_its_step() {
    let steps = plan_with_a_delete();
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    play(&steps, old.path(), "5.12.8", Fault::None);
    play(&steps, new.path(), "6.0.0", Fault::AsksDifferently);

    let comparison = compare(&old.path().join("results"), &new.path().join("results")).unwrap();
    let delete = steps
        .iter()
        .find(|step| matches!(step.action, Action::DeleteCustomer { .. }))
        .unwrap();
    let first = comparison.differences.first().unwrap();
    assert_eq!(first.what, "message boxes");
    assert_eq!(first.place, format!("step {}", delete.n));
    assert!(first.second.contains("Remove this customer?"));
}

#[test]
fn runs_of_different_plans_are_not_compared() {
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    play(
        &plan::generate(1, Size::SMOKE),
        old.path(),
        "5.12.8",
        Fault::None,
    );
    play(
        &plan::generate(2, Size::SMOKE),
        new.path(),
        "6.0.0",
        Fault::None,
    );
    let error = compare(&old.path().join("results"), &new.path().join("results")).unwrap_err();
    assert!(error.to_string().contains("did not play the same plan"));
}

#[test]
fn a_step_that_could_not_be_done_is_written_down_and_the_run_goes_on() {
    let steps = plan::generate(42, Size::SMOKE);
    let folder = tempfile::tempdir().unwrap();
    let run = play(&steps, folder.path(), "6.0.0", Fault::None);
    // The rehearsal has no order screen, and the plan enters orders.
    assert!(run.could_not > 0);
    assert_eq!(run.played, steps.len());
    let (_, log) = run::read(&folder.path().join("results")).unwrap();
    assert_eq!(log.len(), steps.len());
}

#[test]
fn a_file_that_is_no_database_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("not.av4db");
    std::fs::write(&path, b"made-up bytes that are no database").unwrap();
    assert!(matches!(
        av4_parity::dump::read(&path),
        Err(av4_parity::dump::Error::NotADatabase)
    ));
}

#[test]
fn a_seeds_plan_does_not_change_unnoticed() {
    // Results recorded from the original are only good for the exact
    // plan that was played. If this fails, the generator or the list of
    // screens changed: every recorded run must be made again, so change
    // the fingerprint here only on purpose.
    let text = plan::to_text(&plan::generate(1, Size::SMOKE)).unwrap();
    assert_eq!(run::fingerprint(&text), "3844327a5d2e9a87");
}

#[test]
fn a_shrunk_plan_is_much_shorter_and_still_shows_the_difference() {
    let steps = plan::generate(1, Size::FULL);
    let delete = steps
        .iter()
        .rfind(|step| matches!(step.action, Action::DeleteCustomer { .. }))
        .unwrap();
    let short = plan::shrink(&steps, delete.n);
    assert!(
        short.len() * 2 < usize::try_from(delete.n).unwrap(),
        "{} steps from {}",
        short.len(),
        delete.n
    );
    assert!(matches!(
        short.first().unwrap().action,
        Action::Begin { .. }
    ));
    assert_eq!(short.last().unwrap().action, Action::End);
    assert!(short.iter().zip(1..).all(|(step, n)| step.n == n));

    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    play(&short, old.path(), "5.12.8", Fault::None);
    play(&short, new.path(), "6.0.0", Fault::KeepsDeletedCustomers);
    let comparison = compare(&old.path().join("results"), &new.path().join("results")).unwrap();
    assert!(
        comparison
            .differences
            .iter()
            .any(|difference| difference.what == "number of rows")
    );
}

#[test]
fn a_shrunk_plan_keeps_the_window_visit_the_step_was_in_and_no_other() {
    let steps = plan::generate(1, Size::FULL);
    // A press on a window other than the main one, well into the plan.
    let press = steps
        .iter()
        .filter(|step| matches!(&step.action, Action::Press { screen, .. } if screen != "Main"))
        .nth(200)
        .unwrap();
    let Action::Press { screen: wanted, .. } = &press.action else {
        unreachable!()
    };
    let short = plan::shrink(&steps, press.n);
    let opens: Vec<&String> = short
        .iter()
        .filter_map(|step| match &step.action {
            Action::Open { screen } => Some(screen),
            _ => None,
        })
        .collect();
    assert_eq!(opens, vec![wanted]);
    assert!(short.contains_action(&press.action));
    let closes = short
        .iter()
        .filter(|step| matches!(step.action, Action::Close { .. }))
        .count();
    assert_eq!(closes, 1);
}

trait ContainsAction {
    fn contains_action(&self, action: &Action) -> bool;
}

impl ContainsAction for Vec<Step> {
    fn contains_action(&self, action: &Action) -> bool {
        self.iter().any(|step| &step.action == action)
    }
}

/// A driver that cannot do anything and says what came up in its place.
struct Refuses;

impl av4_parity::driver::Driver for Refuses {
    fn program(&self) -> String {
        "refuses".to_owned()
    }

    fn perform(
        &mut self,
        _: &Step,
    ) -> Result<av4_parity::driver::Seen, av4_parity::driver::Trouble> {
        Ok(av4_parity::driver::Seen {
            boxes: vec![av4_parity::driver::MessageBox {
                title: "Customer Management System".to_owned(),
                text: "Not in the evaluation copy.".to_owned(),
                pressed: "OK".to_owned(),
            }],
            could_not: Some("the window did not open".to_owned()),
            ..Default::default()
        })
    }
}

#[test]
fn what_came_up_in_place_of_a_step_is_kept_with_it() {
    let steps = plan::generate(1, Size::SMOKE);
    let folder = tempfile::tempdir().unwrap();
    let done = run::play(&steps, &mut Refuses, folder.path()).unwrap();
    assert_eq!(done.could_not, steps.len());
    let (_, log) = run::read(folder.path()).unwrap();
    let first = log.first().unwrap();
    assert!(
        matches!(&first.outcome, run::Outcome::CouldNot { why } if why == "the window did not open")
    );
    assert_eq!(first.boxes[0].text, "Not in the evaluation copy.");
}

#[test]
fn a_plan_sized_for_ten_hours_is_about_ten_hours_of_steps() {
    // At two seconds a step, ten hours is 18,000 steps.
    let steps = plan::generate(1, Size::for_hours(10.0, 2.0)).len();
    assert!((16_500..=19_500).contains(&steps), "{steps} steps");
    assert_eq!(Size::for_hours(10.0, 2.0), Size::FULL);
    // A faster program gets more steps for the same hours.
    let faster = plan::generate(1, Size::for_hours(10.0, 1.0)).len();
    assert!((33_000..=39_000).contains(&faster), "{faster} steps");
}

#[test]
fn a_longer_plan_is_more_rounds_each_with_its_database_copy() {
    let (short, long) = (Size::for_steps(5_000), Size::for_steps(50_000));
    assert!(long.rounds > short.rounds * 9);
    assert_eq!(Size::for_steps(0).rounds, 1);
    assert_eq!(Size::for_steps(u32::MAX), Size::for_steps(Size::MOST_STEPS));
}

#[test]
fn a_run_says_how_long_a_step_took() {
    let steps = plan::generate(1, Size::SMOKE);
    let folder = tempfile::tempdir().unwrap();
    let done = play(&steps, folder.path(), "6.0.0", Fault::None);
    assert!(done.seconds_a_step >= 0.0);
    let (read, _) = run::read(&folder.path().join("results")).unwrap();
    assert_eq!(read, done);
}
