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
