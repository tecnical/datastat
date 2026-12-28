mod common;
use common::load;
use datastat_core::{Coefficient, Dataset, Error, Fit, Model, Options};

const A: &str = "x,y,c\n1,2,a\n2,4,a\n3,5,b\n4,8,b\n";

fn csv(content: &str) -> Dataset {
    load(content, Options::default()).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn model(response: &str, terms: &[&str]) -> Model {
    Model { response: response.into(), terms: names(terms), remove_singletons: true, ..Model::default() }
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 1e-10 * expected.abs().max(1.0), "{actual} != {expected}");
}

fn coefficient<'a>(fit: &'a Fit, name: &str) -> &'a Coefficient {
    let all: Vec<&str> = fit.coefficients.iter().map(|c| c.name.as_str()).collect();
    fit.coefficients.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("sem {name}: {all:?}"))
}

fn names_of(fit: &Fit) -> Vec<&str> {
    fit.coefficients.iter().map(|c| c.name.as_str()).collect()
}

fn refused(result: Result<Fit, Error>, contains: &str) {
    match result {
        Err(Error::Columns { message }) => assert!(message.contains(contains), "{message}"),
        other => panic!("esperava erro com {contains}: {other:?}"),
    }
}

#[test]
fn ols_simple() {
    let fit = csv(A).ols(&model("y", &["x"])).unwrap();
    assert_eq!(names_of(&fit), ["(Intercept)", "x"]);
    let i = coefficient(&fit, "(Intercept)");
    assert!(i.estimate.abs() < 1e-12);
    close(i.se.unwrap(), 0.724568837309472);
    let x = coefficient(&fit, "x");
    close(x.estimate, 1.9);
    close(x.se.unwrap(), 0.264575131106459);
    close(x.t.unwrap(), 7.18132498717531);
    close(x.p.unwrap(), 0.0188442189607877);
    assert_eq!((fit.n, fit.missing, fit.clusters, fit.within_r2), (4, 0, None, None));
    close(fit.r2.unwrap(), 0.962666666666667);
    close(fit.adj_r2.unwrap(), 0.944);
}

#[test]
fn ols_log_terms() {
    let ds = csv(&format!("x,y\n1,0\n2,1\n4,2\n8,3\n"));
    let fit = ds.ols(&model("y", &["log(x)"])).unwrap();
    close(coefficient(&fit, "log(x)").estimate, 1.0 / std::f64::consts::LN_2);
    let fit = ds.ols(&model("log(x)", &["y"])).unwrap();
    close(coefficient(&fit, "y").estimate, std::f64::consts::LN_2);
}

#[test]
fn ols_drops_missing_and_nonpositive_log() {
    let ds = csv("x,y\n1,1\n2,3\n4,4\n0,9\n,9\n3,\n");
    let fit = ds.ols(&model("y", &["log(x)"])).unwrap();
    assert_eq!((fit.n, fit.missing), (3, 3));
}

#[test]
fn ols_perfect_fit() {
    let fit = csv("x,y\n1,2\n2,4\n3,6\n").ols(&model("y", &["x"])).unwrap();
    let x = coefficient(&fit, "x");
    close(x.estimate, 2.0);
    assert_eq!((x.se, x.t, x.p), (Some(0.0), None, None));
}

#[test]
fn ols_huge_values() {
    let ds = csv("x,y\n1e200,1\n2e200,2\n3e200,4\n");
    refused(ds.ols(&model("y", &["x"])), "too large");
}

#[test]
fn ols_rejects_repeated_term_and_response_as_term() {
    let ds = csv(A);
    refused(ds.ols(&model("y", &["x", "x"])), "x");
    refused(ds.ols(&model("y", &["x", "y"])), "y");
}

#[test]
fn ols_needs_terms() {
    refused(csv(A).ols(&model("y", &[])), "term");
}

#[test]
fn ols_too_few_observations() {
    refused(csv("x,y\n1,2\n2,5\n").ols(&model("y", &["x"])), "observations");
}

const G: &str = "g,y\na,1\na,3\nb,4\nb,6\nc,10\nc,12\n";

fn estimates(fit: &Fit, expected: &[(&str, f64)]) {
    assert_eq!(names_of(fit), expected.iter().map(|e| e.0).collect::<Vec<_>>());
    for (name, value) in expected {
        close(coefficient(fit, name).estimate, *value);
    }
}

fn with_reference(mut m: Model, column: &str, level: &str) -> Model {
    m.reference.push((column.into(), level.into()));
    m
}

#[test]
fn text_becomes_dummies() {
    let fit = csv(G).ols(&model("y", &["g"])).unwrap();
    estimates(&fit, &[("(Intercept)", 2.0), ("gb", 3.0), ("gc", 9.0)]);
}

