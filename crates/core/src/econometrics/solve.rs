//! Mínimos quadrados por Gram-Schmidt modificado, na ordem das colunas: a coluna
//! que depende das anteriores é descartada, como no `fixest`.

use nalgebra::DMatrix;

pub(super) struct Solution {
    /// Índices das colunas mantidas.
    pub kept: Vec<usize>,
    /// Base ortonormal das colunas mantidas.
    pub q: Vec<Vec<f64>>,
    /// Inversa do fator triangular: `(X'X)^-1 = r_inverse * r_inverse'`.
    pub r_inverse: DMatrix<f64>,
    pub beta: Vec<f64>,
    pub residuals: Vec<f64>,
}

pub(super) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// `scales` é a soma dos quadrados de cada coluna antes de qualquer transformação; a que
/// fica com menos que `tolerance` dela é combinação das anteriores.
pub(super) fn least_squares(
    columns: Vec<Vec<f64>>,
    scales: &[f64],
    y: &[f64],
    tolerance: f64,
) -> Solution {
    let k = columns.len();
    let mut kept = Vec::new();
    let mut q: Vec<Vec<f64>> = Vec::new();
    let mut r = DMatrix::<f64>::zeros(k, k);
    // Cada coluna vira o vetor da base no mesmo lugar: só uma cópia da matriz na memória.
    for (index, mut v) in columns.into_iter().enumerate() {
        let mut projections = vec![0.0; q.len()];
        // Duas passagens: uma só perde ortogonalidade em colunas quase dependentes.
        for _ in 0..2 {
            for (p, base) in projections.iter_mut().zip(&q) {
                let step = dot(base, &v);
                v.iter_mut().zip(base).for_each(|(x, b)| *x -= step * b);
                *p += step;
            }
        }
        let rest = dot(&v, &v);
        if rest <= tolerance * scales[index] {
            continue;
        }
        let norm = rest.sqrt();
        v.iter_mut().for_each(|x| *x /= norm);
        let at = q.len();
        for (row, p) in projections.into_iter().enumerate() {
            r[(row, at)] = p;
        }
        r[(at, at)] = norm;
        q.push(v);
        kept.push(index);
    }

    let n = q.len();
    let r = r.view((0, 0), (n, n)).into_owned();
    // A diagonal é positiva: a inversa da triangular sempre existe.
    let r_inverse = r.solve_upper_triangular(&DMatrix::identity(n, n)).expect("diagonal positiva");
    let mut residuals = y.to_vec();
    let mut effects = vec![0.0; n];
    for (effect, base) in effects.iter_mut().zip(&q) {
        *effect = dot(base, &residuals);
        residuals.iter_mut().zip(base).for_each(|(x, b)| *x -= *effect * b);
    }
    let beta = (0..n).map(|i| (i..n).map(|j| r_inverse[(i, j)] * effects[j]).sum()).collect();
    Solution { kept, q, r_inverse, beta, residuals }
}
