-- AV4 database, as SQLite.
--
-- One table per table of the legacy Microsoft Jet database at its last
-- known layout (database version 13, AV4 v5.8.30). The comment on each
-- column is the legacy column name, with its text length or "(Currency)".
-- docs/legacy/database.md explains each table.
--
-- Rules for every table:
--   * A legacy Currency column (money or a percent) is an INTEGER holding
--     ten-thousandths, so 12.34 is stored as 123400. Visual Basic's
--     Currency type is the same fixed-point number, so nothing is rounded
--     on the way in or out.
--   * A legacy Yes/No flag kept as text stays 'Y' or 'N'.
--   * A legacy date is ISO 8601 text (2007-01-28T13:05:00) or NULL.
--   * The legacy spelling "Quanity" is corrected to "quantity".
--   * Left out on purpose: the PDA* tables (Palm sync), the work tables
--     (OrdersWork1-6, ProductsWork*, ExpensesWork*) and the rhdinfo_ and
--     rhdrid_ columns (Palm sync bookkeeping).
--   * Not here yet: the three card columns of Customers (card number,
--     expiry and name). Card details are stored only encrypted (AVF-009);
--     their columns arrive with that step, never as plain text.

CREATE TABLE helper_percents (
    customer_number INTEGER NOT NULL DEFAULT 0, -- HelperPercents Customer Number
    earnings_type_code TEXT NOT NULL DEFAULT '', -- HelperPercents Earnings Type Code (1)
    earnings_percent INTEGER NOT NULL DEFAULT 0, -- HelperPercents Earnings Percent (Currency)
    PRIMARY KEY (customer_number, earnings_type_code)
) STRICT;

