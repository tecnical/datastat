//! Regressão linear com os números do `fixest::feols`.

mod absorb;
mod design;
mod solve;
mod vcov;

use crate::load::{Dataset, Error};
use crate::threads::{self, Budget};
use design::{fail, Regressor};
use solve::{dot, least_squares};
use statrs::distribution::{ContinuousCDF, StudentsT};
use std::collections::HashSet;

/// Uma coluna de texto com milhares de níveis passada como termo não deve consumir a memória.
const MAX_COEFFICIENTS: usize = 1000;
/// Linhas × colunas da matriz de regressão (8 bytes por valor, fora do `memory_limit` do PHP).
const MAX_VALUES: usize = 200_000_000;
/// Fração da norma original que sobra de uma coluna dependente. Depois de absorver
/// efeitos fixos sobra o erro da iteração, por isso o limite é o do `fixest`.
const COLLINEAR: f64 = 1e-14;
const COLLINEAR_ABSORBED: f64 = 1e-10;
/// Soma dos quadrados dos resíduos, relativa à da resposta, que é só arredondamento.
const PERFECT_FIT: f64 = 1e-24;

/// O que estimar.
#[derive(Default)]
pub struct Model {
    pub response: String,
    pub terms: Vec<String>,
    pub fixed_effects: Vec<String>,
    pub cluster: Option<String>,
    /// (coluna, nível de referência)
    pub reference: Vec<(String, String)>,
    pub remove_singletons: bool,
}

#[derive(Debug)]
pub struct Coefficient {
    pub name: String,
    pub estimate: f64,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug)]
pub struct Fit {
    pub coefficients: Vec<Coefficient>,
    pub n: usize,
    pub r2: Option<f64>,
    pub adj_r2: Option<f64>,
    pub within_r2: Option<f64>,
    pub clusters: Option<usize>,
    pub missing: usize,
    pub singletons: usize,
    pub collinear: Vec<String>,
}

/// Resultado de cada subgrupo, com a chave.
pub type Split = Vec<(String, Result<Fit, Error>)>;

impl Dataset {
    pub fn ols(&self, model: &Model) -> Result<Fit, Error> {
        fit(self, model, vec![true; self.row_count()], self.threads())
    }

    /// A mesma regressão para cada valor de `split`, na ordem de `group_by`.
    /// Um subgrupo que não pode ser estimado traz o erro dele sem derrubar os outros.
    pub fn ols_split(&self, split: &str, model: &Model, max_groups: usize) -> Result<Split, Error> {
        self.ols_split_within(split, model, max_groups, MAX_VALUES)
    }

    /// `limit` é o orçamento de valores dos grupos que rodam ao mesmo tempo.
    fn ols_split_within(
        &self,
        split: &str,
        model: &Model,
        max_groups: usize,
        limit: usize,
    ) -> Result<Split, Error> {
        let mut used = vec![true; self.row_count()];
        check(self, model, &used)?;
        design::reject_na(self, split, &used)?;
        design::require(&mut used, self, &design::parse_column(split))?;
        let rows: Vec<usize> = (0..used.len()).filter(|&i| used[i]).collect();
        let levels = design::levels(self, split, &rows)?;
        let groups = levels.labels.len();
        if groups > max_groups {
            return Err(fail(format!("{groups} groups exceed maxGroups ({max_groups})")));
        }
        let mut members = vec![Vec::new(); groups];
        rows.iter().zip(&levels.codes).for_each(|(&row, &group)| members[group].push(row));
        // Os grupos que rodam ao mesmo tempo dividem o limite de valores de uma regressão.
        let width = width(self, model, &rows)?;
        let budget = Budget::new(limit);
        let inner = if groups > 1 { 1 } else { self.threads() };
        let fits = threads::map(members, self.threads(), |rows| {
            let _permit = budget.acquire(rows.len().saturating_mul(width));
            let mut used = vec![false; self.row_count()];
            rows.iter().for_each(|&row| used[row] = true);
            fit(self, model, used, inner)
        })?;
        Ok(levels.labels.into_iter().zip(fits).collect())
    }
}

fn effect_columns(model: &Model) -> Vec<&str> {
    model.fixed_effects.iter().flat_map(|e| e.split('^')).map(str::trim).collect()
}

