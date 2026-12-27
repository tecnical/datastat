use crate::load::{Column, Dataset, Error, MISSING};
use std::collections::HashSet;

/// Matriz quadrada; `None` onde a medida não existe.
pub type Matrix = Vec<Vec<Option<f64>>>;

#[derive(Debug)]
pub struct Describe {
    pub count: usize,
    pub missing: usize,
    pub mean: Option<f64>,
    pub std: Option<f64>,
    pub min: Option<f64>,
    pub q1: Option<f64>,
    pub median: Option<f64>,
    pub q3: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug)]
pub struct Group {
    pub key: String,
    pub count: usize,
    pub sum: f64,
    pub mean: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug)]
pub struct Regression {
    pub slope: Option<f64>,
    pub intercept: Option<f64>,
    pub r2: Option<f64>,
}

/// Somas centradas dos pares completos de duas colunas.
struct Pairs {
    n: usize,
    mean_x: f64,
    mean_y: f64,
    sxx: f64,
    syy: f64,
    sxy: f64,
}

#[derive(Clone, Copy)]
struct Acc {
    count: usize,
    sum: f64,
    min: f64,
    max: f64,
}

const EMPTY: Acc = Acc { count: 0, sum: 0.0, min: f64::INFINITY, max: f64::NEG_INFINITY };

impl Acc {
    fn add(&mut self, v: f64) {
        if v.is_nan() {
            return;
        }
        self.count += 1;
        self.sum += v;
        self.min = self.min.min(v);
        self.max = self.max.max(v);
    }

    fn into_group(self, key: String) -> Group {
        let some = self.count > 0;
        Group {
            key,
            count: self.count,
            sum: self.sum,
            mean: some.then(|| self.sum / self.count as f64),
            min: some.then_some(self.min),
            max: some.then_some(self.max),
        }
    }
}

impl Dataset {
    pub(crate) fn numeric(&self, name: &str) -> Result<&[f64], Error> {
        match self.column(name)? {
            Column::Numeric(values) => Ok(values),
            Column::Text { first_text_line, .. } => {
                Err(Error::NotNumeric { column: name.to_string(), line: *first_text_line })
            }
        }
    }

