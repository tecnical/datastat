//! Correlação policórica, reproduzindo os padrões do `psych::polychoric`.

use crate::load::{Dataset, Error};
use crate::stats::Matrix;
use crate::threads;
use nalgebra::{DMatrix, DVector};
use statrs::distribution::{ContinuousCDF, Normal};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// O mesmo `max.cat` do psych.
const MAX_CATEGORIES: f64 = 8.0;
const NODES: usize = 128;

/// Item já convertido em categorias a partir de zero; `None` é vazio.
struct Item {
    codes: Vec<Option<usize>>,
    /// Maior categoria marcada, a partir de 1.
    top: usize,
}

impl Dataset {
    /// Correlação policórica entre todas as colunas, na ordem pedida.
    /// `None` onde o par não permite estimar; nesse caso não há suavização.
    pub fn polychoric_matrix(&self, columns: &[String], smooth: bool) -> Result<Matrix, Error> {
        self.require_distinct(columns)?;
        let (items, categories) = self.items(columns)?;
        // Com o mesmo máximo em todos, o psych usa limiares por item; senão, por par.
        let shared: Option<Vec<Vec<f64>>> = items
            .iter()
            .all(|item| item.top == categories)
            .then(|| items.iter().map(|item| thresholds(&frequencies(item, categories))).collect());

        // Cada par é independente dos outros: um item por par.
        let pairs: Vec<(usize, usize)> =
            (0..items.len()).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
        let estimates = threads::map(pairs.clone(), self.threads(), |(i, j)| {
            let mut table = vec![vec![0.0; categories]; categories];
            for (a, b) in items[i].codes.iter().zip(&items[j].codes) {
                if let (Some(a), Some(b)) = (a, b) {
                    table[*a][*b] += 1.0;
                }
            }
            match &shared {
                Some(tau) => estimate_shared(table, &tau[i], &tau[j]),
                None => estimate_pair(table),
            }
        })?;
        let mut matrix = vec![vec![None; columns.len()]; columns.len()];
        for (i, row) in matrix.iter_mut().enumerate() {
            row[i] = Some(1.0);
        }
        for ((i, j), rho) in pairs.into_iter().zip(estimates) {
            matrix[i][j] = rho;
            matrix[j][i] = rho;
        }
        if smooth {
            smoothed(&mut matrix);
        }
        Ok(matrix)
    }

    /// Valida os itens e devolve as categorias, contadas pela amplitude geral.
    fn items(&self, columns: &[String]) -> Result<(Vec<Item>, usize), Error> {
        let fail = |message: String| Err(Error::Columns { message });
        let (mut low, mut high) = ((f64::INFINITY, ""), (f64::NEG_INFINITY, ""));
        for column in columns {
            for &v in self.numeric(column)?.iter().filter(|v| !v.is_nan()) {
                if v.fract() != 0.0 {
                    return fail(format!("column {column} has a non-integer value: {v}"));
                }
                if v < low.0 {
                    low = (v, column);
                }
                if v > high.0 {
                    high = (v, column);
                }
            }
            self.require_variation(column)?;
        }
        if high.0 - low.0 + 1.0 > MAX_CATEGORIES {
            return fail(format!(
                "polychoric correlation accepts at most {MAX_CATEGORIES} categories: values go \
                 from {} (column {}) to {} (column {})",
                low.0, low.1, high.0, high.1
            ));
        }
        let categories = (high.0 - low.0) as usize + 1;
        let items = columns
            .iter()
            .map(|column| {
                let codes: Vec<Option<usize>> = self
                    .numeric(column)?
                    .iter()
                    .map(|v| (!v.is_nan()).then(|| (v - low.0) as usize))
                    .collect();
                let top = codes.iter().flatten().max().map_or(0, |&code| code + 1);
                Ok(Item { codes, top })
            })
            .collect::<Result<_, Error>>()?;
        Ok((items, categories))
    }
}

fn frequencies(item: &Item, categories: usize) -> Vec<f64> {
    let mut counts = vec![0.0; categories];
    for &code in item.codes.iter().flatten() {
        counts[code] += 1.0;
    }
    let total: f64 = counts.iter().sum();
    counts.iter().map(|c| c / total).collect()
}

/// Quantis normais das proporções acumuladas, sem a última categoria.
fn thresholds(proportions: &[f64]) -> Vec<f64> {
    let mut sum = 0.0;
    proportions[..proportions.len() - 1]
        .iter()
        .map(|p| {
            sum += p;
            normal_quantile(sum)
        })
        .collect()
}

