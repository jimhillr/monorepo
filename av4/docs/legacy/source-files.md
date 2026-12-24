# The 5.8.30 source, file by file

What each file in `AV4/AV4_03172007.zip` is for. The zip holds one folder,
`AV4/`, with about 400 files; 146,000 lines of Visual Basic are in the
forms, modules and classes below. Line counts are a guide to where the
work is.

A Visual Basic form is two files: `.frm` is the layout and code as text,
and `.frx` holds its pictures and icons. A report is three: `.Dsr` (code),
`.dsx` (layout) and `.DCA` (cache).

## Project files

| File | What it is |
| --- | --- |
| `AV4.vbp`, `AV4.vbw` | The AV4 project: which files build `AV4.exe`, its version (5.8.30) and the controls it needs |
| `JF7.vbp`, `JF7.vbw` | The same files built as JF7 |
| `SSRPTAR3.vbp` | The reports project, built as `SSRPTAR3.dll` |
| `AV4Group.vbg`, `JF7Group.vbg` | Groups that open the program and the reports project together |
| `AV4_Constants.bas` (23 lines) | AV4's names: "Campaign", file extension `AV4DB`, company "Avon", database layout 13, settings file names |
| `JF7_Constants.bas` (23) | JF7's names |

## Modules: rules with no screen

These hold most of what the port's `av4_core` crate carries over.

| File | Lines | What it does |
| --- | --- | --- |
| `Av4_Load.bas` | 8,131 | Creates a new database table by table, upgrades an old one step by step from any earlier layout to 13, fills in default options and earnings, and adds each year's campaign rows. The source of [the database layout](database.md) |
| `Av4_Common.bas` | 3,507 | Shared helpers: next customer number, create and delete a customer, backup and restore, cleaning typed numbers, the window title, the evaluation limit, error handling, saved window sizes and fonts |
| `AV4_Orders.bas` | 1,539 | **Saves an order**: every total, discount, charge and tax, and moving back orders. The source of [order math](order-math.md) |
| `AV4_Payments.bas` | 661 | Payments: totals per order and per campaign, earlier balances, and the balance lines on an invoice |
| `cOption.cls` | 1,065 | The Options record in memory: defaults for a new database, load, save, next and previous campaign |
| `cDataAccess.cls` | 120 | A thin wrapper for running SQL against the Jet database |
| `cEncryption.cls`, `AV4_Encrypt.frm` | 100 | Product file protection. [Stays out](what-stays-out.md) |
| `Av4_Key.bas` | 88 | Registration. [Stays out](what-stays-out.md) |
| `Av4_Declares.bas`, `Av4_Objects.bas` | 49 | Windows API declarations and shared objects |
| `AV4ARCommon.bas`, `AV4ARConst.bas` | 568 | Shared report code: page setup, fonts, export formats |
| `AV4ARReportServer.cls` | 995 | Runs a report by name with its options |

## Screens

| File | Lines | Screen |
| --- | --- | --- |
| `Av4_Main.Frm` | 2,502 | The main menu: eight large buttons and the File and Misc menus |
| `Av4_Customer.Frm` | 12,502 | Customers: the list, and one customer's details, notes, dates, helper percents and order history |
| `Av4_Order.frm` | 10,934 | Order entry: the item grid, product lookup, discounts, charges, back orders, payments, printing |
| `Av4_Utilities.frm` | 10,575 | Utilities: product import and export, price updates, shorts, delete old campaigns, repair |
| `Av4_Options.frm` | 9,261 | Options, on tabs: representative, taxes, charges, messages, printing, earnings levels |
| `Av4_ActiveReports.frm` | 15,159 | The Reports screen: picks a report, its filters and sort, then runs it |
| `Av4_Search.frm` | 4,427 | Search for customers, orders and products |
| `Av4_Totals.frm` | 4,036 | Campaign totals: sales, amount due to the company, earnings |
| `Av4_Products.frm` | 2,811 | Products: the catalog for a campaign, prices, stock on hand |
| `av4_about.frm` | 2,038 | About, with system information |
| `Av4_Submit_Order.frm`, `Av4_Submit_United_States.frm`, `Av4_Submit_Canada.frm`, `Av4_Submit_Australia.frm` | 6,277 | Send a campaign's order to the company's web site by driving a browser macro |
| `Av4_History_1.Frm`, `Av4_History_2.frm` | 2,564 | Histories: a customer's past orders and a product's past sales |
| `Av4_Order_Summary.frm`, `Av4_Payment_Summary.frm`, `Av4_Campaign_Summary.frm` | 3,497 | Summary windows opened from order entry |
| `Av4_Ftp.frm`, `Av4_Ftp_Upload.frm`, `Av4_Ftp_Download.frm` | 1,667 | Upload a database to SierraSoft for support; download product files |
| `Av4_Evaluation.frm`, `Av4_Registration.frm`, `Av4_Warranty.frm` | 1,625 | The evaluation notice, entering a registration key, the warranty text |
| `Av4_Working.frm`, `Av4_Splash.frm` | 279 | The "working" notice and the splash screen |
| `AV4ARDialog.frm`, `AV4ARExportDialog.frm`, `AV4ARExportDialogEmail.frm`, `AV4ARControls.frm`, `Av4_Controls.frm` | 804 | Report preview, export and email dialogs |
| `ZapNonProductTables.frm` | 132 | A maker's tool: strips a database down to a product file to sell |

