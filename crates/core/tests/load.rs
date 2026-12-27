mod common;
use common::*;
use datastat_core::{Error, Options};

fn comma() -> Options {
    Options { delimiter: b';', decimal: b',', ..Options::default() }
}

#[test]
fn semicolon_and_decimal_comma() {
    let ds = load("preco;qtd\n1,50;2\n;3\n", comma()).unwrap();
    let preco = numbers(&ds, "preco");
    assert_eq!(preco[0], 1.5);
    assert!(preco[1].is_nan());
    assert_eq!(numbers(&ds, "qtd"), vec![2.0, 3.0]);
    assert_eq!(ds.row_count(), 2);
}

#[test]
fn dot_is_text_when_decimal_is_comma() {
    let ds = load("v\n1.5\n", comma()).unwrap();
    assert_eq!(dict(&ds, "v"), vec!["1.5"]);
}

#[test]
fn leading_zero_stays_text() {
    let ds = load("cod\n007\n010\n", Options::default()).unwrap();
    assert_eq!(dict(&ds, "cod"), vec!["007", "010"]);
}

#[test]
fn zero_and_negative_decimals_are_numbers() {
    let ds = load("v\n0\n-0.5\n0.25\n", Options::default()).unwrap();
    assert_eq!(numbers(&ds, "v"), vec![0.0, -0.5, 0.25]);
}

#[test]
fn nan_and_inf_are_text() {
    let ds = load("v\nNaN\ninf\n", Options::default()).unwrap();
    assert_eq!(dict(&ds, "v"), vec!["NaN", "inf"]);
}

#[test]
fn bom_is_stripped() {
    let ds = load("\u{feff}a\n1\n", Options::default()).unwrap();
    assert_eq!(ds.columns(), ["a"]);
}

#[test]
fn invalid_utf8_reports_line() {
    let err = load(b"nome\nok\nJo\xe3o\n", Options::default()).unwrap_err();
    assert!(matches!(err, Error::Parse { line: 3, .. }), "{err:?}");
}

#[test]
fn ragged_row_reports_line() {
    let err = load("a,b\n1,2\n3\n", Options::default()).unwrap_err();
    assert!(matches!(err, Error::Parse { line: 3, .. }), "{err:?}");
}

#[test]
fn duplicate_header() {
    let err = load("a,a\n1,2\n", Options::default()).unwrap_err();
    assert!(matches!(&err, Error::DuplicateColumn(c) if c == "a"), "{err:?}");
}

#[test]
fn max_rows_errors() {
    let opts = Options { max_rows: 2, ..Options::default() };
    let err = load("a\n1\n2\n3\n", opts).unwrap_err();
    assert!(matches!(err, Error::TooManyRows { max: 2 }), "{err:?}");
}

#[test]
fn header_only() {
    let ds = load("a,b\n", Options::default()).unwrap();
    assert_eq!(ds.row_count(), 0);
    assert_eq!(ds.columns(), ["a", "b"]);
}

#[test]
fn no_header_names() {
    let opts = Options { delimiter: b'\t', header: false, ..Options::default() };
    let ds = load("1\t2\n", opts).unwrap();
    assert_eq!(ds.columns(), ["0", "1"]);
    assert_eq!(ds.row_count(), 1);
}

#[test]
fn quoting_disabled_keeps_lines() {
    let opts = Options { delimiter: b'\t', header: false, quoting: false, ..Options::default() };
    let ds = load("\"abc\t1\ndef\t2\n", opts).unwrap();
    assert_eq!(ds.row_count(), 2);
}

#[test]
fn missing_file_is_io_error() {
    let err = datastat_core::Dataset::from_path("/nao/existe.csv".as_ref(), &Options::default())
        .unwrap_err();
    assert!(matches!(err, Error::Io(_)), "{err:?}");
}

#[test]
fn spaces_around_numbers_are_ignored() {
    let ds = load("a, b\n1, 2\n", Options::default()).unwrap();
    assert_eq!(numbers(&ds, " b"), vec![2.0]);
}