CREATE TABLE customers (
    number INTEGER NOT NULL DEFAULT 0, -- Customers Number
    status TEXT NOT NULL DEFAULT '', -- Customers Status (10)
    first_name TEXT NOT NULL DEFAULT '', -- Customers First Name (30)
    last_name TEXT NOT NULL DEFAULT '', -- Customers Last Name (30)
    house_number TEXT NOT NULL DEFAULT '', -- Customers House Number (10)
    address TEXT NOT NULL DEFAULT '', -- Customers Address (30)
    city TEXT NOT NULL DEFAULT '', -- Customers City (30)
    state TEXT NOT NULL DEFAULT '', -- Customers State (30)
    zip_code TEXT NOT NULL DEFAULT '', -- Customers Zip Code (10)
    country_1 TEXT NOT NULL DEFAULT '', -- Customers Country 1 (30)
    house_number_2 TEXT NOT NULL DEFAULT '', -- Customers House Number 2 (10)
    address_2 TEXT NOT NULL DEFAULT '', -- Customers Address 2 (30)
    city_2 TEXT NOT NULL DEFAULT '', -- Customers City 2 (30)
    state_2 TEXT NOT NULL DEFAULT '', -- Customers State 2 (30)
    zip_code_2 TEXT NOT NULL DEFAULT '', -- Customers Zip Code 2 (10)
    country_2 TEXT NOT NULL DEFAULT '', -- Customers Country 2 (30)
    phone_1 TEXT NOT NULL DEFAULT '', -- Customers Phone 1 (50)
    phone_2 TEXT NOT NULL DEFAULT '', -- Customers Phone 2 (50)
    phone_3 TEXT NOT NULL DEFAULT '', -- Customers Phone 3 (50)
    email TEXT NOT NULL DEFAULT '', -- Customers Email (100)
    discount_percent INTEGER NOT NULL DEFAULT 0, -- Customers Discount Percent (Currency)
    number_of_books INTEGER NOT NULL DEFAULT 0, -- Customers Number Of Books
    brochure_type TEXT NOT NULL DEFAULT '', -- Customers Brochure Type (15)
    brochure_status TEXT NOT NULL DEFAULT '', -- Customers Brochure Status (15)
    comments0 TEXT NOT NULL DEFAULT '', -- Customers Comments0 (100)
    comments1 TEXT NOT NULL DEFAULT '', -- Customers Comments1 (100)
    comments2 TEXT NOT NULL DEFAULT '', -- Customers Comments2 (100)
    comments3 TEXT NOT NULL DEFAULT '', -- Customers Comments3 (100)
    comments4 TEXT NOT NULL DEFAULT '', -- Customers Comments4 (100)
    delivery_payment_comments TEXT NOT NULL DEFAULT '', -- Customers Delivery Payment Comments (250)
    delivery_date TEXT, -- Customers Delivery Date
    delivery_time TEXT, -- Customers Delivery Time
    delivery_pickup_message TEXT NOT NULL DEFAULT '', -- Customers Delivery Pickup Message (100)
    business_helper TEXT NOT NULL DEFAULT '', -- Customers Business Helper (65)
    business_helper_flag TEXT NOT NULL DEFAULT '', -- Customers Business Helper Flag (1)
    business_helper_number INTEGER NOT NULL DEFAULT 0, -- Customers Business Helper Number
    business_helper_percent INTEGER NOT NULL DEFAULT 0, -- Customers Business Helper Percent (Currency)
    business_helper_invoice_detail TEXT NOT NULL DEFAULT '', -- Customers Business Helper Invoice Detail (1)
    business_helper_use_discounted_total TEXT NOT NULL DEFAULT '', -- Customers Business Helper Use Discounted Total (1)
    area TEXT NOT NULL DEFAULT '', -- Customers Area (30)
    points1 INTEGER NOT NULL DEFAULT 0, -- Customers Points1
    points2 INTEGER NOT NULL DEFAULT 0, -- Customers Points2
    points3 INTEGER NOT NULL DEFAULT 0, -- Customers Points3
    points4 INTEGER NOT NULL DEFAULT 0, -- Customers Points4
    points5 INTEGER NOT NULL DEFAULT 0, -- Customers Points5
    points6 INTEGER NOT NULL DEFAULT 0, -- Customers Points6
    points7 INTEGER NOT NULL DEFAULT 0, -- Customers Points7
    points8 INTEGER NOT NULL DEFAULT 0, -- Customers Points8
    points9 INTEGER NOT NULL DEFAULT 0, -- Customers Points9
    label_flag TEXT NOT NULL DEFAULT '', -- Customers Label Flag (1)
    label_flag_2 TEXT NOT NULL DEFAULT '', -- Customers Label Flag 2 (1)
    processing_charge TEXT NOT NULL DEFAULT '', -- Customers Processing Charge (1)
    supplies INTEGER NOT NULL DEFAULT 0, -- Customers Supplies
    discount_as_line TEXT NOT NULL DEFAULT '', -- Customers Discount As Line (1)
    referred_by TEXT NOT NULL DEFAULT '', -- Customers Referred By (30)
    tax_rate_1 INTEGER NOT NULL DEFAULT 0, -- Customers Tax Rate 1 (Currency)
    tax_rate_2 INTEGER NOT NULL DEFAULT 0, -- Customers Tax Rate 2 (Currency)
    since_date TEXT, -- Customers Since Date
    tax_exempt TEXT NOT NULL DEFAULT '', -- Customers Tax Exempt (1)
    delivered TEXT NOT NULL DEFAULT '', -- Customers Delivered (1)
    PRIMARY KEY (number)
) STRICT;

CREATE TABLE comments (
    customer_number INTEGER NOT NULL DEFAULT 0, -- Comments Customer Number
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Comments Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Comments Campaign Number
    type TEXT NOT NULL DEFAULT '', -- Comments Type (10)
    line0 TEXT NOT NULL DEFAULT '', -- Comments Line0 (100)
    line1 TEXT NOT NULL DEFAULT '', -- Comments Line1 (100)
    line2 TEXT NOT NULL DEFAULT '', -- Comments Line2 (100)
    line3 TEXT NOT NULL DEFAULT '', -- Comments Line3 (100)
    line4 TEXT NOT NULL DEFAULT '', -- Comments Line4 (100)
    PRIMARY KEY (customer_number, campaign_year, campaign_number, type)
) STRICT;

CREATE TABLE dates (
    id INTEGER PRIMARY KEY, -- Dates ID
    customer_number INTEGER NOT NULL DEFAULT 0, -- Dates Customer Number
    date TEXT, -- Dates Date
    description TEXT NOT NULL DEFAULT '', -- Dates Description (255)
    notify_days INTEGER NOT NULL DEFAULT 0, -- Dates Notify Days
    auto_update_year TEXT NOT NULL DEFAULT '' -- Dates Auto Update Year (1)
) STRICT;

CREATE TABLE notes (
    customer_number INTEGER NOT NULL DEFAULT 0, -- Notes Customer Number
    last_updated TEXT, -- Notes Last Updated
    detail TEXT NOT NULL DEFAULT '', -- Notes Detail
    PRIMARY KEY (customer_number)
) STRICT;

