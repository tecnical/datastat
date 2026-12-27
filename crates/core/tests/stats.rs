mod common;
use common::load;
use datastat_core::{Error, Options};

fn close(actual: Option<f64>, expected: f64) {
    let actual = actual.expect("esperava um valor");
    assert!((actual - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{actual} != {expected}");
}

#[test]
fn describe_basic() {
    let ds = load("v,o\n1,a\n2,a\n3,a\n4,a\n,a\n", Options::default()).unwrap();
    let d = ds.describe("v").unwrap();
    assert_eq!((d.count, d.missing), (4, 1));
    close(d.mean, 2.5);
    close(d.std, 1.2909944487358056);
    close(d.min, 1.0);
    close(d.q1, 1.75);
    close(d.median, 2.5);
    close(d.q3, 3.25);
    close(d.max, 4.0);
}

#[test]
fn describe_single_value() {
    let d = load("v\n5\n", Options::default()).unwrap().describe("v").unwrap();
    close(d.mean, 5.0);
    close(d.q1, 5.0);
    assert_eq!(d.std, None);
}

#[test]
fn describe_empty() {
    let d = load("v\n", Options::default()).unwrap().describe("v").unwrap();
    assert_eq!(d.count, 0);
    assert_eq!((d.mean, d.min, d.median), (None, None, None));
}

#[test]
fn describe_text_column() {
    let ds = load("v\n1\nabc\n", Options::default()).unwrap();
    let err = ds.describe("v").unwrap_err();
    assert!(matches!(&err, Error::NotNumeric { column, line: 3 } if column == "v"), "{err:?}");
}

#[test]
fn group_by_basic() {
    let ds = load("k,v\nb,2\na,1\nb,4\n,9\nc,\n", Options::default()).unwrap();
    let g = ds.group_by("k", "v").unwrap();
    let keys: Vec<&str> = g.iter().map(|g| g.key.as_str()).collect();
    assert_eq!(keys, ["a", "b", "c"]);
    assert_eq!((g[0].count, g[0].sum), (1, 1.0));
    assert_eq!((g[1].count, g[1].sum), (2, 6.0));
    close(g[1].mean, 3.0);
    close(g[1].min, 2.0);
    close(g[1].max, 4.0);
    assert_eq!((g[2].count, g[2].sum, g[2].mean), (0, 0.0, None));
}

#[test]
fn group_by_numeric_key_sorts_by_number() {
    let ds = load("k,v\n10,1\n2,1\n,1\n10,1\n", Options::default()).unwrap();
    let g = ds.group_by("k", "v").unwrap();
    let got: Vec<(&str, usize)> = g.iter().map(|g| (g.key.as_str(), g.count)).collect();
    assert_eq!(got, [("2", 1), ("10", 2)]);
}

#[test]
fn correlation_perfect() {
    let ds = load("x,y\n1,2\n2,4\n3,6\n,100\n", Options::default()).unwrap();
    close(ds.correlation("x", "y").unwrap(), 1.0);
}

#[test]
fn correlation_constant() {
    let ds = load("x,y\n1,5\n2,5\n3,5\n", Options::default()).unwrap();
    assert_eq!(ds.correlation("x", "y").unwrap(), None);
    let r = ds.linear_regression("x", "y").unwrap();
    close(r.slope, 0.0);
    assert_eq!(r.r2, None);
}

#[test]
fn regression_line() {
    let ds = load("x,y\n1,3\n2,5\n3,7\n", Options::default()).unwrap();
    let r = ds.linear_regression("x", "y").unwrap();
    close(r.slope, 2.0);
    close(r.intercept, 1.0);
    close(r.r2, 1.0);
}

#[test]
fn unknown_column() {
    let ds = load("v\n1\n", Options::default()).unwrap();
    assert!(matches!(ds.describe("nao"), Err(Error::UnknownColumn(c)) if c == "nao"));
}

#[test]
fn constant_decimal_column_has_no_slope() {
    let ds = load("x,y\n0.1,1\n0.1,2\n0.1,4\n", Options::default()).unwrap();
    let r = ds.linear_regression("x", "y").unwrap();
    assert_eq!((r.slope, r.intercept, r.r2), (None, None, None));
    assert_eq!(ds.correlation("x", "y").unwrap(), None);
    assert_eq!(ds.correlation("y", "x").unwrap(), None);
}

#[test]
fn correlation_never_leaves_the_valid_range() {
    for factor in [0.1, 0.7, 1.1, 3.3, -0.3, -1.7] {
        let rows: String = (1..200).map(|i| format!("{},{}\n", i as f64 * 0.1, i as f64 * 0.1 * factor)).collect();
        let ds = load(format!("x,y\n{rows}"), Options::default()).unwrap();
        let r = ds.correlation("x", "y").unwrap().unwrap();
        assert!((-1.0..=1.0).contains(&r), "fator {factor}: {r}");
    }
}

fn names(columns: &[&str]) -> Vec<String> {
    columns.iter().map(|c| c.to_string()).collect()
}

#[test]
fn matrix_matches_pairwise() {
    let ds = load("a,b,c\n1,2,7\n2,1,7\n3,4,7\n4,3,7\n", Options::default()).unwrap();
    let m = ds.correlation_matrix(&names(&["a", "b", "c"])).unwrap();
    assert_eq!(m[0][0], Some(1.0));
    assert_eq!(m[0][1], ds.correlation("a", "b").unwrap());
    close(m[0][1], 0.6);
    assert_eq!(m[1][0], m[0][1]);
    assert_eq!((m[0][2], m[2][0], m[2][2]), (None, None, None));
}

#[test]
fn matrix_needs_two_distinct_columns() {
    let ds = load("a\n1\n2\n", Options::default()).unwrap();
    for columns in [&["a"][..], &["a", "a"], &[]] {
        let result = ds.correlation_matrix(&names(columns));
        assert!(matches!(result, Err(Error::Columns { .. })), "{columns:?}: {result:?}");
    }
}

#[test]
fn overflowing_values_give_no_result() {
    // x estoura a soma dos quadrados: sem guarda sairia NaN (contra x) ou 0 (contra y).
    let ds = load("x,y\n1e200,1\n2e200,2\n3e200,4\n", Options::default()).unwrap();
    assert_eq!(ds.correlation("x", "x").unwrap(), None);
    assert_eq!(ds.correlation("x", "y").unwrap(), None);
    let r = ds.linear_regression("y", "x").unwrap();
    assert_eq!((r.slope, r.intercept, r.r2), (None, None, None));
}

#[test]
fn large_but_representable_values_keep_r2() {
    // sxx * syy estoura, mas cada soma cabe em um f64.
    let ds = load("x,y\n1e100,1e100\n2e100,2e100\n3e100,3e100\n", Options::default()).unwrap();
    close(ds.linear_regression("x", "y").unwrap().r2, 1.0);
}