fn estimate_shared(mut table: Vec<Vec<f64>>, rows: &[f64], columns: &[f64]) -> Option<f64> {
    let total: f64 = table.iter().flatten().sum();
    if total == 0.0 {
        return None;
    }
    table.iter_mut().flatten().for_each(|cell| *cell /= total);
    Some(maximum_likelihood(&table, rows, columns))
}

/// Só as categorias observadas no par, com 0,5 no lugar das células zeradas.
fn estimate_pair(table: Vec<Vec<f64>>) -> Option<f64> {
    let total: f64 = table.iter().flatten().sum();
    let used: Vec<usize> =
        (0..table.len()).filter(|&j| table.iter().any(|row| row[j] > 0.0)).collect();
    let table: Vec<Vec<f64>> = table
        .iter()
        .filter(|row| row.iter().any(|&cell| cell > 0.0))
        .map(|row| {
            used.iter()
                .map(|&j| if row[j] > 0.0 { row[j] / total } else { 0.5 / total })
                .collect()
        })
        .collect();
    if table.len() < 2 || used.len() < 2 {
        return None;
    }
    let row_sums: Vec<f64> = table.iter().map(|row| row.iter().sum()).collect();
    let column_sums: Vec<f64> =
        (0..used.len()).map(|j| table.iter().map(|row| row[j]).sum()).collect();
    // A correção não é renormalizada; acumulado em 1 deixa a última categoria sem área.
    let beyond = |sums: &[f64]| sums[..sums.len() - 1].iter().sum::<f64>() >= 1.0 - 1e-12;
    if beyond(&row_sums) || beyond(&column_sums) {
        return None;
    }
    Some(maximum_likelihood(&table, &thresholds(&row_sums), &thresholds(&column_sums)))
}

fn maximum_likelihood(table: &[Vec<f64>], rows: &[f64], columns: &[f64]) -> f64 {
    let cuts = |tau: &[f64]| {
        let mut all = vec![f64::NEG_INFINITY];
        all.extend_from_slice(tau);
        all.push(f64::INFINITY);
        all
    };
    let (rows, columns) = (cuts(rows), cuts(columns));
    minimize(-1.0, 1.0, 1e-8, |rho| {
        let cdf: Vec<Vec<f64>> = rows
            .iter()
            .map(|&h| columns.iter().map(|&k| bvn_cdf(h, k, rho)).collect())
            .collect();
        let mut loss = 0.0;
        for (i, row) in table.iter().enumerate() {
            for (j, &observed) in row.iter().enumerate() {
                let p = cdf[i + 1][j + 1] - cdf[i][j + 1] - cdf[i + 1][j] + cdf[i][j];
                if observed > 0.0 {
                    // O psych ignora P <= 0, o que torna de graça as respostas que contradizem
                    // o rho e cria um falso ótimo perto de ±1.
                    loss -= observed * p.max(1e-300).ln();
                }
            }
        }
        loss
    })
}

fn normal_cdf(x: f64) -> f64 {
    Normal::standard().cdf(x)
}

fn normal_quantile(p: f64) -> f64 {
    if p <= 0.0 {
        f64::NEG_INFINITY
    } else if p >= 1.0 {
        f64::INFINITY
    } else {
        Normal::standard().inverse_cdf(p)
    }
}

/// Nós e pesos de Gauss-Legendre em [-1, 1].
static QUADRATURE: LazyLock<Vec<(f64, f64)>> = LazyLock::new(|| {
    let n = NODES as f64;
    (0..NODES)
        .map(|i| {
            let mut x = (PI * (i as f64 + 0.75) / (n + 0.5)).cos();
            let mut derivative = 0.0;
            for _ in 0..100 {
                let (mut previous, mut value) = (1.0, x);
                for k in 2..=NODES {
                    let k = k as f64;
                    (previous, value) =
                        (value, ((2.0 * k - 1.0) * x * value - (k - 1.0) * previous) / k);
                }
                derivative = n * (x * value - previous) / (x * x - 1.0);
                let step = value / derivative;
                x -= step;
                if step.abs() < 1e-15 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * derivative * derivative))
        })
        .collect()
});

/// P(X <= h, Y <= k) da normal bivariada padrão:
/// `Φ(h)Φ(k) + 1/(2π) ∫₀^asin(ρ) exp(-(h² + k² - 2hk·sen t) / (2 cos² t)) dt`.
fn bvn_cdf(h: f64, k: f64, rho: f64) -> f64 {
    if h == f64::NEG_INFINITY || k == f64::NEG_INFINITY {
        return 0.0;
    }
    if h == f64::INFINITY {
        return normal_cdf(k);
    }
    if k == f64::INFINITY {
        return normal_cdf(h);
    }
    let half = rho.clamp(-1.0, 1.0).asin() / 2.0;
    let integral: f64 = QUADRATURE
        .iter()
        .map(|&(x, weight)| {
            let (sin, cos) = (half * (x + 1.0)).sin_cos();
            weight * (-(h * h + k * k - 2.0 * h * k * sin) / (2.0 * cos * cos)).exp()
        })
        .sum();
    normal_cdf(h) * normal_cdf(k) + half * integral / (2.0 * PI)
}