#[test]
fn reference_level() {
    let fit = csv(G).ols(&with_reference(model("y", &["g"]), "g", "c")).unwrap();
    estimates(&fit, &[("(Intercept)", 11.0), ("ga", -9.0), ("gb", -6.0)]);
}

#[test]
fn factor_of_numbers_sorts_by_value() {
    let ds = csv("n,y\n1,1\n1,3\n2,4\n2,6\n10,10\n10,12\n");
    let fit = ds.ols(&model("y", &["factor(n)"])).unwrap();
    estimates(&fit, &[("(Intercept)", 2.0), ("n2", 3.0), ("n10", 9.0)]);
}

#[test]
fn reference_unknown_column_or_level() {
    let ds = csv(G);
    refused(ds.ols(&with_reference(model("y", &["g"]), "g", "z")), "z");
    refused(ds.ols(&with_reference(model("y", &["g"]), "h", "a")), "h");
}

#[test]
fn na_level_is_an_error() {
    let ds = csv("x,y\n1,1\nNA,2\n3,5\n4,4\n");
    for result in [ds.ols(&model("y", &["x"])), ds.ols(&model("y", &["log(x)"])), ds.ols(&model("x", &["y"]))] {
        match result {
            Err(Error::Columns { message }) => assert!(message.contains("x") && message.contains("empty"), "{message}"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn text_response_and_log_of_text() {
    let ds = csv(G);
    for m in [model("g", &["y"]), model("y", &["log(g)"])] {
        let result = ds.ols(&m);
        assert!(matches!(&result, Err(Error::NotNumeric { column, .. }) if column == "g"), "{result:?}");
    }
}

#[test]
fn collinear_is_dropped() {
    let fit = csv("x,z,y\n1,2,2\n2,4,4\n3,6,5\n4,8,8\n").ols(&model("y", &["x", "z"])).unwrap();
    assert_eq!(fit.collinear, ["z"]);
    close(coefficient(&fit, "x").estimate, 1.9);
}

#[test]
fn single_level_after_missing() {
    let fit = csv("g,x,y\na,1,2\na,2,4\na,3,5\nb,4,\n").ols(&model("y", &["x", "g"])).unwrap();
    assert_eq!(names_of(&fit), ["(Intercept)", "x"]);
    assert_eq!(fit.n, 3);
    assert_eq!(fit.collinear, ["g"]);
}

#[test]
fn too_many_coefficients() {
    let rows: String = (0..1100).map(|i| format!("g{i},{i}\n")).collect();
    refused(csv(&format!("g,y\n{rows}")).ols(&model("y", &["g"])), "1000");
}

const B: &str = "id,x,y\n1,1,2\n1,2,4\n2,3,10\n2,5,13\n";
const D: &str = "f1,f2,x,y\na,x,1,1\na,x,2,3\na,x,4,4\nb,x,3,9\nb,y,5,9\nc,y,7,9\n";

fn with_effects(mut m: Model, effects: &[&str]) -> Model {
    m.fixed_effects = names(effects);
    m
}

#[test]
fn one_way_fixed_effect() {
    let fit = csv(B).ols(&with_effects(model("y", &["x"]), &["id"])).unwrap();
    assert_eq!(names_of(&fit), ["x"]);
    let x = coefficient(&fit, "x");
    close(x.estimate, 1.6);
    close(x.se.unwrap(), 0.2);
    close(x.p.unwrap(), 0.0791668483211311);
    close(fit.r2.unwrap(), 0.998730158730159);
    close(fit.adj_r2.unwrap(), 0.996190476190476);
    close(fit.within_r2.unwrap(), 0.984615384615385);
}

#[test]
fn singletons_chain() {
    let fit = csv(D).ols(&with_effects(model("y", &["x"]), &["f1", "f2"])).unwrap();
    assert_eq!((fit.n, fit.singletons, fit.missing), (3, 3, 0));
    let x = coefficient(&fit, "x");
    close(x.estimate, 0.928571428571429);
    close(x.se.unwrap(), 0.371153744479045);
    close(x.p.unwrap(), 0.242075436647353);
    close(fit.r2.unwrap(), 0.862244897959184);
}

#[test]
fn keep_singletons() {
    let mut m = with_effects(model("y", &["x"]), &["f1", "f2"]);
    let removed = csv(D).ols(&m).unwrap();
    m.remove_singletons = false;
    let kept = csv(D).ols(&m).unwrap();
    assert_eq!((kept.n, kept.singletons), (6, 0));
    close(coefficient(&kept, "x").estimate, coefficient(&removed, "x").estimate);
}

#[test]
fn combined_effect_matches_concatenated_column() {
    let data = "a,b,ab,x,y\n1,1,11,1,2\n1,1,11,2,3\n1,2,12,3,7\n1,2,12,5,8\n2,1,21,4,4\n2,1,21,6,9\n2,2,22,2,1\n2,2,22,7,5\n";
    let combined = csv(data).ols(&with_effects(model("y", &["x"]), &["a^b"])).unwrap();
    let single = csv(data).ols(&with_effects(model("y", &["x"]), &["ab"])).unwrap();
    close(coefficient(&combined, "x").estimate, coefficient(&single, "x").estimate);
    close(coefficient(&combined, "x").se.unwrap(), coefficient(&single, "x").se.unwrap());
}

#[test]
fn fixed_effect_also_as_term_is_collinear() {
    let fit = csv(B).ols(&with_effects(model("y", &["x", "id"]), &["id"])).unwrap();
    assert_eq!(fit.collinear, ["id"]);
    assert_eq!(names_of(&fit), ["x"]);
}

#[test]
fn all_singletons() {
    refused(csv("id,x,y\n1,1,2\n2,2,4\n3,3,5\n").ols(&with_effects(model("y", &["x"]), &["id"])), "observations");
}

fn clustered(mut m: Model, column: &str) -> Model {
    m.cluster = Some(column.into());
    m
}

#[test]
fn cluster_simple() {
    let fit = csv(A).ols(&clustered(model("y", &["x"]), "c")).unwrap();
    assert_eq!(fit.clusters, Some(2));
    close(coefficient(&fit, "(Intercept)").se.unwrap(), 0.489897948556694);
    let x = coefficient(&fit, "x");
    close(x.se.unwrap(), 0.122474487143001);
    close(x.t.unwrap(), 15.5134350371401);
    close(x.p.unwrap(), 0.0409799775330858);
}

#[test]
fn cluster_nested_fixed_effect() {
    let m = clustered(with_effects(model("y", &["x"]), &["id"]), "id");
    let fit = csv(B).ols(&m).unwrap();
    let x = coefficient(&fit, "x");
    close(x.se.unwrap(), 0.195959179422654);
    close(x.p.unwrap(), 0.0775833031990963);
}

#[test]
fn cluster_rows_missing() {
    let ds = csv("x,y,c\n1,2,a\n2,4,a\n3,5,b\n4,8,b\n5,9,\n");
    let fit = ds.ols(&clustered(model("y", &["x"]), "c")).unwrap();
    assert_eq!((fit.n, fit.missing), (4, 1));
}

#[test]
fn cluster_single_group() {
    let ds = csv("x,y,grupo\n1,2,a\n2,4,a\n3,5,a\n");
    refused(ds.ols(&clustered(model("y", &["x"]), "grupo")), "grupo");
}

#[test]
fn split_matches_filtered() {
    let data = "s,x,y\nb,1,2\nb,2,4\nb,3,5\nb,4,8\na,1,1\na,2,3\na,3,2\n,9,9\n";
    let split = csv(data).ols_split("s", &model("y", &["x"]), 100).unwrap();
    let keys: Vec<&str> = split.iter().map(|g| g.0.as_str()).collect();
    assert_eq!(keys, ["a", "b"]);
    for (key, filtered) in [("a", "x,y\n1,1\n2,3\n3,2\n"), ("b", "x,y\n1,2\n2,4\n3,5\n4,8\n")] {
        let alone = csv(filtered).ols(&model("y", &["x"])).unwrap();
        let group = split.iter().find(|g| g.0 == key).unwrap().1.as_ref().unwrap();
        assert_eq!((group.n, group.missing), (alone.n, 0));
        close(coefficient(group, "x").estimate, coefficient(&alone, "x").estimate);
        close(coefficient(group, "x").se.unwrap(), coefficient(&alone, "x").se.unwrap());
    }
}

#[test]
fn split_bad_group_does_not_abort() {
    let ds = csv("s,x,y\n1,1,2\n1,2,4\n1,3,5\n2,1,1\n");
    let split = ds.ols_split("s", &model("y", &["x"]), 100).unwrap();
    assert!(split[0].1.is_ok());
    assert!(matches!(&split[1].1, Err(Error::Columns { message }) if message.contains("observations")));
}

#[test]
fn split_call_errors_abort() {
    let ds = csv("s,x,y,t\na,1,2,u\na,2,4,v\n");
    for m in [model("y", &["zz"]), model("t", &["x"]), model("y", &[]), model("y", &["log(t)"])] {
        assert!(ds.ols_split("s", &m, 100).is_err(), "{:?}", m.terms);
    }
    assert!(ds.ols_split("zz", &model("y", &["x"]), 100).is_err());
    assert!(ds.ols_split("s", &clustered(model("y", &["x"]), "zz"), 100).is_err());
    assert!(ds.ols_split("s", &with_effects(model("y", &["x"]), &["zz"]), 100).is_err());
}

#[test]
fn split_respects_max_groups() {
    let ds = csv("s,x,y\na,1,2\nb,2,4\n");
    assert!(matches!(ds.ols_split("s", &model("y", &["x"]), 1), Err(Error::Columns { message }) if message.contains("maxGroups")));
}

#[test]
fn collinear_up_to_rounding_is_dropped() {
    // x * 60 não é exato em binário; o fixest mantém a coluna com erro padrão sem sentido.
    let ds = csv("x,z,y\n12.3,738.0000000000001,2\n4.1,246,4\n7.7,462,5\n0.3,18,8\n9.9,594,3\n");
    let fit = ds.ols(&model("y", &["x", "z"])).unwrap();
    assert_eq!(fit.collinear, ["z"]);
}

#[test]
fn large_level_column_is_not_collinear_with_fixed_effects() {
    let mut data = String::from("escola,ano,ano2,q,y\n");
    for (school, name) in ["a", "b", "c", "d"].iter().enumerate() {
        for year in 2019..=2023u32 {
            let q = (year as i64 - 2021).pow(2);
            let y = (school * 3) as i64 + q * 2 + (year as i64 * 7 + school as i64 * 5) % 4;
            data.push_str(&format!("{name},{year},{},{q},{y}\n", year * year));
        }
    }
    let ds = csv(&data);
    let fit = ds.ols(&with_effects(model("y", &["ano", "ano2"]), &["escola"])).unwrap();
    assert!(fit.collinear.is_empty(), "{:?}", fit.collinear);
    let centred = ds.ols(&with_effects(model("y", &["ano", "q"]), &["escola"])).unwrap();
    let (got, want) = (coefficient(&fit, "ano2"), coefficient(&centred, "q"));
    assert!((got.estimate - want.estimate).abs() < 1e-6 * want.estimate.abs(), "{} {}", got.estimate, want.estimate);
    let (got, want) = (got.se.unwrap(), want.se.unwrap());
    assert!((got - want).abs() < 1e-6 * want, "{got} {want}");
}

#[test]
fn coefficient_names_cannot_clash() {
    let ds = csv("q,q2,y\n1,5,2\n2,3,4\n3,8,5\n1,1,3\n2,9,9\n3,2,4\n");
    refused(ds.ols(&model("y", &["factor(q)", "q2"])), "q2");
}

#[test]
fn repeated_fixed_effect_is_refused() {
    let ds = csv(B);
    refused(ds.ols(&with_effects(model("y", &["x"]), &["id", "id"])), "id");
    refused(ds.ols(&with_effects(model("y", &["x"]), &["id^x", "x ^ id"])), "repeated");
}

#[test]
fn response_cannot_be_factor_or_term() {
    refused(csv(A).ols(&model("factor(y)", &["x"])), "factor(y)");
    refused(csv(A).ols(&model("y", &["x", "factor(y)"])), "factor(y)");
}

/// A média de dez vezes 0,1 não é 0,1: a variação que sobra é só arredondamento.
#[test]
fn ols_constant_response_has_no_r2() {
    let mut data = String::from("y,x\n");
    for i in 0..10 {
        data += &format!("0.1,{i}\n");
    }
    let fit = csv(&data).ols(&model("y", &["x"])).unwrap();
    assert_eq!((fit.r2, fit.adj_r2), (None, None));
}

/// Cada grupo de `olsSplit` é a regressão só com as linhas dele, inclusive quando as categorias
/// têm muito mais níveis no arquivo inteiro do que no grupo.
#[test]
fn ols_split_matches_ols_of_each_group() {
    let header = "s,y,x,c\n";
    let row = |i: usize| {
        let x = if i % 31 == 0 { String::new() } else { ((i * 37) % 101).to_string() };
        format!("{},{},{x},n{:03}\n", i % 20, (i * 13) % 17, (i % 20) * 10 + i % 3)
    };
    let all = header.to_string() + &(0..600).map(row).collect::<String>();
    let mut with_cluster = model("y", &["x"]);
    with_cluster.cluster = Some("c".into());
    let mut with_effect = model("y", &["x"]);
    with_effect.fixed_effects = names(&["c"]);
    for m in [model("y", &["x", "c"]), with_cluster, with_effect] {
        let split = csv(&all).ols_split("s", &m, 100).unwrap();
        assert_eq!(split.len(), 20);
        for (group, (key, fit)) in split.into_iter().enumerate() {
            assert_eq!(key, group.to_string());
            let rows = (0..600).filter(|i| i % 20 == group).map(row).collect::<String>();
            let alone = csv(&(header.to_string() + &rows)).ols(&m);
            assert_eq!(format!("{fit:?}"), format!("{alone:?}"), "grupo {group}");
        }
    }
}
