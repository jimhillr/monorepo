//! A plan: the numbered steps one run plays, the same for both
//! programs.
//!
//! A plan is made once from a seed ([`generate`]) and written as a file
//! of one JSON step a line. Both programs are then played from that
//! file, never from the seed, so what was pressed and typed is the same
//! by construction and can be read by a person.
//!
//! Steps are of two sorts. **Data steps** say what a representative
//! does in their own terms (add this customer, enter this order); the
//! driver turns each into the keys for that screen. **Click steps** name
//! a window and a caption from [`crate::screens`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::made_up::{self, Customer, Line, Product};
use crate::rng::Rng;
use crate::screens::{self, SCREENS};

/// The plan format. A results folder made with another number is not
/// compared.
pub const FORMAT: u32 = 1;

/// The most customers alive at once. The demo runs in evaluation mode,
/// which (in the 5.8.30 source) stops new customers after ten.
pub const MOST_CUSTOMERS: usize = 10;

/// How a message box is answered when one comes up during a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// Yes or OK.
    Agree,
    /// No or Cancel.
    Refuse,
}

/// What one step does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Action {
    /// Start the program on a new, empty database.
    Begin {
        /// The seed the plan was made from.
        seed: u64,
        /// [`FORMAT`].
        format: u32,
    },
    /// Open a window from the main window.
    Open {
        /// The window's name in [`crate::screens`].
        screen: String,
    },
    /// Close the window opened last, back to the main window.
    Close {
        /// The window's name.
        screen: String,
    },
    /// Press a button, tab, tick box or menu entry.
    Press {
        /// The window it is on.
        screen: String,
        /// Its caption, with `&` and `####` as the original has them.
        caption: String,
        /// The answer to any message box that follows.
        answer: Answer,
    },
    /// Add a customer.
    AddCustomer {
        /// The plan's own name for the customer, used by later steps.
        key: u32,
        /// What is typed.
        customer: Customer,
    },
    /// Change a customer's details.
    ChangeCustomer {
        /// Which customer.
        key: u32,
        /// What is typed over the old details.
        customer: Customer,
    },
    /// Delete a customer, with their orders and payments.
    DeleteCustomer {
        /// Which customer.
        key: u32,
    },
    /// Add a product to the current campaign's catalog.
    AddProduct {
        /// What is typed.
        product: Product,
    },
    /// Change a product's price.
    ChangeProduct {
        /// The catalog number.
        number: String,
        /// The new price, in cents.
        price: i64,
    },
    /// Delete a product from the catalog.
    DeleteProduct {
        /// The catalog number.
        number: String,
    },
    /// Enter an order for a customer in the current campaign.
    EnterOrder {
        /// The plan's own name for the order.
        key: u32,
        /// Which customer.
        customer: u32,
        /// The lines, in the order typed.
        lines: Vec<Line>,
    },
    /// Open an order again and add a line.
    ChangeOrder {
        /// Which order.
        key: u32,
        /// The line added.
        line: Line,
    },
    /// Delete an order.
    DeleteOrder {
        /// Which order.
        key: u32,
    },
    /// Take a payment from a customer.
    TakePayment {
        /// Which customer.
        customer: u32,
        /// The amount, in cents. It can be more than is owed.
        amount: i64,
    },
    /// Add an item to the inventory.
    AddStock {
        /// The catalog number.
        number: String,
        /// How many are in stock.
        quantity: i64,
        /// What each cost, in cents.
        price: i64,
    },
    /// Delete an inventory item.
    DeleteStock {
        /// The catalog number.
        number: String,
    },
    /// Enter an expense for the current campaign.
    AddExpense {
        /// What it was for.
        description: String,
        /// The amount, in cents.
        amount: i64,
    },
    /// Set a tax rate on the Options window.
    SetTax {
        /// Tax 1 or tax 2.
        which: u8,
        /// The rate, in hundredths of a percent.
        rate: u32,
    },
    /// Write down what every open window shows and take a picture.
    Look,
    /// Close the database, keep a copy of its file, and open it again.
    Export {
        /// The stage number, from 1.
        stage: u32,
    },
    /// Leave the program the way a person would.
    End,
}

/// One numbered step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// The step's number, from 1.
    pub n: u32,
    /// What it does.
    #[serde(flatten)]
    pub action: Action,
}

