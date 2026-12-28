//! Calcular com várias threads tem de dar o mesmo resultado, ou o mesmo erro, que com uma.

mod common;
use common::*;
use datastat_core::{spawned_workers, Dataset, Model, Options};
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

/// Painel com dois efeitos fixos cruzados, categoria, cluster, vazios e singletons.
fn panel() -> String {
    let mut csv = String::from("y,x,cat,f1,f2,cl\n");
    for i in 0..4000usize {
        let x = ((i * 37) % 101) as f64 / 10.0;
        let noise = ((i * 13) % 17) as f64 / 7.0;
        let y = 0.5 * x + (i % 7) as f64 * 0.3 + (i % 97 % 5) as f64 * 0.2 + noise;
        let x = if i % 211 == 0 { String::new() } else { x.to_string() };
        let f1 = if i % 503 == 0 { format!("u{i}") } else { format!("a{}", i % 97) };
        csv += &format!("{y},{x},c{},{f1},b{},g{}\n", i % 4, (i * 31) % 53, i % 40);
    }
    csv
}

fn panel_model(effects: &[&str], cluster: Option<&str>) -> Model {
    Model {
        response: "y".into(),
        terms: names(&["x", "cat"]),
        fixed_effects: names(effects),
        cluster: cluster.map(String::from),
        remove_singletons: true,
        ..Model::default()
    }
}

#[test]
fn ols_with_fixed_effects_is_the_same_with_threads() {
    let csv = panel();
    let fit = read(&csv, 1).ols(&panel_model(&["f1", "f2"], Some("cl"))).unwrap();
    assert!(fit.singletons > 0 && fit.missing > 0);
    for effects in [vec!["f1"], vec!["f1", "f2"]] {
        for cluster in [None, Some("cl")] {
            same(&csv, |d| d.ols(&panel_model(&effects, cluster)));
        }
    }
}

#[test]
fn ols_uses_workers() {
    uses_workers(&panel(), |d| d.ols(&panel_model(&["f1", "f2"], None)));
}

#[test]
fn tiny_data_with_all_threads() {
    let csv = "y,x,cat\n1,1,a\n2,2,a\n4,3,b\n5,5,b\n";
    same(csv, |d| d.ols(&panel_model(&["cat"], None)));
}

/// 300 grupos de tamanhos variados e mais 20 de uma linha só, que não podem ser estimados.
fn groups() -> String {
    let mut csv = String::from("s,y,x,cat,h\n");
    for i in 0..3000usize {
        let group = (i * i + i / 7) % 300;
        let x = ((i * 37) % 101) as f64 / 10.0;
        let y = 0.5 * x + (i % 3) as f64 + ((i * 13) % 17) as f64 / 7.0;
        let x = if i % 97 == 0 { String::new() } else { x.to_string() };
        let h = if i % 89 == 0 { format!("u{i}") } else { format!("h{}", i % 3) };
        csv += &format!("{group},{y},{x},c{},{h}\n", i % 4);
    }
    for k in 0..20 {
        csv += &format!("{},1,2,c0,h0\n", 1000 + k);
    }
    csv
}

#[test]
fn ols_split_is_the_same_with_threads() {
    let csv = groups();
    let model = panel_model(&["h"], None);
    let split = read(&csv, 1).ols_split("s", &model, 1000).unwrap();
    assert!(split.iter().any(|(_, fit)| fit.is_ok()));
    assert!(split.iter().any(|(_, fit)| fit.is_err()));
    same(&csv, |d| d.ols_split("s", &model, 1000));
}

#[test]
fn ols_split_uses_workers() {
    uses_workers(&groups(), |d| d.ols_split("s", &panel_model(&["h"], None), 1000));
}

#[test]
fn one_group_is_the_same_with_threads() {
    let csv = "s,y,x,cat\nk,1,1,a\nk,2,2,a\nk,4,3,b\nk,5,5,b\nk,7,6,a\n";
    same(csv, |d| d.ols_split("s", &panel_model(&["cat"], None), 10));
}
