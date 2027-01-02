//! A made-up AV4 database at any layout from 2 to 18: a few invented
//! customers, orders, payments and products, with the columns that
//! layout had.

use av4_import::columns::{TABLES, TableMap};
use av4_import::value::Kind;

use super::jet_file::{self, DATE, DOUBLE, JetTable, LONG, MEMO, MONEY, TEXT};
use super::rows::{Cell, cents, text};

/// The layout each later column arrived in. A column not listed was
/// there from the start. The v5.8.30 source gives these up to layout 13.
/// After it, each is the layout whose upgrade step fills the column
/// (docs/legacy/layout-18.md).
const ADDED: &[(i64, &str)] = &[
    (3, "Options Last Campaign Number Of Year"),
    (4, "Options Print Invoice Show Customer Number"),
    (4, "Options Print Invoice Show Reporting Area"),
    (4, "Options Print Invoice Use Second Address"),
    (4, "Options Print Invoice Show Helper Name"),
    (4, "Options Print Invoice Show Brochure Count"),
    (4, "Options Print Invoice Top Margin"),
    (4, "Options Print Invoice Bottom Margin"),
    (4, "Options Order Entry Dash"),
    (4, "Options Print Invoice Show Item Count"),
    (4, "Options Email Subject"),
    (4, "Options Email Body"),
    (4, "Orders Entered Date"),
    (4, "Orders Modified Date"),
    (4, "Products Baseline Update"),
    (5, "Options Use Baseline Price"),
    (6, "Customers Label Flag 2"),
    (6, "Customers Country 1"),
    (6, "Customers Country 2"),
    (6, "Orders Reg Price"),
    (6, "Products Reg Price"),
    (7, "Customers Delivery Pickup Message"),
    (7, "Options Print Invoice Show Delivery Info"),
    (8, "Options Print Invoice Show Savings"),
    (8, "Orders Savings Message"),
    (9, "Options Paper Type"),
    (10, "Customers Business Helper Invoice Detail"),
    (11, "Customers Business Helper Use Discounted Total"),
    (12, "Orders Discount Applied"),
    (13, "Customers Delivered"),
    (14, "Options Baseline Price Update Flag"),
    (14, "Orders Delivered"),
    (16, "Orders Notes"),
    (16, "Orders Special Price"),
    (16, "Products Notes"),
    (16, "Products Special Price"),
    (17, "Customers Gender"),
    (17, "Customers Language"),
    (18, "Customers Picture URL"),
    (18, "Orders BO Message Original"),
    (18, "Options Points Title1"),
    (18, "Options Points Title2"),
    (18, "Options Points Title3"),
    (18, "Options Points Title4"),
    (18, "Options Points Title5"),
    (18, "Options Points Title6"),
    (18, "Options Points Title7"),
    (18, "Options Points Title8"),
    (18, "Options Points Title9"),
    (18, "Options Rep State"),
    (18, "Options Rep Zip"),
    (18, "Options Rep Country"),
];

/// The made-up card values. They look like nothing real.
pub const CARD_VALUES: [&str; 3] = ["MADE-UP-CARD-NUMBER", "MADE-UP-DATE", "MADE-UP-CARD-NAME"];

/// The customers with orders, and the campaigns of 2006 they ordered
/// in.
pub const CUSTOMERS: [i32; 3] = [1, 2, 3];
pub const CAMPAIGNS: [i32; 2] = [4, 5];

/// The grand total of a customer's order in a campaign, in cents.
pub fn grand_total(customer: i32, campaign: i32) -> i64 {
    1000 + i64::from(customer) * 111 + i64::from(campaign)
}

/// What the customer paid towards that order, in cents (payments are
/// kept as negative amounts).
pub fn payment(customer: i32) -> i64 {
    -(500 + i64::from(customer))
}

/// A made-up database.
pub struct MadeUp {
    pub layout: i64,
    pub tables: Vec<JetTable>,
}

impl MadeUp {
    /// A database at a layout, with its invented rows.
    pub fn at(layout: i64) -> Self {
        let mut tables: Vec<JetTable> = TABLES
            .iter()
            .filter(|map| match map.legacy {
                "HelperPercents" => layout >= 9,
                "Inventory" => layout >= 16,
                "Translations" => layout >= 17,
                "ExeHistory" => layout >= 18,
                _ => true,
            })
            .map(|map| table(map, layout))
            .collect();
        let mut version = JetTable::new("Database_Version", &[("DBVersion Number", LONG)]);
        version.push(vec![Cell::Long(i32::try_from(layout).unwrap())]);
        tables.push(version);
        // A report's scratch table, which the import does not want.
        let mut scratch = JetTable::new("Report_Scratch", &[("Anything", TEXT)]);
        scratch.push(vec![text("left behind by a report")]);
        tables.push(scratch);
        let mut database = Self { layout, tables };
        database.fill();
        database
    }

