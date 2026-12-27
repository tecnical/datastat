mod common;
use common::*;
use datastat_core::{Encoding, Error, Options};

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

#[test]
fn long_integer_codes_stay_text() {
    let ds = load("id\n9007199254740992\n9007199254740993\n", Options::default()).unwrap();
    assert_eq!(dict(&ds, "id"), vec!["9007199254740992", "9007199254740993"]);
    let ds = load("n\n123456789012345\n", Options::default()).unwrap();
    assert_eq!(numbers(&ds, "n"), vec![123456789012345.0]);
}

#[test]
fn line_numbers_with_crlf() {
    for content in [&b"a,b\r\n1,2\r\n3\r\n"[..], b"a,b\r\n1,2\r\nJo\xe3o,1\r\n"] {
        let err = load(content, Options::default()).unwrap_err();
        assert!(matches!(err, Error::Parse { line: 3, .. }), "{err:?}");
    }
    let ds = load("v\r\n1\r\nabc\r\n", Options::default()).unwrap();
    let err = ds.describe("v").unwrap_err();
    assert!(matches!(err, Error::NotNumeric { line: 3, .. }), "{err:?}");
}

#[test]
fn line_numbers_after_blank_lines() {
    let err = load("a,b\n1,2\n\n\n3\n", Options::default()).unwrap_err();
    assert!(matches!(err, Error::Parse { line: 5, .. }), "{err:?}");
}

#[test]
fn unclosed_quote_is_an_error() {
    for content in ["v,n\n1,a\n2,\"b\n3,c\n4,d\n", "v\n1\n\"2\n3", "a,b\n1,\""] {
        let err = load(content, Options::default()).unwrap_err();
        assert!(matches!(err, Error::Parse { .. }), "{content:?}: {err:?}");
    }
    let ds = load("v,n\n1,\"a\nb\"\n2,\"c\"", Options::default()).unwrap();
    assert_eq!(ds.row_count(), 2);
}

#[test]
fn oversized_record_is_an_error() {
    let content = format!("v\n\"{}", "x\n".repeat(9 * 1024 * 1024));
    let err = load(content, Options::default()).unwrap_err();
    assert!(matches!(&err, Error::Parse { line: 2, message } if message.contains("16 MiB")), "{err:?}");
}

#[test]
fn columns_loads_only_the_selected_ones_in_file_order() {
    let opts = Options { columns: Some(vec!["c".into(), "a".into()]), ..Options::default() };
    let ds = load("a,b,c\n1,x,3\n", opts).unwrap();
    assert_eq!(ds.columns(), ["a", "c"]);
    assert_eq!(numbers(&ds, "c"), vec![3.0]);
    assert!(matches!(ds.column("b"), Err(Error::UnknownColumn(_))));
}

#[test]
fn unknown_selected_column_is_an_error() {
    let opts = Options { columns: Some(vec!["z".into()]), ..Options::default() };
    let err = load("a\n1\n", opts).unwrap_err();
    assert!(matches!(&err, Error::UnknownColumn(c) if c == "z"), "{err:?}");
}

#[test]
fn windows_1252_is_decoded() {
    let opts = Options { encoding: Encoding::Windows1252, ..Options::default() };
    let ds = load(b"cidade,pre\xe7o\nS\xe3o Paulo,1\n", opts).unwrap();
    assert_eq!(ds.columns(), ["cidade", "preço"]);
    assert_eq!(dict(&ds, "cidade"), vec!["São Paulo"]);
}

#[test]
fn empty_file_is_an_error() {
    for content in ["", "\n\n"] {
        let err = load(content, Options::default()).unwrap_err();
        assert!(matches!(err, Error::Empty), "{content:?}: {err:?}");
    }
}

#[test]
fn integer_with_plus_sign_stays_text() {
    let ds = load("tel,v\n+5511999999999,+1.5\n", Options::default()).unwrap();
    assert_eq!(dict(&ds, "tel"), vec!["+5511999999999"]);
    assert_eq!(numbers(&ds, "v"), vec![1.5]);
}
