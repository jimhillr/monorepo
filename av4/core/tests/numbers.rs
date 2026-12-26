//! Typed numbers read the way the original's Visual Basic read them:
//! `IsNumeric` and `Val`, worked out from the Visual Basic documentation.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

use av4_core::text::{is_numeric, val};

#[test]
fn avf_024_is_numeric_says_yes_to_more_than_digits() {
    for yes in [
        "0",
        "12",
        " 12 ",
        "-12",
        "+12",
        "12-",
        "12+",
        "1.5",
        ".5",
        "5.",
        "$5",
        "5$",
        "-$5",
        "$-5",
        "$1,234.50",
        "1,234",
        "(5)",
        "($5.25)",
        "1e3",
        "1E-3",
        "1d3",
        "1.5e+2",
        "&H1F",
        "&h1f",
        "&O17",
        "&17",
        "&HFFFF&",
        "\t7\r\n",
    ] {
        assert!(is_numeric(yes), "{yes:?} is a number");
    }
    for no in [
        "", " ", ".", "-", "$", "()", "abc", "12A456", "1 2", "5%", "1.2.3", "--5", "-5-", "(5",
        "5)", "(-5)", "$$5", "1e", "1e+", "e3", ",5", "1.5,0", "&H", "&HG", "&O8", "1e999", "12x",
    ] {
        assert!(!is_numeric(no), "{no:?} is not a number");
    }
}

#[test]
fn avf_024_val_reads_the_number_a_text_starts_with() {
    let cases: [(&str, f64); 26] = [
        ("", 0.0),
        ("abc", 0.0),
        ("12", 12.0),
        ("12abc", 12.0),
        (" 1 2 ", 12.0),
        ("1\t2\n3", 123.0),
        ("-7", -7.0),
        ("+7", 7.0),
        ("--7", 0.0),
        ("- 7", -7.0),
        (".5", 0.5),
        ("-.5x", -0.5),
        ("1.2.3", 1.2),
        ("1,234", 1.0),
        ("$5", 0.0),
        ("5%", 5.0),
        ("1e2", 100.0),
        ("1d2", 100.0),
        ("1E-2", 0.01),
        ("1e", 1.0),
        ("1e+", 1.0),
        ("&H10", 16.0),
        ("&HFFFF", -1.0),
        ("&HFFFF&", 65535.0),
        ("&O17", 15.0),
        ("&17", 15.0),
    ];
    for (typed, number) in cases {
        assert_eq!(val(typed), number, "{typed:?}");
    }
    assert_eq!(val("&HFFFFFFFF"), -1.0);
    assert_eq!(val("&H10000"), 65536.0);
    assert_eq!(val("-&H10"), -16.0);
    assert_eq!(val("&"), 0.0);
}