Not part of the program, though they sit beside it:
`Av4_ActiveReportsOLD.frm`, `Av4_ActiveReportsxxx.frm`,
`RWH_Av4_Options.frm` and `Encryption Attempt Av4_Products.frm` are
earlier copies of screens above.

## Reports

Forty layouts, each `rpt<Name>.Dsr`, `.dsx` and `.DCA`. The Reports screen
offers twenty reports, and some have several layouts. The grouping below
is by name and will be confirmed as each report is ported.

| Report on the menu | Layouts |
| --- | --- |
| 1 Orders (the customer's invoice) | `rptOrdersLong`, `rptOrdersShort`, `rptOrderComments` |
| 2 Campaign Totals | `rptCampaignTotals` |
| 3 Order Summary (what to order from the company) | `rptOrderSummary`, `rptOrderSummaryFax`, `rptOrderSummaryVerify`, `rptOrderTransmit` |
| 4 Campaign Summary | `rptCampaignSummaryLong`, `rptCampaignSummaryShort`, `rptCustomerCampaignSummary`, `rptCustomerOrderSummary` |
| 5 Customers | `rptCustomers`, `rptCustomersShort`, `rptCustomerProfile` |
| 6 Brochures | `rptBrochures`, `rptBrochureSummary` |
| 7 Labels | `rptLabelsSizeA`, `rptLabelsSizeB`, `rptLabelsSizeC`, `rptLabelsSizeD` |
| 8 Inventory | `rptInventory` |
| 9 Discounts | `rptDiscounts`, `rptDiscountSummary` |
| 10 Expenses | `rptExpenses` |
| 11 Earnings | `rptEarnings` |
| 12 Annual Summary | `rptAnnualSummary` |
| 13 Payment Summary | `rptPaymentSummary`, `rptCustomerPaymentSummary` |
| 14 Statistics | `rptStatisticsPSA`, `rptStatisticsTAX` |
| 15 Call Back | `rptCallBack` |
| 16 Helper Summary | `rptHelperSummary`, `rptHelperSummaryByEarningsType` |
| 17 Dates | `rptDates` |
| 18 Points | `rptPoints` |
| 19 Mileage | `rptMileage`, `rptMileageByDate` |
| 20 Notes | `rptNotes` |
| Histories screen | `rptHistory` |

## Documents

| File | What it is |
| --- | --- |
| `Order Calc Logic.rtf` | Jim's own note (September 2005) on how an order is totaled. The port's order math agrees with it |
| `User Manual/`, `User Manual.PDF` | The user manual |
| `HowToSubmitAnOrderViaTheInternet.rtf`, `ReRegister.rtf`, `License.rtf`, `Win95ReadMe.HTM` | Customer-facing notes |
| `General.chm` | Help |

## Everything else

| Files | What they are |
| --- | --- |
| `AV4.exe`, `1234.exe`, `Release.exe`, `RH01.exe`, `SSRPTAR3.DLL`, `dao360.dll` | Built programs, an installer and runtime files. Not needed |
| Two key files | Part of the product file protection. [Stay out](what-stays-out.md) |
| `Setup_AV4*`, `Setup_JF7*`, `Old_Setup_AV4`, `*.ise` | InstallShield installer projects, with and without Jet 4.0, and one for Windows Vista |
| `IMacros/`, `Hyperlink/` | Browser macros for sending orders, and a small helper that opens a web link |
| `AV4*INI.560`, `JF7*INI.560`, `AV4GRIDLAYOUTINI.580`, `*.INI` | Per-computer settings the program saved: report options, search options, fonts, window sizes, grid columns, FTP |
| `AV4ERROR.LOG`, `JF7ERROR.LOG`, `AV4SQL.LOG`, `AV4RPT`, `AV4EMAILTEMP` | Logs and scratch files |
| `VB*.tmp` (42), `*.scc`, `vssver.scc`, `mssccprj.scc`, `*.rwh`, `*.bat` | Editor, source-control and build leftovers |
