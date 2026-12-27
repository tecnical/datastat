//! Erros padrão agrupados, com a correção padrão do `fixest` (`ssc()`).

use super::absorb::Effect;
use super::design::{self, fail};
use super::solve::Solution;
use super::Model;
use crate::load::{Dataset, Error};
use nalgebra::DMatrix;

pub(super) struct Clustered {
    /// Variâncias dos coeficientes mantidos.
    pub variances: Vec<f64>,
    pub groups: usize,
}

pub(super) fn clustered(
    data: &Dataset,
    model: &Model,
    cluster: &str,
    rows: &[usize],
    effects: &[Effect],
    solution: &Solution,
    residuals: &[f64],
) -> Result<Clustered, Error> {
    let levels = design::levels(data, cluster, rows)?;
    let groups = levels.labels.len();
    if groups < 2 {
        return Err(fail(format!("cluster column {cluster} has a single group")));
    }
    let n = rows.len();
    let k = solution.kept.len();
    let mut scores = DMatrix::<f64>::zeros(groups, k);
    for (at, base) in solution.q.iter().enumerate() {
        for ((&group, &q), &e) in levels.codes.iter().zip(base).zip(residuals) {
            scores[(group, at)] += q * e;
        }
    }
    let parameters = parameters(model, cluster, &levels.codes, effects, k);
    let adjustment =
        groups as f64 / (groups - 1) as f64 * (n - 1) as f64 / (n - parameters) as f64;
    // Diagonal de R^-1 (S'S) R^-T: a soma dos quadrados das colunas de S R^-T.
    let spread = scores * solution.r_inverse.transpose();
    let variances = spread.column_iter().map(|c| c.norm_squared() * adjustment).collect();
    Ok(Clustered { variances, groups })
}

/// Parâmetros que entram na correção, como `fixest:::ssc_compute_K` com
/// `K.fixef = "nonnested"`: efeitos fixos aninhados no cluster não contam.
fn parameters(
    model: &Model,
    cluster: &str,
    cluster_codes: &[usize],
    effects: &[Effect],
    k: usize,
) -> usize {
    if effects.is_empty() {
        return k;
    }
    let mut nested: Vec<bool> = model
        .fixed_effects
        .iter()
        .map(|spec| spec.split('^').any(|part| part.trim() == cluster))
        .collect();
    // O `fixest` só olha os dados quando o próprio cluster não é um dos efeitos.
    if !model.fixed_effects.iter().any(|spec| spec == cluster) {
        for (effect, nested) in effects.iter().zip(&mut nested).filter(|(_, n)| !**n) {
            let mut owner = vec![None; effect.levels];
            *nested = effect
                .codes
                .iter()
                .zip(cluster_codes)
                .all(|(&code, &group)| *owner[code].get_or_insert(group) == group);
        }
    }
    let all = k + effects.iter().map(|e| e.levels).sum::<usize>() - (effects.len() - 1);
    let count = if nested.iter().all(|&n| n) {
        k + 1
    } else {
        all - effects.iter().zip(&nested).filter(|(_, &n)| n).map(|(e, _)| e.levels - 1).sum::<usize>()
    };
    count.max(k + 1)
}