/// Método de Brent, o mesmo do `optimize` do R.
fn minimize(mut a: f64, mut b: f64, tolerance: f64, f: impl Fn(f64) -> f64) -> f64 {
    let golden = (3.0 - 5f64.sqrt()) / 2.0;
    let mut x = a + golden * (b - a);
    let (mut v, mut w) = (x, x);
    let (mut d, mut e) = (0.0f64, 0.0f64);
    let mut fx = f(x);
    let (mut fv, mut fw) = (fx, fx);
    loop {
        let middle = (a + b) / 2.0;
        let step = f64::EPSILON.sqrt() * x.abs() + tolerance / 3.0;
        if (x - middle).abs() <= 2.0 * step - (b - a) / 2.0 {
            return x;
        }
        let (mut p, mut q, mut r) = (0.0, 0.0, 0.0);
        if e.abs() > step {
            r = (x - w) * (fx - fv);
            q = (x - v) * (fx - fw);
            p = (x - v) * q - (x - w) * r;
            q = (q - r) * 2.0;
            if q > 0.0 {
                p = -p;
            } else {
                q = -q;
            }
            r = e;
            e = d;
        }
        if p.abs() >= (q * r / 2.0).abs() || p <= q * (a - x) || p >= q * (b - x) {
            e = if x < middle { b - x } else { a - x };
            d = golden * e;
        } else {
            d = p / q;
            let u = x + d;
            if u - a < 2.0 * step || b - u < 2.0 * step {
                d = if x < middle { step } else { -step };
            }
        }
        let u = if d.abs() >= step { x + d } else if d > 0.0 { x + step } else { x - step };
        let fu = f(u);
        if fu <= fx {
            if u < x {
                b = x;
            } else {
                a = x;
            }
            (v, w, x) = (w, x, u);
            (fv, fw, fx) = (fw, fx, fu);
        } else {
            if u < x {
                a = u;
            } else {
                b = u;
            }
            if fu <= fw || w == x {
                (v, w) = (w, u);
                (fv, fw) = (fw, fu);
            } else if fu <= fv || v == x || v == w {
                v = u;
                fv = fu;
            }
        }
    }
}

/// Como o `psych::cor.smooth`: só age se a matriz completa não for positiva definida.
fn smoothed(matrix: &mut Matrix) {
    let n = matrix.len();
    let Some(values) = matrix.iter().flatten().copied().collect::<Option<Vec<f64>>>() else {
        return;
    };
    let mut eigen = DMatrix::from_row_slice(n, n, &values).symmetric_eigen();
    if eigen.eigenvalues.min() >= f64::EPSILON {
        return;
    }
    let raised: DVector<f64> = eigen.eigenvalues.map(|v| if v < 1e-12 { 1e-10 } else { v });
    eigen.eigenvalues = &raised * (n as f64 / raised.sum());
    let fixed = eigen.recompose();
    for i in 0..n {
        for j in 0..n {
            matrix[i][j] = Some(if i == j {
                1.0
            } else {
                // Média dos dois triângulos: a recomposição não é simétrica no último bit.
                let covariance = (fixed[(i, j)] + fixed[(j, i)]) / 2.0;
                covariance / (fixed[(i, i)] * fixed[(j, j)]).sqrt()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{bvn_cdf, normal_cdf};
    use std::f64::consts::PI;

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-10, "{actual} != {expected}");
    }

    #[test]
    fn bvn_cdf_at_the_origin_has_a_closed_form() {
        for rho in [-0.999999, -0.9, -0.3, 0.0, 0.5, 0.95, 0.999999] {
            close(bvn_cdf(0.0, 0.0, rho), 0.25 + f64::asin(rho) / (2.0 * PI));
        }
    }

    #[test]
    fn bvn_cdf_limits() {
        close(bvn_cdf(0.7, -0.4, 0.0), normal_cdf(0.7) * normal_cdf(-0.4));
        close(bvn_cdf(0.7, -0.4, 1.0), normal_cdf(-0.4));
        close(bvn_cdf(0.7, -0.4, -1.0), normal_cdf(0.7) + normal_cdf(-0.4) - 1.0);
        close(bvn_cdf(f64::INFINITY, 0.3, 0.6), normal_cdf(0.3));
        close(bvn_cdf(0.3, f64::NEG_INFINITY, 0.6), 0.0);
    }
}