/// How big a plan to make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Rounds; each ends with a copy of the database.
    pub rounds: u32,
    /// Data steps in each round, at most.
    pub data_steps: u32,
    /// Times every pressable target is pressed in each window visit.
    pub presses: u32,
}

impl Size {
    /// A few minutes: enough to see the suite work end to end.
    pub const SMOKE: Self = Self {
        rounds: 2,
        data_steps: 12,
        presses: 1,
    };
    /// The real run: about ten hours on one program, if a step takes
    /// two seconds. It is made to be far more than a nightly check
    /// would hold: it runs once or twice. [`Size::for_hours`] makes one
    /// for another length or another speed.
    pub const FULL: Self = Self::for_steps(18_000);

    /// Steps in one full-shaped round, near enough: its data steps,
    /// its two window visits and its database copy.
    const STEPS_A_ROUND: u32 = 190;
    /// Steps outside the rounds: the start, and the last visit to
    /// every window.
    const STEPS_OUTSIDE_ROUNDS: u32 = 260;
    /// The longest plan made: a week at two seconds a step.
    pub const MOST_STEPS: u32 = 300_000;

    /// A plan of about `steps` steps, in rounds shaped like the real
    /// run's. More steps are more rounds, so the database keeps
    /// growing and gets a copy every round.
    #[must_use]
    pub const fn for_steps(steps: u32) -> Self {
        let steps = if steps > Self::MOST_STEPS {
            Self::MOST_STEPS
        } else {
            steps
        };
        let rounds = steps.saturating_sub(Self::STEPS_OUTSIDE_ROUNDS) / Self::STEPS_A_ROUND;
        Self {
            rounds: if rounds == 0 { 1 } else { rounds },
            data_steps: 60,
            presses: 3,
        }
    }

    /// A plan that takes about `hours` on one program when a step takes
    /// `seconds_a_step`. A run writes down what a step really took
    /// (`seconds_a_step` in `run.json`), so a short first run says what
    /// number to give here.
    #[must_use]
    pub fn for_hours(hours: f64, seconds_a_step: f64) -> Self {
        let steps = hours * 3600.0 / seconds_a_step.max(0.1);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to a whole number of steps between 0 and the most a plan holds"
        )]
        Self::for_steps(steps.clamp(0.0, f64::from(Self::MOST_STEPS)) as u32)
    }
}

/// What exists in the database as the plan goes, so a later step only
/// names things an earlier step made.
#[derive(Default)]
struct World {
    customers: Vec<u32>,
    products: Vec<String>,
    orders: Vec<(u32, u32)>,
    stock: Vec<String>,
    next_key: u32,
    next_product: u32,
}

impl World {
    const fn key(&mut self) -> u32 {
        self.next_key += 1;
        self.next_key
    }
}

/// Makes the plan for `seed`.
#[must_use]
pub fn generate(seed: u64, size: Size) -> Vec<Step> {
    let mut rng = Rng::new(seed);
    let mut world = World::default();
    let mut actions = vec![
        Action::Begin {
            seed,
            format: FORMAT,
        },
        Action::Look,
    ];

    for round in 1..=size.rounds {
        // Something to sell and someone to sell it to, before anything
        // else in the first round.
        if round == 1 {
            for _ in 0..3 {
                actions.push(add_product(&mut rng, &mut world));
            }
            actions.push(add_customer(&mut rng, &mut world));
        }
        let steps = rng.between(u64::from(size.data_steps / 2), u64::from(size.data_steps));
        for _ in 0..steps {
            actions.push(data_step(&mut rng, &mut world));
            if rng.chance(1, 4) {
                actions.push(Action::Look);
            }
        }
        // Two windows a round, each pressed all over.
        for _ in 0..2 {
            if let Some(screen) = rng.pick(SCREENS) {
                visit(&mut rng, screen, size.presses, &mut actions);
            }
        }
        actions.push(Action::Export { stage: round });
    }

    // Whatever the rounds' draws missed: every window is visited once
    // more, so no pressable target goes unpressed.
    for screen in SCREENS {
        visit(&mut rng, screen, 1, &mut actions);
    }
    actions.push(Action::Export {
        stage: size.rounds + 1,
    });
    actions.push(Action::End);

    actions
        .into_iter()
        .zip(1..)
        .map(|(action, n)| Step { n, action })
        .collect()
}