CREATE TABLE mileage (
    date TEXT NOT NULL DEFAULT '', -- Mileage Date (50)
    time TEXT NOT NULL DEFAULT '', -- Mileage Time (50)
    reason TEXT NOT NULL DEFAULT '', -- Mileage Reason (100)
    description TEXT NOT NULL DEFAULT '', -- Mileage Description (100)
    from_location TEXT NOT NULL DEFAULT '', -- Mileage From Location (100)
    to_location TEXT NOT NULL DEFAULT '', -- Mileage To Location (100)
    start_reading REAL NOT NULL DEFAULT 0, -- Mileage Start Reading
    end_reading REAL NOT NULL DEFAULT 0, -- Mileage End Reading
    trip_total REAL NOT NULL DEFAULT 0 -- Mileage Trip Total
) STRICT;

CREATE TABLE expenses (
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Expenses Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Expenses Campaign Number
    counter INTEGER NOT NULL DEFAULT 0, -- Expenses Counter
    description TEXT NOT NULL DEFAULT '', -- Expenses Description (50)
    payee TEXT NOT NULL DEFAULT '', -- Expenses Payee (50)
    category TEXT NOT NULL DEFAULT '', -- Expenses Category (50)
    amount INTEGER NOT NULL DEFAULT 0, -- Expenses Amount (Currency)
    include_flag INTEGER NOT NULL DEFAULT 0, -- Expenses Include Flag
    date TEXT, -- Expenses Date
    PRIMARY KEY (campaign_year, campaign_number, counter)
) STRICT;

