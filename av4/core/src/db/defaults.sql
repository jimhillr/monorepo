-- What a new database starts with. The values are the ones the old
-- program wrote (OptionNew in cOption.cls, and the Earnings rows in
-- Av4_Load.bas). ?1 is the current year.
--
-- The name, address and phone numbers are the old program's own
-- placeholders, there to be typed over in Options.

INSERT INTO options (
    rep_name, rep_phone, rep_address, rep_csz,
    tax_desc_1, tax_desc_2,
    current_campaign_year, current_campaign_number,
    processing_charge,
    misc1, misc2, misc3,
    tax_processing_charge_1, tax_processing_charge_2,
    tax_processing_charge_1_zero, tax_processing_charge_2_zero,
    orders_title1, orders_print_sequence, special_charge_description,
    tax_after_discounts, thank_you_message, backorder_message,
    unavailable_message, substitution_message,
    quantity_print, print_date_on_order, print_tax_calcs_on_order,
    number_past_campaigns_for_product_lookup, prompt_for_lower_price,
    override_product_price, flat_amount_desc, flat_percent_desc,
    show_balance, tax_include_tax_1, last_campaign_number_of_year,
    print_invoice_show_customer_number, print_invoice_show_reporting_area,
    print_invoice_show_delivery_info, print_invoice_use_second_address,
    print_invoice_show_helper_name, print_invoice_show_brochure_count,
    print_invoice_top_margin, print_invoice_bottom_margin,
    order_entry_dash, print_invoice_show_item_count,
    email_subject, email_body,
    use_baseline_price, print_invoice_show_savings, paper_type
) VALUES (
    'My Name', '(555)555-5555', '1600 Main St', 'Any Town, NV 88888',
    'TAX1', 'TAX2',
    ?1, 1,
    7500,
    'Email Myhandle@Network.Com', 'Home (555) 555-5555', 'Cellular (555) 555-5555',
    'N', 'N',
    'N', 'N',
    '* * *   C u s t o m e r   O r d e r   * * *', 'PAGECAT', 'Special Charge',
    'N', 'Thank You', '** Back Ordered **',
    '** Unavailable **', '** Substitution **',
    'O', 'Y', 'N',
    2, 'Y',
    'N', 'Surcharge Amount', 'Surcharge Percent',
    'N', 'N', 30,
    'N', 'N',
    'N', 'N',
    'N', 'N',
    '.75 Inches', '.75 Inches',
    'N', 'N',
    'Customize Your Email Subject Line - Main Menu Options',
    'Customize Your Email Body - Main Menu Options',
    'N', 'N', 'U'
);

-- Earnings types: what the representative earns on what was sold.
-- "Fixed" pays 20% whatever the sales; "Regular Items" pays more as the
-- campaign's sales pass each level.
INSERT INTO earnings (type_code, include_in_sales_total, description, level_1, percent_1)
VALUES ('F', 'Y', 'Fixed', 9999999900, 200000);

INSERT INTO earnings (
    type_code, include_in_sales_total, description,
    level_1, percent_1, level_2, percent_2, level_3, percent_3,
    level_4, percent_4, level_5, percent_5, level_6, percent_6,
    level_7, percent_7
) VALUES (
    'R', 'Y', 'Regular Items',
    249900, 0, 1349900, 200000, 2699900, 300000,
    3999900, 350000, 8749900, 400000, 14999900, 450000,
    9999999900, 500000
);

INSERT INTO database_version (version) VALUES (13);
