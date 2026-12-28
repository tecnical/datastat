//! Calcular com várias threads tem de dar o mesmo resultado, ou o mesmo erro, que com uma.

mod common;
use common::*;
use datastat_core::{spawned_workers, Dataset, Options};
use std::fmt::Debug;

fn read(csv: &str, threads: usize) -> Dataset {
    load(csv, Options { threads, ..Options::default() }).unwrap()
}

/// O `Debug` de `f64` é exato: textos iguais são resultados iguais bit a bit.
fn same<T: Debug>(csv: &str, analyse: impl Fn(&Dataset) -> T) {
    let expected = format!("{:?}", analyse(&read(csv, 1)));
    for threads in [0, 4] {
        let actual = format!("{:?}", analyse(&read(csv, threads)));
        assert_eq!(actual, expected, "threads {threads}");
    }
}

fn uses_workers<T>(csv: &str, analyse: impl Fn(&Dataset) -> T) {
    let data = read(csv, 4);
    let before = spawned_workers();
    analyse(&data);
    assert!(spawned_workers() > before);
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

const ITEMS: [&str; 6] = ["q0", "q1", "q2", "q3", "q4", "q5"];

fn survey() -> String {
    let mut csv = ITEMS.join(",") + "\n";
    for i in 0..500 {
        let row: Vec<String> = (0..6)
            .map(|j| (((i * 7) % 5 + (i * (j + 3) / 11) % 3 + j) % 5 + 1).to_string())
            .collect();
        csv += &row.join(",");
        csv += "\n";
    }
    csv
}

/// `a` e `b` nunca estão preenchidos na mesma linha.
fn disjoint() -> String {
    let mut csv = String::from("a,b,c\n");
    for i in 0..200 {
        let (value, other) = (i % 4 + 1, (i / 3) % 5 + 1);
        if i < 100 {
            csv += &format!("{value},,{other}\n");
        } else {
            csv += &format!(",{value},{other}\n");
        }
    }
    csv
}

#[test]
fn polychoric_is_the_same_with_threads() {
    for smooth in [true, false] {
        same(&survey(), |d| d.polychoric_matrix(&names(&ITEMS), smooth));
    }
}

#[test]
fn polychoric_with_undefined_pairs_is_the_same() {
    let columns = names(&["a", "b", "c"]);
    let matrix = read(&disjoint(), 1).polychoric_matrix(&columns, true).unwrap();
    assert_eq!(matrix[1][0], None);
    for smooth in [true, false] {
        same(&disjoint(), |d| d.polychoric_matrix(&columns, smooth));
    }
}

#[test]
fn polychoric_uses_workers() {
    uses_workers(&survey(), |d| d.polychoric_matrix(&names(&ITEMS), true));
}
