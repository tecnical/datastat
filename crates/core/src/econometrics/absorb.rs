//! Efeitos fixos: combinação de colunas, singletons e absorção.

use super::design::{self, fail};
use crate::load::{Dataset, Error};
use std::collections::HashMap;

/// Diferença entre duas varreduras, relativa à maior entrada, que encerra a iteração.
const TOLERANCE: f64 = 1e-11;
const MAX_ITERATIONS: usize = 10_000;

/// Um efeito fixo: o grupo de cada linha.
pub(super) struct Effect {
    pub codes: Vec<usize>,
    pub levels: usize,
}

/// Renumera os grupos em 0..n, na ordem em que aparecem.
fn compact(codes: impl Iterator<Item = (usize, usize)>) -> Effect {
    let mut ids = HashMap::new();
    let codes = codes
        .map(|key| {
            let next = ids.len();
            *ids.entry(key).or_insert(next)
        })
        .collect();
    Effect { codes, levels: ids.len() }
}

/// `coluna` ou `a^b`, sobre as linhas pedidas.
pub(super) fn effect(data: &Dataset, spec: &str, rows: &[usize]) -> Result<Effect, Error> {
    let mut combined: Option<Effect> = None;
    for column in spec.split('^') {
        let levels = design::levels(data, column.trim(), rows)?;
        combined = Some(match combined {
            None => compact(levels.codes.into_iter().map(|c| (c, 0))),
            Some(previous) => compact(previous.codes.into_iter().zip(levels.codes)),
        });
    }
    combined.ok_or_else(|| fail("empty fixed effect"))
}

/// Linhas que sobram depois de remover, até estabilizar, os grupos de uma linha só.
pub(super) fn without_singletons(effects: &[Effect], n: usize) -> Vec<bool> {
    let mut alive = vec![true; n];
    loop {
        let mut changed = false;
        for effect in effects {
            let mut count = vec![0usize; effect.levels];
            for (&code, _) in effect.codes.iter().zip(&alive).filter(|(_, &a)| a) {
                count[code] += 1;
            }
            for (&code, a) in effect.codes.iter().zip(alive.iter_mut()) {
                if *a && count[code] == 1 {
                    *a = false;
                    changed = true;
                }
            }
        }
        if !changed {
            return alive;
        }
    }
}

/// Os efeitos restritos às linhas marcadas.
pub(super) fn restrict(effects: &[Effect], keep: &[bool]) -> Vec<Effect> {
    effects
        .iter()
        .map(|e| compact(e.codes.iter().zip(keep).filter(|(_, &k)| k).map(|(&c, _)| (c, 0))))
        .collect()
}

/// Uma passagem: tira a média de cada grupo, um efeito de cada vez.
fn sweep(values: &mut [f64], effects: &[Effect], counts: &[Vec<f64>]) {
    for (effect, count) in effects.iter().zip(counts) {
        let mut mean = vec![0.0; effect.levels];
        for (&code, &v) in effect.codes.iter().zip(values.iter()) {
            mean[code] += v;
        }
        mean.iter_mut().zip(count).for_each(|(m, c)| *m /= c);
        for (&code, v) in effect.codes.iter().zip(values.iter_mut()) {
            *v -= mean[code];
        }
    }
}

/// Resíduo de `values` contra os efeitos fixos: projeções alternadas com a aceleração
/// de Irons e Tuck.
pub(super) fn absorb(values: &[f64], effects: &[Effect]) -> Result<Vec<f64>, Error> {
    let counts: Vec<Vec<f64>> = effects
        .iter()
        .map(|e| {
            let mut count = vec![0.0; e.levels];
            e.codes.iter().for_each(|&c| count[c] += 1.0);
            count
        })
        .collect();
    let mut x = values.to_vec();
    if effects.len() == 1 {
        sweep(&mut x, effects, &counts);
        return Ok(x);
    }
    let limit = TOLERANCE * values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for _ in 0..MAX_ITERATIONS {
        let mut first = x.clone();
        sweep(&mut first, effects, &counts);
        let mut second = first.clone();
        sweep(&mut second, effects, &counts);
        if first.iter().zip(&second).all(|(a, b)| (a - b).abs() <= limit) {
            return Ok(second);
        }
        let (mut cross, mut square) = (0.0, 0.0);
        for ((&x0, &x1), &x2) in x.iter().zip(&first).zip(&second) {
            let (step, curve) = (x2 - x1, x2 - 2.0 * x1 + x0);
            cross += step * curve;
            square += curve * curve;
        }
        let factor = if square > 0.0 { cross / square } else { 0.0 };
        x = second.iter().zip(&first).map(|(&x2, &x1)| x2 - factor * (x2 - x1)).collect();
    }
    Err(fail("fixed effects did not converge"))
}
