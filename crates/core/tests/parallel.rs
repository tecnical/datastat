//! Carregar com várias threads tem de dar o mesmo `Dataset`, ou o mesmo erro, que com uma.

mod common;
use common::*;
use datastat_core::{Column, Dataset, Encoding, Error, Options};

#[derive(Debug, PartialEq)]
enum Values {
    Numeric(Vec<u64>),
    Text(Vec<u32>, Vec<String>, u64),
}

fn snapshot(result: Result<Dataset, Error>) -> Result<(usize, Vec<(String, Values)>), String> {
    let ds = result.map_err(|e| e.to_string())?;
    let columns = ds
        .columns()
        .iter()
        .map(|name| {
            let values = match ds.column(name).unwrap() {
                // Bits: `NaN` de célula vazia tem de coincidir também.
                Column::Numeric(v) => Values::Numeric(v.iter().map(|x| x.to_bits()).collect()),
                Column::Text { codes, dict, first_text_line } => {
                    Values::Text(codes.clone(), dict.clone(), *first_text_line)
                }
            };
            (name.clone(), values)
        })
        .collect();
    Ok((ds.row_count(), columns))
}

fn split(opts: Options, chunk_bytes: usize) -> Options {
    Options { threads: 4, chunk_bytes: Some(chunk_bytes), ..opts }
}

fn same_with(csv: &[u8], opts: impl Fn() -> Options) {
    let expected = snapshot(load(csv, opts()));
    for chunk_bytes in [1, 3, 7, 64, 1024] {
        let actual = snapshot(load(csv, split(opts(), chunk_bytes)));
        assert_eq!(actual, expected, "chunk_bytes {chunk_bytes}: {:?}", String::from_utf8_lossy(csv));
    }
}

fn same(csv: impl AsRef<[u8]>) {
    same_with(csv.as_ref(), Options::default);
}

fn rows(count: usize, terminator: &str) -> String {
    let mut csv = format!("id,name,value{terminator}");
    for i in 0..count {
        csv += &format!("{i},n{},{}.5{terminator}", i % 13, i % 7);
    }
    csv
}

fn chunks_of(csv: &str, chunk_bytes: usize) -> usize {
    load(csv, split(Options::default(), chunk_bytes)).unwrap().parallel_chunks()
}

#[test]
fn default_is_one_thread() {
    assert_eq!(Options::default().threads, 1);
    assert_eq!(load(rows(100, "\n"), Options::default()).unwrap().parallel_chunks(), 0);
}

#[test]
fn small_file_stays_single() {
    let opts = Options { threads: 4, ..Options::default() };
    let ds = load(rows(100, "\n"), opts).unwrap();
    assert_eq!((ds.parallel_chunks(), ds.threads()), (0, 4));
}

#[test]
fn plain_file_is_split() {
    let csv = rows(500, "\n");
    same(&csv);
    assert!(chunks_of(&csv, 256) > 1);
}

#[test]
fn crlf_and_blank_lines_are_split() {
    for terminator in ["\r\n", "\n\n", "\r\n\r\n\n"] {
        let csv = rows(300, terminator);
        same(&csv);
        assert!(chunks_of(&csv, 256) > 1, "{terminator:?}");
    }
}

#[test]
fn stray_quote() {
    let csv = rows(200, "\n").replacen("n5,", "5\" tube,", 1);
    same(csv);
}

#[test]
fn quoted_field_longer_than_a_chunk() {
    let long = "line\r\nanother,\"\"quoted\"\"\n".repeat(100);
    let csv = rows(20, "\n") + &format!("20,\"{long}\",1\n") + "21,end,2\n";
    same(csv);
}

#[test]
fn unclosed_quote() {
    same(rows(100, "\n") + "100,\"open,1\n101,x,2\n");
}

#[test]
fn bom_mid_file() {
    let csv = format!("\u{feff}{}\u{feff}100,x,1\n{}", rows(100, "\n"), "101,y,2\n".repeat(50));
    same(csv);
}

#[test]
fn wrong_field_count() {
    same(rows(100, "\n") + "100,x\n" + &"101,y,2\n".repeat(50));
}

#[test]
fn invalid_utf8_late() {
    let mut csv = rows(100, "\r\n").into_bytes();
    csv.extend_from_slice(b"100,\xff,1\r\n101,y,2\r\n");
    same(csv);
}