CREATE TABLE options (
    rep_name TEXT NOT NULL DEFAULT '', -- Options Rep Name (50)
    rep_address TEXT NOT NULL DEFAULT '', -- Options Rep Address (50)
    rep_csz TEXT NOT NULL DEFAULT '', -- Options Rep CSZ (50)
    rep_phone TEXT NOT NULL DEFAULT '', -- Options Rep Phone (50)
    tax_rate_1 INTEGER NOT NULL DEFAULT 0, -- Options Tax Rate 1 (Currency)
    tax_rate_2 INTEGER NOT NULL DEFAULT 0, -- Options Tax Rate 2 (Currency)
    tax_desc_1 TEXT NOT NULL DEFAULT '', -- Options Tax Desc 1 (6)
    tax_desc_2 TEXT NOT NULL DEFAULT '', -- Options Tax Desc 2 (6)
    current_campaign_year INTEGER NOT NULL DEFAULT 0, -- Options Current Campaign Year
    current_campaign_number INTEGER NOT NULL DEFAULT 0, -- Options Current Campaign Number
    processing_charge INTEGER NOT NULL DEFAULT 0, -- Options Processing Charge (Currency)
    quantity_print TEXT NOT NULL DEFAULT '', -- Options Quantity Print (1)
    print_date_on_order TEXT NOT NULL DEFAULT '', -- Options Print Date On Order (1)
    print_tax_calcs_on_order TEXT NOT NULL DEFAULT '', -- Options Print Tax Calcs On Order (1)
    misc1 TEXT NOT NULL DEFAULT '', -- Options Misc1 (50)
    misc2 TEXT NOT NULL DEFAULT '', -- Options Misc2 (50)
    misc3 TEXT NOT NULL DEFAULT '', -- Options Misc3 (50)
    message0 TEXT NOT NULL DEFAULT '', -- Options Message0 (100)
    message1 TEXT NOT NULL DEFAULT '', -- Options Message1 (100)
    message2 TEXT NOT NULL DEFAULT '', -- Options Message2 (100)
    message3 TEXT NOT NULL DEFAULT '', -- Options Message3 (100)
    message4 TEXT NOT NULL DEFAULT '', -- Options Message4 (100)
    tax_processing_charge_1 TEXT NOT NULL DEFAULT '', -- Options Tax Processing Charge 1 (1)
    tax_processing_charge_2 TEXT NOT NULL DEFAULT '', -- Options Tax Processing Charge 2 (1)
    tax_processing_charge_1_zero TEXT NOT NULL DEFAULT '', -- Options Tax Processing Charge 1 Zero (1)
    tax_processing_charge_2_zero TEXT NOT NULL DEFAULT '', -- Options Tax Processing Charge 2 Zero (1)
    orders_title1 TEXT NOT NULL DEFAULT '', -- Options Orders Title1 (50)
    orders_title2 TEXT NOT NULL DEFAULT '', -- Options Orders Title2 (50)
    orders_print_sequence TEXT NOT NULL DEFAULT '', -- Options Orders Print Sequence (7)
    special_charge_description TEXT NOT NULL DEFAULT '', -- Options Special Charge Description (25)
    tax_after_discounts TEXT NOT NULL DEFAULT '', -- Options Tax After Discounts (1)
    thank_you_message TEXT NOT NULL DEFAULT '', -- Options Thank You Message (50)
    backorder_message TEXT NOT NULL DEFAULT '', -- Options BackOrder Message (50)
    unavailable_message TEXT NOT NULL DEFAULT '', -- Options Unavailable Message (50)
    substitution_message TEXT NOT NULL DEFAULT '', -- Options Substitution Message (50)
    points_message1 TEXT NOT NULL DEFAULT '', -- Options Points Message1 (100)
    points_message2 TEXT NOT NULL DEFAULT '', -- Options Points Message2 (100)
    points_message3 TEXT NOT NULL DEFAULT '', -- Options Points Message3 (100)
    points_message4 TEXT NOT NULL DEFAULT '', -- Options Points Message4 (100)
    points_message5 TEXT NOT NULL DEFAULT '', -- Options Points Message5 (100)
    points_message6 TEXT NOT NULL DEFAULT '', -- Options Points Message6 (100)
    points_message7 TEXT NOT NULL DEFAULT '', -- Options Points Message7 (100)
    points_message8 TEXT NOT NULL DEFAULT '', -- Options Points Message8 (100)
    points_message9 TEXT NOT NULL DEFAULT '', -- Options Points Message9 (100)
    number_past_campaigns_for_product_lookup INTEGER NOT NULL DEFAULT 0, -- Options Number Past Campaigns For Product Lookup
    prompt_for_lower_price TEXT NOT NULL DEFAULT '', -- Options Prompt For Lower Price (1)
    override_product_price TEXT NOT NULL DEFAULT '', -- Options Override Product Price (1)
    flat_amount INTEGER NOT NULL DEFAULT 0, -- Options Flat Amount (Currency)
    flat_percent INTEGER NOT NULL DEFAULT 0, -- Options Flat Percent (Currency)
    flat_amount_desc TEXT NOT NULL DEFAULT '', -- Options Flat Amount Desc (20)
    flat_percent_desc TEXT NOT NULL DEFAULT '', -- Options Flat Percent Desc (20)
    show_balance TEXT NOT NULL DEFAULT '', -- Options Show Balance (1)
    fax_district TEXT NOT NULL DEFAULT '', -- Options Fax District (4)
    fax_account TEXT NOT NULL DEFAULT '', -- Options Fax Account (8)
    tax_include_tax_1 TEXT NOT NULL DEFAULT '', -- Options Tax Include Tax 1 (1)
    last_campaign_number_of_year INTEGER NOT NULL DEFAULT 0, -- Options Last Campaign Number Of Year
    use_baseline_price TEXT NOT NULL DEFAULT '', -- Options Use Baseline Price (1)
    print_invoice_show_customer_number TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Customer Number (1)
    print_invoice_show_reporting_area TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Reporting Area (1)
    print_invoice_use_second_address TEXT NOT NULL DEFAULT '', -- Options Print Invoice Use Second Address (1)
    print_invoice_show_helper_name TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Helper Name (1)
    print_invoice_show_brochure_count TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Brochure Count (1)
    print_invoice_top_margin TEXT NOT NULL DEFAULT '', -- Options Print Invoice Top Margin (20)
    print_invoice_bottom_margin TEXT NOT NULL DEFAULT '', -- Options Print Invoice Bottom Margin (20)
    order_entry_dash TEXT NOT NULL DEFAULT '', -- Options Order Entry Dash (1)
    print_invoice_show_item_count TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Item Count (1)
    print_invoice_show_delivery_info TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Delivery Info (1)
    email_subject TEXT NOT NULL DEFAULT '', -- Options Email Subject (250)
    email_body TEXT NOT NULL DEFAULT '', -- Options Email Body (250)
    print_invoice_show_savings TEXT NOT NULL DEFAULT '', -- Options Print Invoice Show Savings (1)
    paper_type TEXT NOT NULL DEFAULT '' -- Options Paper Type (1)
) STRICT;