/// Erros da chamada em si: valem para o modelo todo, não para um subgrupo.
fn check(data: &Dataset, model: &Model, used: &[bool]) -> Result<(), Error> {
    if model.terms.is_empty() {
        return Err(fail("at least one term is required"));
    }
    let response = design::parse(&model.response);
    let terms: Vec<design::Term> = model.terms.iter().map(|t| design::parse(t)).collect();
    let mut seen = HashSet::from([model.response.as_str()]);
    if let Some(repeated) = model.terms.iter().find(|t| !seen.insert(t.as_str())) {
        return Err(fail(format!("repeated term or response used as term: {repeated}")));
    }
    if response.kind == design::Kind::Factor {
        return Err(fail(format!("the response cannot be a factor: {}", model.response)));
    }
    if let Some(term) = terms.iter().find(|t| t.column == response.column) {
        return Err(fail(format!("response used as term: {}", term.name)));
    }
    let mut seen = HashSet::new();
    for spec in &model.fixed_effects {
        let mut parts: Vec<&str> = spec.split('^').map(str::trim).collect();
        parts.sort_unstable();
        if !seen.insert(parts) {
            return Err(fail(format!("repeated fixed effect: {spec}")));
        }
    }
    let effect_columns: Vec<&str> =
        model.fixed_effects.iter().flat_map(|e| e.split('^')).map(str::trim).collect();
    let grouping = effect_columns.iter().copied().chain(model.cluster.as_deref());
    for column in terms.iter().chain([&response]).map(|t| t.column).chain(grouping) {
        design::reject_na(data, column, used)?;
    }
    for (column, _) in &model.reference {
        let applies = terms
            .iter()
            .filter(|t| t.column == column)
            .map(|t| t.categorical(data))
            .collect::<Result<Vec<_>, _>>()?;
        if !applies.contains(&true) {
            return Err(fail(format!("reference for {column}, which is not a categorical term")));
        }
    }
    // A resposta tem que ser numérica; um termo de texto vira categorias.
    data.numeric(response.column)?;

    for term in &terms {
        if !term.categorical(data)? {
            data.numeric(term.column)?;
        }
    }
    let grouping = effect_columns.into_iter().chain(model.cluster.as_deref());
    for column in grouping {
        data.column(column)?;
    }
    Ok(())
}

