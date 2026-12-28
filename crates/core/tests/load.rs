mod common;
use common::*;
use datastat_core::{Column, Dataset, Encoding, Error, Options};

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

// Comportamento da leitura fixado antes de otimizar.

fn first_text_line(ds: &datastat_core::Dataset, name: &str) -> u64 {
    match ds.column(name).unwrap() {
        Column::Text { first_text_line, .. } => *first_text_line,
        other => panic!("{name} não é texto: {other:?}"),
    }
}

#[test]
fn keeps_bom_rules() {
    let opts = Options { header: false, ..Options::default() };
    let ds = load("\u{feff}1\n2\n", opts).unwrap();
    assert_eq!(numbers(&ds, "0"), vec![1.0, 2.0]);
    let ds = load("a\nx\n\u{feff}y\n", Options::default()).unwrap();
    assert_eq!(dict(&ds, "a"), vec!["x", "\u{feff}y"]);
    let ds = load("\u{feff}a,\u{feff}b\n1,2\n", Options::default()).unwrap();
    assert_eq!(ds.columns(), ["a", "\u{feff}b"]);
}

#[test]
fn utf8_error_line() {
    let only_a = Options { columns: Some(vec!["a".into()]), ..Options::default() };
    // Último campo, coluna não carregada e um caractere partido entre dois campos.
    for (content, opts, expected) in [
        (&b"a,b\n1,2\n3,\xff\n"[..], Options::default(), 3),
        (b"a,b\n1,\xff\n", only_a, 2),
        (b"a,b\n\xc3,\xa3\n", Options::default(), 2),
    ] {
        match load(content, opts).unwrap_err() {
            Error::Parse { line, message } => {
                assert_eq!(line, expected);
                assert!(message.contains("UTF-8"), "{message}");
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn windows_1252_names_and_levels() {
    let opts = Options { encoding: Encoding::Windows1252, ..Options::default() };
    let ds = load(b"cidade,pre\xe7o\nS\xe3o,1\nJo\xe3o,2\nS\xe3o,3\n", opts).unwrap();
    assert_eq!(ds.columns(), ["cidade", "preço"]);
    assert_eq!(dict(&ds, "cidade"), vec!["São", "João"]);
    match ds.column("cidade").unwrap() {
        Column::Text { codes, .. } => assert_eq!(codes, &[0, 1, 0]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn number_or_text_table() {
    fn check(decimal: u8, numbers_expected: &[(&str, f64)], texts: &[&str]) {
        let opts = || Options { delimiter: b';', decimal, ..Options::default() };
        for (value, expected) in numbers_expected {
            let ds = load(format!("v\n{value}\n"), opts()).unwrap();
            match ds.column("v").unwrap() {
                Column::Numeric(v) => assert_eq!(v[0].to_bits(), expected.to_bits(), "{value:?}"),
                other => panic!("{value:?}: {other:?}"),
            }
        }
        for value in texts {
            let ds = load(format!("v\n{value}\n"), opts()).unwrap();
            assert!(matches!(ds.column("v").unwrap(), Column::Text { .. }), "{value:?}");
        }
    }
    check(
        b'.',
        &[
            (" 2 ", 2.0),
            ("0", 0.0),
            ("-0", -0.0),
            ("+1.5", 1.5),
            ("0.5", 0.5),
            (".5", 0.5),
            ("5.", 5.0),
            ("1e5", 100_000.0),
            ("1E-3", 0.001),
            ("-42", -42.0),
            ("123456789012345", 123_456_789_012_345.0),
        ],
        &["+5", "007", "-007", "00.5", "1234567890123456", "inf", "nan", "Infinity", "1e999", "1,5",
          "--1", "1 000", "-", "+"],
    );
    check(
        b',',
        &[("1,5", 1.5), ("+1,5", 1.5), ("-0,25", -0.25), ("1,5e2", 150.0), ("7", 7.0), ("1e5", 100_000.0)],
        &["1.5", "+5", "1,2,3", "007,5", ",", "1234567890123456"],
    );
}

#[test]
fn first_text_line_after_quoted_newline() {
    let ds = load("a,v\n\"x\ny\",1\nz,abc\n", Options::default()).unwrap();
    assert_eq!((first_text_line(&ds, "a"), first_text_line(&ds, "v")), (2, 4));
    let ds = load("v\r\n1\r\n\r\nabc\r\n", Options::default()).unwrap();
    assert_eq!(first_text_line(&ds, "v"), 4);
}

#[test]
fn number_fast_path_matches_parse() {
    // Inteiros de 1 a 15 dígitos, com e sem sinal, e decimais: o mesmo bit a bit que `parse`.
    let mut seed = 42u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        seed >> 16
    };
    let mut values: Vec<String> = vec!["0".into(), "-0".into(), "999999999999999".into()];
    for i in 0..10_000u64 {
        let digits = 1 + (next() % 15) as u32;
        let whole = next() % 10u64.pow(digits);
        let sign = if next() % 2 == 0 { "-" } else { "" };
        values.push(match i % 3 {
            0 | 1 => format!("{sign}{whole}"),
            _ => format!("{sign}{whole}.{}", next() % 100_000),
        });
    }
    for decimal in [b'.', b','] {
        let written: String =
            values.iter().map(|v| v.replace('.', &(decimal as char).to_string()) + "\n").collect();
        let opts = Options { delimiter: b';', decimal, ..Options::default() };
        let ds = load(format!("v\n{written}"), opts).unwrap();
        for (value, got) in values.iter().zip(numbers(&ds, "v")) {
            assert_eq!(got.to_bits(), value.parse::<f64>().unwrap().to_bits(), "{value}");
        }
    }
}

#[test]
fn record_limit_counts_the_record_itself() {
    const LIMIT: usize = 16 * 1024 * 1024;
    // Os preenchimentos mudam onde o registro cai dentro do buffer de leitura.
    for padding in [0usize, 1, 4095, 8191] {
        for (size, fits) in [(LIMIT, true), (LIMIT + 1, false)] {
            // Aspas, conteúdo, aspas e `\n` somam `size` bytes.
            let content = format!("v\n{}\"{}\"\n", "a\n".repeat(padding), "x".repeat(size - 3));
            let result = load(content, Options::default());
            match result {
                Ok(ds) => assert!(fits && ds.row_count() == padding + 1, "{padding} {size}: loaded"),
                Err(Error::Parse { line, message }) => assert!(
                    !fits && line == padding as u64 + 2 && message.contains("16 MiB"),
                    "{padding} {size}: line {line}: {message}"
                ),
                Err(other) => panic!("{padding} {size}: {other:?}"),
            }
        }
    }
}

/// Arquivos de `/proc` informam tamanho zero, mas têm conteúdo.
#[cfg(target_os = "linux")]
#[test]
fn file_reporting_size_zero_is_read() {
    let path = std::path::Path::new("/proc/version");
    for threads in [1, 4] {
        let opts = Options { header: false, threads, ..Options::default() };
        assert_eq!(Dataset::from_path(path, &opts).unwrap().row_count(), 1);
    }
}

#[test]
fn decimal_comma_longer_than_the_stack_buffer() {
    let long = format!("1{},5", "0".repeat(80));
    let ds = load(format!("v;w\n{long};1\n"), comma()).unwrap();
    assert_eq!(numbers(&ds, "v"), vec![1.000000000000000e80]);
}

#[test]
fn windows_1252_every_byte_above_ascii() {
    let opts = Options { encoding: Encoding::Windows1252, ..Options::default() };
    let mut content = b"v\n".to_vec();
    for byte in 0x80..=0xffu8 {
        content.extend([b'a', byte, b'\n']);
    }
    let levels = dict(&load(content, opts).unwrap(), "v");
    assert_eq!(levels.len(), 128);
    assert_eq!(levels[0], "a€");
    // 0x81 não tem caractere próprio no Windows-1252: vira o controle de mesmo número.
    assert_eq!(levels[1], "a\u{81}");
    assert_eq!(levels[127], "aÿ");
}