    /// The database as the bytes of its file.
    pub fn bytes(&self) -> Vec<u8> {
        jet_file::build(&self.tables)
    }

    /// One of its tables.
    pub fn table(&mut self, name: &str) -> &mut JetTable {
        self.tables
            .iter_mut()
            .find(|table| table.name == name)
            .unwrap()
    }

    /// Adds a row, given only the values that matter. A column the
    /// layout does not have yet is left out.
    pub fn add(&mut self, table: &str, values: &[(&str, Cell)]) {
        let table = self.table(table);
        let mut cells = vec![Cell::Null; table.columns.len()];
        for (name, value) in values {
            if let Some(index) = table.columns.iter().position(|(known, _)| known == name) {
                cells[index] = value.clone();
            }
        }
        table.push(cells);
    }

    /// States another layout number, or none.
    pub fn state_layout(&mut self, layout: Option<i32>) {
        let version = self.table("Database_Version");
        version.rows.clear();
        if let Some(layout) = layout {
            version.push(vec![Cell::Long(layout)]);
        }
    }

    fn fill(&mut self) {
        self.add(
            "Options",
            &[
                ("Options Rep Name", text("Made Up Representative")),
                ("Options Current Campaign Year", Cell::Long(2006)),
                ("Options Current Campaign Number", Cell::Long(5)),
            ],
        );
        for code in ["A", "B"] {
            self.add("Earnings", &[("Earnings Type Code", text(code))]);
        }
        for number in 1..=4 {
            let is_helper = number == 2;
            let has_card = number == 1 || number == 3;
            let card = |value: &str| if has_card { text(value) } else { Cell::Null };
            self.add(
                "Customers",
                &[
                    ("Customers Number", Cell::Long(number)),
                    ("Customers First Name", text("Invented")),
                    ("Customers Last Name", text(&format!("Person {number}"))),
                    (
                        "Customers Business Helper Flag",
                        text(if is_helper { "Y" } else { "N" }),
                    ),
                    (
                        "Customers Business Helper Percent",
                        cents(if is_helper { 1000 } else { 0 }),
                    ),
                    ("Customers CC Number", card(CARD_VALUES[0])),
                    ("Customers CC Date", card(CARD_VALUES[1])),
                    ("Customers CC Name", card(CARD_VALUES[2])),
                ],
            );
        }
        let mut index = 100;
        for customer in CUSTOMERS {
            for campaign in CAMPAIGNS {
                self.order(customer, campaign, &mut index);
            }
        }
        self.products();
        self.add(
            "Totals",
            &[
                ("Totals Campaign Year", Cell::Long(2006)),
                ("Totals Campaign Number", Cell::Long(5)),
                ("Totals Due", cents(100)),
            ],
        );
        self.add(
            "Notes",
            &[
                ("Notes Customer Number", Cell::Long(1)),
                ("Notes Detail", text("An invented note.")),
            ],
        );
        self.add(
            "Mileage",
            &[
                ("Mileage Start Reading", Cell::Double(100.5)),
                ("Mileage End Reading", Cell::Double(112.0)),
                ("Mileage Trip Total", Cell::Double(11.5)),
            ],
        );
        self.add(
            "Expenses",
            &[
                ("Expenses Campaign Year", Cell::Long(2006)),
                ("Expenses Campaign Number", Cell::Long(5)),
                ("Expenses Counter", Cell::Long(1)),
            ],
        );
        self.add(
            "Comments",
            &[
                ("Comments Customer Number", Cell::Long(1)),
                ("Comments Campaign Year", Cell::Long(2006)),
                ("Comments Campaign Number", Cell::Long(5)),
            ],
        );
        self.add(
            "Dates",
            &[
                ("Dates ID", Cell::Long(1)),
                ("Dates Date", Cell::Date(39_000.0)),
            ],
        );
        if self.layout < 13 {
            // Before layout 13 the Payments table was not in use. The
            // upgrade emptied it.
            self.add("Payments", &[("Payments Customer Number", Cell::Long(99))]);
        }
    }