#[test]
fn windows_1252() {
    let mut csv = b"cidade;pre\xe7o\n".to_vec();
    for i in 0..200 {
        csv.push(b'S');
        csv.extend_from_slice(b"\xe3o ");
        csv.extend_from_slice(format!("{};{},5\n", i % 9, i).as_bytes());
    }
    same_with(&csv, || Options {
        delimiter: b';',
        decimal: b',',
        encoding: Encoding::Windows1252,
        ..Options::default()
    });
}

#[test]
fn selected_columns() {
    let csv = rows(200, "\n");
    same_with(csv.as_bytes(), || Options {
        columns: Some(vec!["value".into(), "id".into()]),
        ..Options::default()
    });
}

#[test]
fn no_header() {
    let csv = rows(200, "\n");
    same_with(csv.as_bytes(), || Options { header: false, ..Options::default() });
}

#[test]
fn no_quoting() {
    let csv = rows(200, "\n").replace("n3,", "\"n3,");
    same_with(csv.as_bytes(), || Options { quoting: false, ..Options::default() });
}

#[test]
fn text_that_appears_late_keeps_first_appearance_order() {
    let mut csv = rows(100, "\n");
    csv += "x,z,y\n";
    csv += &rows(100, "\n").replace("id,name,value\n", "");
    same(csv);
}

#[test]
fn max_rows_and_later_error() {
    let csv = rows(200, "\n") + "200,x\n";
    same_with(csv.as_bytes(), || Options { max_rows: 190, ..Options::default() });
}

#[test]
fn error_before_max_rows() {
    let csv = rows(10, "\n") + "10,x\n" + &"11,y,2\n".repeat(200);
    same_with(csv.as_bytes(), || Options { max_rows: 190, ..Options::default() });
}

#[test]
fn header_only() {
    same("a,b\n");
    same("a,b");
}

#[test]
fn empty_file() {
    same("");
    same("\n\n\n");
}

#[test]
fn fewer_rows_than_threads() {
    same("a,b\n1,2\n");
}

#[test]
fn random_files() {
    let mut seed = 0x2545_f491u64;
    let mut next = move |limit: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % limit
    };
    let fields = [
        "1", "-2.5", "", "007", "abc", "São", "\"a,b\"", "\"a\nb\"", "\"a\r\n\r\nb\"", "\"\"\"q\"\"\"",
        "5\" tube", "\u{feff}x", "\"\"", " 3 ",
    ];
    for _ in 0..500 {
        let terminator = ["\n", "\r\n", "\n\n"][next(3) as usize];
        let mut csv = format!("a,b,c{terminator}");
        for _ in 0..next(40) {
            let row: Vec<&str> = (0..3).map(|_| fields[next(fields.len() as u64) as usize]).collect();
            csv += &row.join(",");
            // De vez em quando, um erro: largura errada ou aspas abertas.
            match next(200) {
                0 => csv += ",extra",
                1 => csv += "\"open",
                2 => csv += &format!("{terminator}\"open"),
                _ => {}
            }
            csv += terminator;
        }
        same(csv);
    }
}

#[test]
fn blank_lines_longer_than_a_record_limit() {
    // Uma thread recusa o registro depois de 18 MiB de linhas vazias; várias também têm de recusar.
    let mut csv = rows(2, "\n");
    csv += &"\n".repeat(17 * 1024 * 1024);
    csv += "2,n2,2.5\n";
    let expected = snapshot(load(csv.as_str(), Options::default()));
    assert!(expected.is_err());
    let actual = snapshot(load(csv.as_str(), split(Options::default(), 1 << 20)));
    assert_eq!(actual, expected);
}

#[test]
fn quoted_line_breaks_stay_parallel() {
    let mut csv = String::from("id,note\n");
    for i in 0..500 {
        csv += &format!("{i},\"a\nb\"\n");
    }
    same(&csv);
    assert!(chunks_of(&csv, 256) > 1);
}

#[test]
fn windows_1252_and_no_quoting_stay_parallel() {
    let csv = rows(500, "\n");
    let cases = [
        Options { encoding: Encoding::Windows1252, ..Options::default() },
        Options { quoting: false, ..Options::default() },
    ];
    for opts in cases {
        assert!(load(csv.as_str(), split(opts, 256)).unwrap().parallel_chunks() > 1);
    }
}

#[test]
fn record_over_the_limit_with_several_threads() {
    let mut csv = rows(100_000, "\n");
    csv += &format!("1,{},2.5\n", "x".repeat(16 * 1024 * 1024));
    csv += "2,n2,2.5\n";
    let expected = snapshot(load(csv.as_str(), Options::default()));
    assert!(expected.is_err());
    assert_eq!(snapshot(load(csv.as_str(), split(Options::default(), 1 << 20))), expected);
}