/// Estima usando só as linhas marcadas em `used`.
fn fit(
    data: &Dataset,
    model: &Model,
    mut used: Vec<bool>,
    threads: usize,
) -> Result<Fit, Error> {
    check(data, model, &used)?;
    let response = design::parse(&model.response);
    let terms: Vec<design::Term> = model.terms.iter().map(|t| design::parse(t)).collect();
    let effect_columns = effect_columns(model);
    let candidates = used.iter().filter(|u| **u).count();
    for term in terms.iter().chain([&response]) {
        design::require(&mut used, data, term)?;
    }
    for &column in &effect_columns {
        design::require(&mut used, data, &design::parse_column(column))?;
    }
    if let Some(cluster) = &model.cluster {
        design::require(&mut used, data, &design::parse_column(cluster))?;
    }
    let mut rows: Vec<usize> = (0..used.len()).filter(|&i| used[i]).collect();
    let missing = candidates - rows.len();

    let mut effects = model
        .fixed_effects
        .iter()
        .map(|spec| absorb::effect(data, spec, &rows))
        .collect::<Result<Vec<_>, _>>()?;
    let mut singletons = 0;
    if model.remove_singletons && !effects.is_empty() {
        let keep = absorb::without_singletons(&effects, rows.len());
        effects = absorb::restrict(&effects, &keep);
        let before = rows.len();
        rows = rows.iter().zip(&keep).filter(|(_, &k)| k).map(|(&r, _)| r).collect();
        singletons = before - rows.len();
    }
    let n = rows.len();
    if n == 0 {
        return Err(fail("no observations left"));
    }

    let y_all = data.numeric(response.column)?;
    let y: Vec<f64> = rows.iter().map(|&r| response.value(y_all[r])).collect();
    let mut regressors = Vec::new();
    let mut single_level = Vec::new();
    if effects.is_empty() {
        regressors.push(Regressor { name: "(Intercept)".into(), values: vec![1.0; n] });
    }
    for term in &terms {
        let reference =
            model.reference.iter().find(|(c, _)| c == term.column).map(|(_, level)| level.as_str());
        let room = room(n, regressors.len());
        let columns = design::regressors(data, term, &rows, reference, room)?;
        // Categoria com um nível só não gera coluna: informada como descartada.
        if columns.is_empty() {
            single_level.push(term.name.to_string());
        }
        regressors.extend(columns);
    }
    let mut seen = HashSet::new();
    if let Some(repeated) = regressors.iter().find(|r| !seen.insert(r.name.as_str())) {
        return Err(fail(format!(
            "two coefficients are named {}: rename one of the columns",
            repeated.name
        )));
    }
    let (names, mut columns): (Vec<String>, Vec<Vec<f64>>) =
        regressors.into_iter().map(|r| (r.name, r.values)).unzip();
    let mut scales: Vec<f64> = columns.iter().map(|c| dot(c, c)).collect();
    let y_squares = dot(&y, &y);
    if !scales.iter().chain([&y_squares]).all(|v| v.is_finite()) {
        return Err(fail("values too large to be used in a regression"));
    }

    let mean = y.iter().sum::<f64>() / n as f64;
    let tss: f64 = y.iter().map(|v| (v - mean) * (v - mean)).sum();
    let (within, tolerance) = if effects.is_empty() {
        (y, COLLINEAR)
    } else {
        // Uma coluna por item, e a resposta por último. Centradas antes: uma coluna de nível
        // alto (ano²) não pode parecer colinear, nem afrouxar o limite de convergência.
        columns.push(y);
        let done = threads::try_map(columns, threads, |column| {
            let centred = centre(&column);
            drop(column);
            Ok((dot(&centred, &centred), absorb::absorb(&centred, &effects)?))
        })?;
        (scales, columns) = done.into_iter().unzip();
        scales.pop();
        let Some(response) = columns.pop() else {
            return Err(Error::Internal("the response was not absorbed".into()));
        };
        (response, COLLINEAR_ABSORBED)
    };

    let solution = least_squares(columns, &scales, &within, tolerance);
    // Os níveis dos efeitos fixos, menos as redundâncias, também são parâmetros.
    let absorbed = if effects.is_empty() {
        0
    } else {
        effects.iter().map(|e| e.levels).sum::<usize>() - (effects.len() - 1)
    };
    let parameters = solution.kept.len() + absorbed;
    if n <= parameters {
        return Err(fail(format!("{n} observations are not enough for {parameters} parameters")));
    }
    let mut residuals = solution.residuals.clone();
    let mut ssr = dot(&residuals, &residuals);
    if ssr <= PERFECT_FIT * y_squares {
        ssr = 0.0;
        residuals.fill(0.0);
    }
    let r2 = (tss > 0.0).then(|| 1.0 - ssr / tss);
    let freedom = (n - parameters) as f64;
    let adj_r2 = r2.map(|r2| 1.0 - (1.0 - r2) * (n - 1) as f64 / freedom);

    let (variances, clusters): (Vec<f64>, Option<usize>) = match &model.cluster {
        Some(cluster) => {
            let v = vcov::clustered(data, model, cluster, &rows, &effects, &solution, &residuals)?;
            (v.variances, Some(v.groups))
        }
        None => {
            let sigma2 = ssr / freedom;
            let variances = (0..solution.kept.len())
                .map(|at| sigma2 * solution.r_inverse.row(at).iter().map(|v| v * v).sum::<f64>())
                .collect();
            (variances, None)
        }
    };
    let degrees = clusters.map_or(freedom, |groups| (groups - 1) as f64);
    let student = StudentsT::new(0.0, 1.0, degrees).map_err(|e| fail(e.to_string()))?;
    let coefficients = solution
        .kept
        .iter()
        .zip(&solution.beta)
        .zip(variances)
        .map(|((&column, &beta), variance)| {
            coefficient(names[column].clone(), beta, variance, &student)
        })
        .collect();
    let within_tss = dot(&within, &within);
    let within_r2 =
        (!effects.is_empty() && within_tss > PERFECT_FIT * y_squares).then(|| 1.0 - ssr / within_tss);
    let collinear = single_level
        .into_iter()
        .chain((0..names.len()).filter(|i| !solution.kept.contains(i)).map(|i| names[i].clone()))
        .collect();

    Ok(Fit {
        coefficients,
        n,
        r2,
        adj_r2,
        within_r2,
        clusters,
        missing,
        singletons,
        collinear,
    })
}