    /// One order: an item, its grand total, and a payment. Before
    /// layout 13 the payment and the balance were rows of the order.
    fn order(&mut self, customer: i32, campaign: i32, index: &mut i32) {
        let total = grand_total(customer, campaign);
        let paid = payment(customer);
        let mut sequence = 0;
        let mut row = |database: &mut Self, values: &[(&str, Cell)]| {
            sequence += 1;
            *index += 1;
            let mut all = vec![
                ("Orders Index", Cell::Long(*index)),
                ("Orders Customer Number", Cell::Long(customer)),
                ("Orders Campaign Year", Cell::Long(2006)),
                ("Orders Campaign Number", Cell::Long(campaign)),
                ("Orders Order Number", Cell::Long(1)),
                ("Orders Sequence Number", Cell::Long(sequence)),
            ];
            all.extend_from_slice(values);
            database.add("Orders", &all);
        };
        row(
            self,
            &[
                ("Orders Product", text("Invented lipstick")),
                ("Orders Quanity", Cell::Long(2)),
                ("Orders Unit Price", cents(499)),
                ("Orders Reg Price", cents(599)),
                ("Orders Unit Total", cents(998)),
                ("Orders Entered Date", Cell::Date(39_000.25)),
                ("Orders Modified Date", Cell::Date(39_001.5)),
            ],
        );
        row(
            self,
            &[
                ("Orders Internal Flag", text("TOTAL")),
                ("Orders Unit Total", cents(total)),
            ],
        );
        let banked = customer % 2;
        if self.layout < 13 {
            row(
                self,
                &[
                    ("Orders Internal Flag", text("PAYMENT")),
                    ("Orders Payment Amount", cents(paid)),
                    ("Orders Payment Banked", Cell::Long(banked)),
                    ("Orders Payment Type", text("Check")),
                    ("Orders Payment Check Number", text("1001")),
                    ("Orders Payment Date", Cell::Date(39_002.0)),
                ],
            );
            row(
                self,
                &[
                    ("Orders Internal Flag", text("BALANCE")),
                    ("Orders Unit Total", cents(total + paid)),
                ],
            );
        } else {
            self.add(
                "Payments",
                &[
                    ("Payments Customer Number", Cell::Long(customer)),
                    ("Payments Campaign Year", Cell::Long(2006)),
                    ("Payments Campaign Number", Cell::Long(campaign)),
                    ("Payments Order Number", Cell::Long(1)),
                    ("Payments Sequence", Cell::Long(1)),
                    ("Payments Amount", cents(paid)),
                    (
                        "Payments Deposited",
                        text(if banked == 1 { "Y" } else { "N" }),
                    ),
                    ("Payments Type", text("Check")),
                    ("Payments Check Number", text("1001")),
                    ("Payments Date", Cell::Date(39_002.0)),
                ],
            );
        }
    }

    /// A baseline product, two campaign products marked to update the
    /// baseline, and a row with nothing in it.
    fn products(&mut self) {
        let product = |year: i32, campaign: i32, catalog: &str| {
            vec![
                ("Products Campaign Year", Cell::Long(year)),
                ("Products Campaign Number", Cell::Long(campaign)),
                ("Products Catalog Number", text(catalog)),
                ("Products Description", text("Invented product")),
            ]
        };
        let mut baseline = product(0, 0, "11111");
        baseline.push(("Products Last Price", cents(300)));
        baseline.push(("Products Reg Price", cents(350)));
        self.add("Products", &baseline);
        let mut stocked = product(2006, 5, "11111");
        stocked.push(("Products Quanity On Hand", Cell::Long(2)));
        stocked.push(("Products Reg Price", cents(400)));
        stocked.push(("Products Baseline Update", text("Y")));
        self.add("Products", &stocked);
        let mut new = product(2006, 5, "22222");
        new.push(("Products Last Price", Cell::Money(12_345)));
        new.push(("Products Reg Price", cents(450)));
        new.push(("Products Baseline Update", text("Y")));
        self.add("Products", &new);
        self.add(
            "Products",
            &[
                ("Products Campaign Year", Cell::Long(2006)),
                ("Products Campaign Number", Cell::Long(4)),
            ],
        );
    }
}

/// A table with the columns a layout had. Customers also has the three
/// card columns, as every layout did.
fn table(map: &TableMap, layout: i64) -> JetTable {
    let mut columns: Vec<(&str, u8)> = map
        .columns
        .iter()
        .filter(|(name, _, _)| {
            ADDED
                .iter()
                .all(|(added, column)| column != name || *added <= layout)
        })
        .map(|(name, _, kind)| (*name, jet_type(*kind)))
        .collect();
    if map.legacy == "Customers" {
        for (at, name) in [
            "Customers CC Number",
            "Customers CC Date",
            "Customers CC Name",
        ]
        .into_iter()
        .enumerate()
        {
            columns.insert(4 + 2 * at, (name, TEXT));
        }
    }
    JetTable::new(map.legacy, &columns)
}

/// The Jet type the original used for a kind of column.
fn jet_type(kind: Kind) -> u8 {
    match kind {
        Kind::Int | Kind::Other => LONG,
        Kind::Money => MONEY,
        Kind::Real => DOUBLE,
        Kind::Date => DATE,
        Kind::Text => TEXT,
        Kind::Memo => MEMO,
    }
}