/// Opens a window, presses everything pressable on it `presses` times
/// in a random order with a look after each, and closes it.
fn visit(rng: &mut Rng, screen: &screens::Screen, presses: u32, actions: &mut Vec<Action>) {
    let name = screen.name.to_owned();
    let is_main = screen.opened_by.is_empty();
    if !is_main {
        actions.push(Action::Open {
            screen: name.clone(),
        });
        actions.push(Action::Look);
    }
    let mut targets: Vec<&screens::Target> = Vec::new();
    for _ in 0..presses {
        targets.extend(screen.pressed());
    }
    rng.shuffle(&mut targets);
    for target in targets {
        actions.push(Action::Press {
            screen: name.clone(),
            caption: target.caption.to_owned(),
            answer: if rng.chance(1, 2) {
                Answer::Agree
            } else {
                Answer::Refuse
            },
        });
        actions.push(Action::Look);
    }
    if !is_main {
        actions.push(Action::Close { screen: name });
    }
}

fn add_customer(rng: &mut Rng, world: &mut World) -> Action {
    let key = world.key();
    world.customers.push(key);
    Action::AddCustomer {
        key,
        customer: made_up::customer(rng),
    }
}

fn add_product(rng: &mut Rng, world: &mut World) -> Action {
    world.next_product += 1;
    let product = made_up::product(rng, world.next_product);
    world.products.push(product.number.clone());
    Action::AddProduct { product }
}

/// Takes a random item out of `items`.
fn take<T>(rng: &mut Rng, items: &mut Vec<T>) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let at = usize::try_from(rng.below(items.len() as u64)).ok()?;
    Some(items.swap_remove(at))
}

/// One data step that makes sense for what exists. Creates are likelier
/// than changes, and changes likelier than deletes, so the database
/// grows as the plan goes.
fn data_step(rng: &mut Rng, world: &mut World) -> Action {
    loop {
        let action = match rng.below(100) {
            0..=9 if world.customers.len() < MOST_CUSTOMERS => Some(add_customer(rng, world)),
            10..=16 => rng
                .pick(&world.customers)
                .copied()
                .map(|key| Action::ChangeCustomer {
                    key,
                    customer: made_up::customer(rng),
                }),
            17..=19 if world.customers.len() > 2 => take(rng, &mut world.customers).map(|key| {
                world.orders.retain(|(_, customer)| *customer != key);
                Action::DeleteCustomer { key }
            }),
            20..=29 => Some(add_product(rng, world)),
            30..=34 => rng
                .pick(&world.products)
                .cloned()
                .map(|number| Action::ChangeProduct {
                    number,
                    price: made_up::price(rng),
                }),
            35..=36 if world.products.len() > 3 => {
                take(rng, &mut world.products).map(|number| Action::DeleteProduct { number })
            }
            37..=61 => rng.pick(&world.customers).copied().map(|customer| {
                let key = world.key();
                world.orders.push((key, customer));
                let count = rng.between(1, 8);
                let lines = (0..count)
                    .map(|_| made_up::line(rng, &world.products))
                    .collect();
                Action::EnterOrder {
                    key,
                    customer,
                    lines,
                }
            }),
            62..=69 => rng
                .pick(&world.orders)
                .copied()
                .map(|(key, _)| Action::ChangeOrder {
                    key,
                    line: made_up::line(rng, &world.products),
                }),
            70..=73 => take(rng, &mut world.orders).map(|(key, _)| Action::DeleteOrder { key }),
            74..=85 => rng
                .pick(&world.customers)
                .copied()
                .map(|customer| Action::TakePayment {
                    customer,
                    amount: made_up::price(rng),
                }),
            86..=90 => rng.pick(&world.products).cloned().map(|number| {
                if !world.stock.contains(&number) {
                    world.stock.push(number.clone());
                }
                Action::AddStock {
                    number,
                    quantity: i64::try_from(rng.between(1, 24)).unwrap_or(1),
                    price: made_up::price(rng),
                }
            }),
            91 => take(rng, &mut world.stock).map(|number| Action::DeleteStock { number }),
            92..=95 => Some(Action::AddExpense {
                description: made_up::text(rng, 50),
                amount: made_up::price(rng),
            }),
            96..=97 => Some(Action::SetTax {
                which: if rng.chance(1, 2) { 1 } else { 2 },
                rate: u32::try_from(rng.between(0, 1_250)).unwrap_or(0),
            }),
            _ => Some(Action::Press {
                screen: "Main".to_owned(),
                caption: if rng.chance(3, 4) {
                    "&Next ####"
                } else {
                    "&Previous ####"
                }
                .to_owned(),
                answer: Answer::Agree,
            }),
        };
        if let Some(action) = action {
            return action;
        }
    }
}