    pub fn describe(&self, column: &str) -> Result<Describe, Error> {
        let all = self.numeric(column)?;
        let mut v: Vec<f64> = all.iter().copied().filter(|x| !x.is_nan()).collect();
        v.sort_unstable_by(f64::total_cmp);
        let n = v.len();
        let mean = (n > 0).then(|| v.iter().sum::<f64>() / n as f64);
        let std = mean.filter(|_| n > 1).map(|m| {
            (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1) as f64).sqrt()
        });
        // Interpolação linear, como o padrão do pandas.
        let quantile = |p: f64| {
            (n > 0).then(|| {
                let h = (n - 1) as f64 * p;
                let low = h.floor() as usize;
                let high = (low + 1).min(n - 1);
                v[low] + (h - low as f64) * (v[high] - v[low])
            })
        };
        Ok(Describe {
            count: n,
            missing: all.len() - n,
            mean,
            std,
            min: v.first().copied(),
            q1: quantile(0.25),
            median: quantile(0.5),
            q3: quantile(0.75),
            max: v.last().copied(),
        })
    }

    pub fn group_by(&self, key: &str, value: &str) -> Result<Vec<Group>, Error> {
        let values = self.numeric(value)?;
        match self.column(key)? {
            Column::Text { codes, dict, .. } => {
                let mut accs = vec![EMPTY; dict.len()];
                for (&code, &v) in codes.iter().zip(values) {
                    if code != MISSING {
                        accs[code as usize].add(v);
                    }
                }
                let mut groups: Vec<Group> = accs
                    .into_iter()
                    .zip(dict)
                    .map(|(acc, key)| acc.into_group(key.clone()))
                    .collect();
                groups.sort_by(|a, b| a.key.cmp(&b.key));
                Ok(groups)
            }
            Column::Numeric(keys) => {
                let mut order: Vec<(f64, f64)> = keys
                    .iter()
                    .zip(values)
                    .filter(|(k, _)| !k.is_nan())
                    // + 0.0 junta -0 e 0 no mesmo grupo.
                    .map(|(&k, &v)| (k + 0.0, v))
                    .collect();
                order.sort_by(|a, b| a.0.total_cmp(&b.0));
                Ok(order
                    .chunk_by(|a, b| a.0 == b.0)
                    .map(|chunk| {
                        let mut acc = EMPTY;
                        chunk.iter().for_each(|&(_, v)| acc.add(v));
                        acc.into_group(chunk[0].0.to_string())
                    })
                    .collect())
            }
        }
    }

    fn pairs(&self, x: &str, y: &str) -> Result<Pairs, Error> {
        let (xs, ys) = (self.numeric(x)?, self.numeric(y)?);
        let complete = || {
            xs.iter().copied().zip(ys.iter().copied()).filter(|(a, b)| !a.is_nan() && !b.is_nan())
        };
        let (mut n, mut sum_x, mut sum_y) = (0usize, 0.0, 0.0);
        let (mut first, mut x_varies, mut y_varies) = (None, false, false);
        for (a, b) in complete() {
            let (first_a, first_b) = *first.get_or_insert((a, b));
            x_varies |= a != first_a;
            y_varies |= b != first_b;
            n += 1;
            sum_x += a;
            sum_y += b;
        }
        let (mean_x, mean_y) = (sum_x / n as f64, sum_y / n as f64);
        let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
        for (a, b) in complete() {
            let (dx, dy) = (a - mean_x, b - mean_y);
            sxx += dx * dx;
            syy += dy * dy;
            sxy += dx * dy;
        }
        // A média arredondada deixa resíduo em coluna constante; zero tem que ser exato.
        if !x_varies {
            (sxx, sxy) = (0.0, 0.0);
        }
        if !y_varies {
            (syy, sxy) = (0.0, 0.0);
        }
        // Somas que estouram o f64 não dão resultado: sem pares, todos devolvem vazio.
        let n = if [mean_x, mean_y, sxx, syy, sxy].iter().all(|v| v.is_finite()) { n } else { 0 };
        Ok(Pairs { n, mean_x, mean_y, sxx, syy, sxy })
    }

    /// Covariância amostral dos pares completos.
    pub(crate) fn covariance(&self, x: &str, y: &str) -> Result<Option<f64>, Error> {
        let p = self.pairs(x, y)?;
        Ok((p.n > 1).then(|| p.sxy / (p.n - 1) as f64))
    }

    pub fn correlation(&self, x: &str, y: &str) -> Result<Option<f64>, Error> {
        let p = self.pairs(x, y)?;
        Ok((p.n > 1 && p.sxx > 0.0 && p.syy > 0.0)
            .then(|| (p.sxy / (p.sxx.sqrt() * p.syy.sqrt())).clamp(-1.0, 1.0)))
    }

    /// Pearson entre todas as colunas, na ordem pedida, com pares completos.
    pub fn correlation_matrix(&self, columns: &[String]) -> Result<Matrix, Error> {
        self.require_distinct(columns)?;
        let mut matrix = vec![vec![None; columns.len()]; columns.len()];
        for (i, x) in columns.iter().enumerate() {
            for (j, y) in columns.iter().enumerate().skip(i) {
                let r = self.correlation(x, y)?;
                // A diagonal calculada pode diferir de 1 no último bit.
                let r = if i == j { r.map(|_| 1.0) } else { r };
                matrix[i][j] = r;
                matrix[j][i] = r;
            }
        }
        Ok(matrix)
    }

    /// Listas de colunas exigem ao menos duas, sem repetição.
    pub(crate) fn require_distinct(&self, columns: &[String]) -> Result<(), Error> {
        let fail = |message: String| Err(Error::Columns { message });
        if columns.len() < 2 {
            return fail("at least two columns are required".into());
        }
        let mut seen = HashSet::new();
        match columns.iter().find(|c| !seen.insert(c.as_str())) {
            Some(repeated) => fail(format!("repeated column: {repeated}")),
            None => Ok(()),
        }
    }

    pub fn linear_regression(&self, x: &str, y: &str) -> Result<Regression, Error> {
        let p = self.pairs(x, y)?;
        let slope = (p.n > 1 && p.sxx > 0.0).then(|| p.sxy / p.sxx);
        Ok(Regression {
            slope,
            intercept: slope.map(|s| p.mean_y - s * p.mean_x),
            r2: slope.filter(|_| p.syy > 0.0).map(|_| (p.sxy / p.sxx) * (p.sxy / p.syy)),
        })
    }
}
