//! Análise de questionários.

mod polychoric;
mod reliability;

use crate::load::{Column, Dataset, Error, MISSING};

impl Dataset {
    /// Contagem por resposta, sem os vazios, na mesma ordem dos grupos de `group_by`.
    pub fn frequencies(&self, column: &str) -> Result<Vec<(String, usize)>, Error> {
        match self.column(column)? {
            Column::Text { codes, dict, .. } => {
                let mut counts = vec![0; dict.len()];
                for &code in codes.iter().filter(|&&code| code != MISSING) {
                    counts[code as usize] += 1;
                }
                let mut out: Vec<(String, usize)> = dict.iter().cloned().zip(counts).collect();
                out.sort();
                Ok(out)
            }
            Column::Numeric(values) => {
                // + 0.0 junta -0 e 0 na mesma resposta.
                let mut sorted: Vec<f64> =
                    values.iter().filter(|v| !v.is_nan()).map(|v| v + 0.0).collect();
                sorted.sort_unstable_by(f64::total_cmp);
                Ok(sorted
                    .chunk_by(|a, b| a == b)
                    .map(|chunk| (chunk[0].to_string(), chunk.len()))
                    .collect())
            }
        }
    }

    /// Itens de uma escala têm que variar: sem isso não há variância nem limiar.
    pub(crate) fn require_variation(&self, column: &str) -> Result<(), Error> {
        let mut values = self.numeric(column)?.iter().filter(|v| !v.is_nan());
        let first = values.next();
        if values.any(|v| Some(v) != first) {
            return Ok(());
        }
        Err(Error::Columns { message: format!("column has no variation: {column}") })
    }
}
