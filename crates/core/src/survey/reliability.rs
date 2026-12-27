use crate::load::{Dataset, Error};

impl Dataset {
    /// Alpha bruto, como o `psych::alpha`: covariâncias amostrais com pares completos.
    /// Não inverte itens.
    pub fn cronbach_alpha(&self, columns: &[String]) -> Result<Option<f64>, Error> {
        self.require_distinct(columns)?;
        for column in columns {
            self.require_variation(column)?;
        }
        let (mut trace, mut total) = (0.0, 0.0);
        for (i, x) in columns.iter().enumerate() {
            for (j, y) in columns.iter().enumerate().skip(i) {
                let Some(covariance) = self.covariance(x, y)? else {
                    return Ok(None);
                };
                if i == j {
                    trace += covariance;
                    total += covariance;
                } else {
                    total += 2.0 * covariance;
                }
            }
        }
        let k = columns.len() as f64;
        // Variância total nula pode sobrar como resíduo de arredondamento.
        Ok((total > trace * 1e-12).then(|| k / (k - 1.0) * (1.0 - trace / total)))
    }
}
