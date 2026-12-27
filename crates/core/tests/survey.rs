mod common;
use common::load;
use datastat_core::{Dataset, Error, Options};

fn csv(content: &str) -> Dataset {
    load(content, Options::default()).unwrap()
}

fn names(columns: &[&str]) -> Vec<String> {
    columns.iter().map(|c| c.to_string()).collect()
}

fn counts(ds: &Dataset, column: &str) -> Vec<(String, usize)> {
    ds.frequencies(column).unwrap()
}

#[test]
fn frequencies_numeric() {
    let ds = csv("v,o\n2,x\n10,x\n2,x\n,x\n");
    assert_eq!(counts(&ds, "v"), [("2".to_string(), 2), ("10".to_string(), 1)]);
}

#[test]
fn frequencies_text() {
    let ds = csv("v\nb\na\nb\n");
    assert_eq!(counts(&ds, "v"), [("a".to_string(), 1), ("b".to_string(), 2)]);
}

#[test]
fn alpha_known_value() {
    let ds = csv("a,b\n1,2\n2,1\n3,4\n4,3\n");
    let alpha = ds.cronbach_alpha(&names(&["a", "b"])).unwrap().unwrap();
    assert!((alpha - 0.75).abs() < 1e-12, "{alpha}");
}

#[test]
fn alpha_identical_items() {
    let ds = csv("a,b\n1,1\n2,2\n3,3\n");
    let alpha = ds.cronbach_alpha(&names(&["a", "b"])).unwrap().unwrap();
    assert!((alpha - 1.0).abs() < 1e-12, "{alpha}");
}

#[test]
fn alpha_constant_item() {
    let ds = csv("a,b\n1,5\n2,5\n3,5\n");
    let result = ds.cronbach_alpha(&names(&["a", "b"]));
    assert!(matches!(&result, Err(Error::Columns { message }) if message.ends_with(": b")), "{result:?}");
}

#[test]
fn alpha_empty_item() {
    let ds = csv("a,vazia\n1,\n2,\n");
    let result = ds.cronbach_alpha(&names(&["a", "vazia"]));
    assert!(matches!(&result, Err(Error::Columns { message }) if message.contains("vazia")), "{result:?}");
}

#[test]
fn alpha_without_total_variance_is_none() {
    let ds = csv("a,b\n1,3\n2,2\n3,1\n");
    assert_eq!(ds.cronbach_alpha(&names(&["a", "b"])).unwrap(), None);
}

#[test]
fn alpha_without_common_rows_is_none() {
    let ds = csv("a,b\n1,\n2,\n,1\n,2\n");
    assert_eq!(ds.cronbach_alpha(&names(&["a", "b"])).unwrap(), None);
}

#[test]
fn alpha_needs_two() {
    let ds = csv("a\n1\n2\n");
    assert!(matches!(ds.cronbach_alpha(&names(&["a"])), Err(Error::Columns { .. })));
}