/// How often each pressable target is pressed in `plan`, by window and
/// caption. A target the plan never presses is there with zero.
#[must_use]
pub fn coverage(plan: &[Step]) -> BTreeMap<(String, String), u32> {
    let mut counts: BTreeMap<(String, String), u32> = SCREENS
        .iter()
        .flat_map(|screen| {
            screen
                .pressed()
                .map(|target| ((screen.name.to_owned(), target.caption.to_owned()), 0))
        })
        .collect();
    for step in plan {
        if let Action::Press {
            screen, caption, ..
        } = &step.action
        {
            *counts.entry((screen.clone(), caption.clone())).or_default() += 1;
        }
    }
    counts
}

/// The plan as the text of its file: one JSON step a line.
///
/// # Errors
///
/// Fails only if a step cannot be written as JSON, which the step types
/// rule out.
pub fn to_text(plan: &[Step]) -> Result<String, serde_json::Error> {
    let mut text = String::new();
    for step in plan {
        text.push_str(&serde_json::to_string(step)?);
        text.push('\n');
    }
    Ok(text)
}

/// Reads a plan from the text of its file.
///
/// # Errors
///
/// Fails when a line is not a step.
pub fn from_text(text: &str) -> Result<Vec<Step>, serde_json::Error> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str)
        .collect()
}

/// Whether a step changes what the database holds, so that later steps
/// may depend on it.
const fn builds_the_database(action: &Action) -> bool {
    !matches!(
        action,
        Action::Begin { .. }
            | Action::Open { .. }
            | Action::Close { .. }
            | Action::Press { .. }
            | Action::Look
            | Action::Export { .. }
            | Action::End
    )
}

/// A much shorter plan that should still show what went wrong at step
/// `at`: the first cut of shrinking a difference.
///
/// It keeps every data step up to `at` (they made the database what it
/// was), every change of campaign, and the one window visit `at` is in,
/// and drops every other visit, look and database copy. It ends with a
/// look, a database copy and the program's exit. Steps are numbered
/// again from 1, so the short plan has its own fingerprint and both
/// programs must be played from it again.
#[must_use]
pub fn shrink(plan: &[Step], at: u32) -> Vec<Step> {
    let mut kept: Vec<Action> = Vec::new();
    // The visit being read: the steps since its `Open`, and whether
    // step `at` is among them.
    let mut visit: Option<(Vec<Action>, bool)> = None;
    for step in plan.iter().filter(|step| step.n <= at) {
        let here = step.n == at;
        match (&step.action, visit.as_mut()) {
            (Action::Open { .. }, _) => visit = Some((vec![step.action.clone()], here)),
            (Action::Close { .. }, Some((steps, wanted))) => {
                steps.push(step.action.clone());
                if *wanted || here {
                    kept.append(steps);
                }
                visit = None;
            }
            (_, Some((steps, wanted))) => {
                steps.push(step.action.clone());
                *wanted |= here;
            }
            (Action::Begin { .. }, None) => kept.push(step.action.clone()),
            (Action::Press { caption, .. }, None) => {
                if here || caption == "&Next ####" || caption == "&Previous ####" {
                    kept.push(step.action.clone());
                }
            }
            (action, None) => {
                if here || builds_the_database(action) {
                    kept.push(action.clone());
                }
            }
        }
    }
    // Step `at` was inside a visit the cut ended before its `Close`.
    if let Some((mut steps, true)) = visit {
        if let Some(Action::Open { screen }) = steps.first().cloned() {
            steps.push(Action::Close { screen });
        }
        kept.append(&mut steps);
    }
    if !matches!(kept.last(), Some(Action::Export { .. })) {
        kept.push(Action::Look);
        kept.push(Action::Export { stage: 1 });
    }
    kept.push(Action::End);
    kept.into_iter()
        .zip(1..)
        .map(|(action, n)| Step { n, action })
        .collect()
}