/// Teto de colunas da matriz de um grupo, contando a resposta e o intercepto.
/// Um termo categórico vale seus níveis em todas as linhas, menos a referência: nenhum grupo
/// tem mais que isso. É um teto folgado: uma categoria com muitos níveis no arquivo e poucos
/// em cada grupo faz os grupos grandes rodarem um de cada vez, sem mudar o resultado.
fn width(data: &Dataset, model: &Model, rows: &[usize]) -> Result<usize, Error> {
    let mut columns = 2;
    for term in model.terms.iter().map(|t| design::parse(t)) {
        columns += if term.categorical(data)? {
            let mut used = vec![false; data.row_count()];
            rows.iter().for_each(|&row| used[row] = true);
            design::require(&mut used, data, &term)?;
            let filled: Vec<usize> = rows.iter().copied().filter(|&row| used[row]).collect();
            design::levels(data, term.column, &filled)?.labels.len().saturating_sub(1)
        } else {
            1
        };
    }
    Ok(columns.min(MAX_COEFFICIENTS + 1))
}

/// Quantas colunas ainda cabem na matriz, dadas as linhas e as já usadas.
fn room(rows: usize, used: usize) -> usize {
    MAX_COEFFICIENTS.min(MAX_VALUES / rows.max(1)).saturating_sub(used)
}

fn centre(values: &[f64]) -> Vec<f64> {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    values.iter().map(|v| v - mean).collect()
}

fn coefficient(name: String, estimate: f64, variance: f64, student: &StudentsT) -> Coefficient {
    let se = Some(variance.sqrt()).filter(|s| s.is_finite());
    let t = se.filter(|s| *s > 0.0).map(|s| estimate / s).filter(|t| t.is_finite());
    let p = t.map(|t| 2.0 * student.cdf(-t.abs()));
    Coefficient { name, estimate, se, t, p }
}

#[cfg(test)]
mod tests {
    #[test]
    fn width_counts_categories() {
        let path = std::env::temp_dir().join(format!("datastat-width-{}.csv", std::process::id()));
        std::fs::write(&path, "y,x,c\n1,1,a\n2,2,b\n3,3,c\n4,4,d\n").unwrap();
        let data = super::Dataset::from_path(&path, &Default::default()).unwrap();
        std::fs::remove_file(&path).unwrap();
        let model = super::Model {
            response: "y".into(),
            terms: vec!["x".into(), "c".into()],
            ..Default::default()
        };
        // Resposta, intercepto, x e três dos quatro níveis de c.
        assert_eq!(super::width(&data, &model, &[0, 1, 2, 3]).unwrap(), 6);
    }

    #[test]
    fn ols_split_with_a_tiny_budget_is_the_same() {
        let mut csv = String::from("s,y,x\n");
        for i in 0..400 {
            csv += &format!("{},{},{}\n", i % 20, (i * 13) % 17, (i * 37) % 101);
        }
        let path = std::env::temp_dir().join(format!("datastat-budget-{}.csv", std::process::id()));
        std::fs::write(&path, csv).unwrap();
        let options = crate::load::Options { threads: 4, ..Default::default() };
        let data = super::Dataset::from_path(&path, &options).unwrap();
        std::fs::remove_file(&path).unwrap();
        let model =
            super::Model { response: "y".into(), terms: vec!["x".into()], ..Default::default() };
        let expected = format!("{:?}", data.ols_split("s", &model, 100).unwrap());
        // Todo grupo passa do limite: cada um entra sozinho.
        let actual = format!("{:?}", data.ols_split_within("s", &model, 100, 1).unwrap());
        assert_eq!(actual, expected);
    }

    #[test]
    fn room_shrinks_with_the_number_of_rows() {
        assert_eq!(super::room(1_000, 0), 1000);
        assert_eq!(super::room(500_000, 0), 400);
        assert_eq!(super::room(500_000, 400), 0);
        assert_eq!(super::room(0, 0), 1000);
    }
}
