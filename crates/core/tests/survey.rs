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

fn polychoric(content: &str, columns: &[&str]) -> Result<Vec<Vec<Option<f64>>>, Error> {
    csv(content).polychoric_matrix(&names(columns), true)
}

fn rows(header: &str, lines: &[(&str, usize)]) -> String {
    let body: String = lines.iter().map(|(line, n)| format!("{line}\n").repeat(*n)).collect();
    format!("{header}\n{body}")
}

#[test]
fn polychoric_2x2_exact() {
    // Limiares em zero: P(1,1) = 1/4 + asin(rho)/(2 pi) = 1/3.
    let data = rows("a,b", &[("1,1", 2), ("1,2", 1), ("2,1", 1), ("2,2", 2)]);
    let r = polychoric(&data, &["a", "b"]).unwrap()[0][1].unwrap();
    assert!((r - 0.5).abs() < 1e-6, "{r}");
}

#[test]
fn polychoric_is_symmetric_with_unit_diagonal() {
    let data = "a,b,c\n1,1,2\n2,1,3\n3,2,3\n1,2,1\n2,3,2\n3,3,1\n1,1,1\n3,2,2\n";
    let m = polychoric(data, &["a", "b", "c"]).unwrap();
    for i in 0..3 {
        assert_eq!(m[i][i], Some(1.0));
        for j in 0..3 {
            assert_eq!(m[i][j], m[j][i]);
        }
    }
}

#[test]
fn polychoric_rejects_non_integer() {
    let result = polychoric("a,meio\n1,1\n2,2.5\n", &["a", "meio"]);
    assert!(matches!(&result, Err(Error::Columns { message }) if message.contains("meio")), "{result:?}");
}

#[test]
fn polychoric_rejects_text() {
    let result = polychoric("a,texto\n1,Concordo\n2,Discordo\n", &["a", "texto"]);
    assert!(matches!(&result, Err(Error::NotNumeric { column, .. }) if column == "texto"), "{result:?}");
}

#[test]
fn polychoric_rejects_constant_and_empty_items() {
    for data in ["a,fixo\n1,3\n2,3\n", "a,fixo\n1,\n2,\n"] {
        let result = polychoric(data, &["a", "fixo"]);
        assert!(matches!(&result, Err(Error::Columns { message }) if message.contains("fixo")), "{result:?}");
    }
}

#[test]
fn polychoric_rejects_too_many_categories() {
    let data: String = (1..=9).map(|i| format!("{i},{}\n", i % 2 + 1)).collect();
    let result = polychoric(&format!("idade,b\n{data}"), &["idade", "b"]);
    assert!(
        matches!(&result, Err(Error::Columns { message }) if message.contains('8') && message.contains("idade")),
        "{result:?}"
    );
}

#[test]
fn polychoric_needs_two_distinct_columns() {
    assert!(matches!(polychoric("a\n1\n2\n", &["a", "a"]), Err(Error::Columns { .. })));
}

#[test]
fn polychoric_uneven_maxima() {
    // a vai até 3, b até 2, e ninguém marcou (3, 1).
    let data = rows("a,b", &[("1,1", 4), ("1,2", 1), ("2,1", 2), ("2,2", 3), ("3,2", 3)]);
    let r = polychoric(&data, &["a", "b"]).unwrap()[0][1].unwrap();
    assert!(r > 0.0 && r <= 1.0, "{r}");
}

#[test]
fn polychoric_pair_without_observations_is_none() {
    let data = "a,b\n1,\n2,\n,1\n,2\n";
    let m = polychoric(data, &["a", "b"]).unwrap();
    assert_eq!((m[0][0], m[0][1], m[1][1]), (Some(1.0), None, Some(1.0)));
}

#[test]
fn polychoric_impossible_correction_is_none() {
    // A correção de continuidade faz as proporções acumuladas passarem de 1; o psych falha aqui.
    let data = rows("a,b,c", &[("1,1,1", 5), ("2,2,2", 5), ("3,3,1", 1)]);
    let m = polychoric(&data, &["a", "b", "c"]).unwrap();
    assert_eq!(m[0][1], None);
}

#[test]
fn polychoric_smooths_a_matrix_that_is_not_positive_definite() {
    // Cada par tem as suas linhas: a=b e b=c, mas a contradiz c.
    let data = rows(
        "a,b,c",
        &[("1,1,", 3), ("2,2,", 3), (",1,1", 3), (",2,2", 3), ("1,,2", 3), ("2,,1", 3)],
    );
    let ds = csv(&data);
    let columns = names(&["a", "b", "c"]);
    let raw = ds.polychoric_matrix(&columns, false).unwrap();
    assert!(raw[0][2].unwrap() < -0.99, "{raw:?}");
    let smooth = ds.polychoric_matrix(&columns, true).unwrap();
    assert!(smooth[0][2].unwrap() > -0.9, "{smooth:?}");
    assert_eq!(smooth[0][0], Some(1.0));
}

#[test]
fn polychoric_contradicting_cells_are_not_free() {
    // Associação negativa forte com assimetria: ignorar células de P <= 0 criava um falso ótimo em -1.
    let data = rows(
        "a,b",
        &[("1,1", 168), ("1,2", 123), ("1,3", 8), ("2,1", 121), ("3,1", 11), ("3,3", 1)],
    );
    let r = polychoric(&data, &["a", "b"]).unwrap()[0][1].unwrap();
    // Valor do psych 2.5.6 nesta tabela.
    assert!((r + 0.6961994).abs() < 5e-4, "{r}");
}

#[test]
fn polychoric_correction_reaching_one_is_none() {
    // As duas células zeradas levam o acumulado a exatamente 1: a última categoria fica sem área.
    let data = rows("a,b", &[("1,1", 5), ("2,2", 5), ("3,1", 1)]);
    assert_eq!(polychoric(&data, &["a", "b"]).unwrap()[0][1], None);
}