CREATE TABLE payments (
    customer_number INTEGER NOT NULL DEFAULT 0, -- Payments Customer Number
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Payments Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Payments Campaign Number
    order_number INTEGER NOT NULL DEFAULT 0, -- Payments Order Number
    sequence INTEGER NOT NULL DEFAULT 0, -- Payments Sequence
    amount INTEGER NOT NULL DEFAULT 0, -- Payments Amount (Currency)
    date TEXT, -- Payments Date
    deposited TEXT NOT NULL DEFAULT '', -- Payments Deposited (1)
    type TEXT NOT NULL DEFAULT '', -- Payments Type (20)
    check_number TEXT NOT NULL DEFAULT '', -- Payments Check Number (255)
    delivered INTEGER NOT NULL DEFAULT 0, -- Payments Delivered
    banked INTEGER NOT NULL DEFAULT 0, -- Payments Banked
    PRIMARY KEY (customer_number, campaign_year, campaign_number, order_number, sequence)
) STRICT;

CREATE TABLE earnings (
    type_code TEXT NOT NULL DEFAULT '', -- Earnings Type Code (1)
    include_in_sales_total TEXT NOT NULL DEFAULT '', -- Earnings Include In Sales Total (1)
    description TEXT NOT NULL DEFAULT '', -- Earnings Description (30)
    level_1 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 1 (Currency)
    percent_1 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 1 (Currency)
    level_2 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 2 (Currency)
    percent_2 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 2 (Currency)
    level_3 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 3 (Currency)
    percent_3 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 3 (Currency)
    level_4 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 4 (Currency)
    percent_4 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 4 (Currency)
    level_5 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 5 (Currency)
    percent_5 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 5 (Currency)
    level_6 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 6 (Currency)
    percent_6 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 6 (Currency)
    level_7 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 7 (Currency)
    percent_7 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 7 (Currency)
    level_8 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 8 (Currency)
    percent_8 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 8 (Currency)
    level_9 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 9 (Currency)
    percent_9 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 9 (Currency)
    level_10 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 10 (Currency)
    percent_10 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 10 (Currency)
    level_11 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 11 (Currency)
    percent_11 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 11 (Currency)
    level_12 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 12 (Currency)
    percent_12 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 12 (Currency)
    level_13 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 13 (Currency)
    percent_13 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 13 (Currency)
    level_14 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 14 (Currency)
    percent_14 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 14 (Currency)
    level_15 INTEGER NOT NULL DEFAULT 0, -- Earnings Level 15 (Currency)
    percent_15 INTEGER NOT NULL DEFAULT 0, -- Earnings Percent 15 (Currency)
    PRIMARY KEY (type_code)
) STRICT;

CREATE TABLE orders (
    row_index INTEGER NOT NULL DEFAULT 0, -- Orders Index
    customer_number INTEGER NOT NULL DEFAULT 0, -- Orders Customer Number
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Orders Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Orders Campaign Number
    order_number INTEGER NOT NULL DEFAULT 0, -- Orders Order Number
    sequence_number INTEGER NOT NULL DEFAULT 0, -- Orders Sequence Number
    page TEXT NOT NULL DEFAULT '', -- Orders Page (8)
    catalog_number TEXT NOT NULL DEFAULT '', -- Orders Catalog Number (10)
    product TEXT NOT NULL DEFAULT '', -- Orders Product (30)
    shade TEXT NOT NULL DEFAULT '', -- Orders Shade (30)
    size TEXT NOT NULL DEFAULT '', -- Orders Size (30)
    quantity INTEGER NOT NULL DEFAULT 0, -- Orders Quanity
    unit_price INTEGER NOT NULL DEFAULT 0, -- Orders Unit Price (Currency)
    reg_price INTEGER NOT NULL DEFAULT 0, -- Orders Reg Price (Currency)
    unit_total INTEGER NOT NULL DEFAULT 0, -- Orders Unit Total (Currency)
    internal_flag TEXT NOT NULL DEFAULT '', -- Orders Internal Flag (10)
    tax1 INTEGER NOT NULL DEFAULT 0, -- Orders Tax1
    tax2 INTEGER NOT NULL DEFAULT 0, -- Orders Tax2
    printed INTEGER NOT NULL DEFAULT 0, -- Orders Printed
    summary_printed INTEGER NOT NULL DEFAULT 0, -- Orders Summary Printed
    discount_percent INTEGER NOT NULL DEFAULT 0, -- Orders Discount Percent (Currency)
    discount_applied INTEGER NOT NULL DEFAULT 0, -- Orders Discount Applied (Currency)
    discount_message TEXT NOT NULL DEFAULT '', -- Orders Discount Message (50)
    tax_message TEXT NOT NULL DEFAULT '', -- Orders Tax Message (50)
    include_on_order INTEGER NOT NULL DEFAULT 0, -- Orders Include On Order
    supplies INTEGER NOT NULL DEFAULT 0, -- Orders Supplies
    price_quantity INTEGER NOT NULL DEFAULT 0, -- Orders Price Quantity
    backorder_flag TEXT NOT NULL DEFAULT '', -- Orders BackOrder Flag (1)
    earnings_flag TEXT NOT NULL DEFAULT '', -- Orders Earnings Flag (1)
    bo_message TEXT NOT NULL DEFAULT '', -- Orders BO Message (50)
    business_helper TEXT NOT NULL DEFAULT '', -- Orders Business Helper (30)
    business_helper_number INTEGER NOT NULL DEFAULT 0, -- Orders Business Helper Number
    entered_unit_price INTEGER NOT NULL DEFAULT 0, -- Orders Entered Unit Price (Currency)
    entered_page TEXT NOT NULL DEFAULT '', -- Orders Entered Page (8)
    entered_used_lower_price TEXT NOT NULL DEFAULT '', -- Orders Entered Used Lower Price (1)
    used_from_inventory INTEGER NOT NULL DEFAULT 0, -- Orders Used From Inventory
    from_campaign INTEGER NOT NULL DEFAULT 0, -- Orders From Campaign
    payment_amount INTEGER NOT NULL DEFAULT 0, -- Orders Payment Amount (Currency)
    payment_delivered INTEGER NOT NULL DEFAULT 0, -- Orders Payment Delivered
    payment_banked INTEGER NOT NULL DEFAULT 0, -- Orders Payment Banked
    payment_type TEXT NOT NULL DEFAULT '', -- Orders Payment Type (20)
    payment_check_number TEXT NOT NULL DEFAULT '', -- Orders Payment Check Number (20)
    payment_date TEXT, -- Orders Payment Date
    payment_grand_total INTEGER NOT NULL DEFAULT 0, -- Orders Payment Grand Total (Currency)
    baseline_price_used_flag TEXT NOT NULL DEFAULT '', -- Orders Baseline Price Used Flag (1)
    entered_date TEXT, -- Orders Entered Date
    modified_date TEXT, -- Orders Modified Date
    savings_message TEXT NOT NULL DEFAULT '', -- Orders Savings Message (50)
    PRIMARY KEY (customer_number, campaign_year, campaign_number, order_number, sequence_number)
) STRICT;

CREATE TABLE products (
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Products Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Products Campaign Number
    catalog_number TEXT NOT NULL DEFAULT '', -- Products Catalog Number (10)
    page TEXT NOT NULL DEFAULT '', -- Products Page (8)
    description TEXT NOT NULL DEFAULT '', -- Products Description (30)
    shade_color_fragrance TEXT NOT NULL DEFAULT '', -- Products Shade Color Fragrance (30)
    size TEXT NOT NULL DEFAULT '', -- Products Size (30)
    tax1 INTEGER NOT NULL DEFAULT 0, -- Products Tax1
    tax2 INTEGER NOT NULL DEFAULT 0, -- Products Tax2
    quantity_on_hand INTEGER NOT NULL DEFAULT 0, -- Products Quanity On Hand
    last_price INTEGER NOT NULL DEFAULT 0, -- Products Last Price (Currency)
    reg_price INTEGER NOT NULL DEFAULT 0, -- Products Reg Price (Currency)
    earnings_flag TEXT NOT NULL DEFAULT '', -- Products Earnings Flag (1)
    delete_flag INTEGER NOT NULL DEFAULT 0, -- Products Delete Flag
    baseline_update TEXT NOT NULL DEFAULT '', -- Products Baseline Update (1)
    PRIMARY KEY (campaign_year, campaign_number, catalog_number)
) STRICT;

CREATE TABLE totals (
    campaign_year INTEGER NOT NULL DEFAULT 0, -- Totals Campaign Year
    campaign_number INTEGER NOT NULL DEFAULT 0, -- Totals Campaign Number
    due INTEGER NOT NULL DEFAULT 0, -- Totals Due (Currency)
    PRIMARY KEY (campaign_year, campaign_number)
) STRICT;

CREATE TABLE database_version (
    version INTEGER NOT NULL DEFAULT 0 -- DBVersion Number
) STRICT;
