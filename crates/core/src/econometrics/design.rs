//! Termos da fórmula, linhas usadas e colunas da matriz de regressão.

use crate::load::{Column, Dataset, Error};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Plain,
    Log,
    Factor,
}

/// Um termo como foi escrito (`name`) e a coluna que ele usa.
pub(super) struct Term<'a> {
    pub name: &'a str,
    pub column: &'a str,
    pub kind: Kind,
}

pub(super) fn fail(message: impl Into<String>) -> Error {
    Error::Columns { message: message.into() }
}

pub(super) fn parse(text: &str) -> Term<'_> {
    let inside = |prefix| text.strip_prefix(prefix).and_then(|rest: &str| rest.strip_suffix(')'));
    let (kind, column) = if let Some(column) = inside("log(") {
        (Kind::Log, column.trim())
    } else if let Some(column) = inside("factor(") {
        (Kind::Factor, column.trim())
    } else {
        (Kind::Plain, text)
    };
    Term { name: text, column, kind }
}

/// Uma coluna pelo nome, sem interpretar `log()` ou `factor()`.
pub(super) fn parse_column(name: &str) -> Term<'_> {
    Term { name, column: name, kind: Kind::Plain }
}

impl Term<'_> {
    /// Texto e `factor()` viram uma indicadora por nível.
    pub fn categorical(&self, data: &Dataset) -> Result<bool, Error> {
        let text = matches!(data.column(self.column)?, Column::Text { .. });
        Ok(self.kind == Kind::Factor || (self.kind == Kind::Plain && text))
    }

    /// O valor do termo a partir do valor da coluna; `NaN` onde não há. Lido linha a linha:
    /// copiar a coluna inteira em cada grupo de `olsSplit` custaria memória fora do orçamento.
    pub fn value(&self, value: f64) -> f64 {
        match self.kind {
            Kind::Plain | Kind::Factor => value,
            Kind::Log if value > 0.0 => value.ln(),
            Kind::Log => f64::NAN,
        }
    }
}

/// Marca como fora as linhas em que o termo não tem valor.
pub(super) fn require(used: &mut [bool], data: &Dataset, term: &Term) -> Result<(), Error> {
    match data.column(term.column)? {
        Column::Text { codes, .. } if term.kind != Kind::Log => {
            used.iter_mut().zip(codes).for_each(|(u, &c)| *u &= c != crate::load::MISSING);
        }
        _ => {
            let values = data.numeric(term.column)?;
            used.iter_mut().zip(values).for_each(|(u, &v)| *u &= !term.value(v).is_nan());
        }
    }
    Ok(())
}

/// Uma coluna da matriz de regressão, só com as linhas usadas.
pub(super) struct Regressor {
    pub name: String,
    pub values: Vec<f64>,
}

/// Níveis de uma coluna nas linhas pedidas, em ordem (bytes para texto, valor para
/// número), e o nível de cada linha. As linhas não podem ter célula vazia.
pub(super) struct Levels {
    pub labels: Vec<String>,
    pub codes: Vec<usize>,
}

pub(super) fn levels(data: &Dataset, column: &str, rows: &[usize]) -> Result<Levels, Error> {
    match data.column(column)? {
        Column::Text { codes, dict, .. } => {
            let mut used = vec![false; dict.len()];
            rows.iter().for_each(|&r| used[codes[r] as usize] = true);
            let mut order: Vec<usize> = (0..dict.len()).filter(|&i| used[i]).collect();
            order.sort_by(|&a, &b| dict[a].cmp(&dict[b]));
            let mut position = vec![0; dict.len()];
            order.iter().enumerate().for_each(|(at, &code)| position[code] = at);
            Ok(Levels {
                labels: order.iter().map(|&i| dict[i].clone()).collect(),
                codes: rows.iter().map(|&r| position[codes[r] as usize]).collect(),
            })
        }
        Column::Numeric(values) => {
            // + 0.0 junta -0 e 0 no mesmo nível.
            let mut distinct: Vec<f64> = rows.iter().map(|&r| values[r] + 0.0).collect();
            distinct.sort_unstable_by(f64::total_cmp);
            distinct.dedup();
            Ok(Levels {
                labels: distinct.iter().map(f64::to_string).collect(),
                codes: rows
                    .iter()
                    .map(|&r| distinct.binary_search_by(|d| d.total_cmp(&(values[r] + 0.0))).unwrap())
                    .collect(),
            })
        }
    }
}

/// O texto `NA` é um nível como outro qualquer: recusado para não virar categoria em silêncio.
pub(super) fn reject_na(data: &Dataset, column: &str, used: &[bool]) -> Result<(), Error> {
    let Column::Text { codes, dict, .. } = data.column(column)? else {
        return Ok(());
    };
    let Some(na) = dict.iter().position(|level| level == "NA") else {
        return Ok(());
    };
    if codes.iter().zip(used).any(|(&code, &u)| u && code as usize == na) {
        return Err(fail(format!(
            "column {column} has the text NA: write missing values as empty cells"
        )));
    }
    Ok(())
}

/// As colunas da matriz que o termo gera. `room` é quantas ainda cabem.
pub(super) fn regressors(
    data: &Dataset,
    term: &Term,
    rows: &[usize],
    reference: Option<&str>,
    room: usize,
) -> Result<Vec<Regressor>, Error> {
    let full = || {
        fail(format!(
            "too many coefficients for {} rows (at most {} coefficients and {} values): \
             use fixedEffects for columns with many levels",
            rows.len(),
            super::MAX_COEFFICIENTS,
            super::MAX_VALUES
        ))
    };
    if !term.categorical(data)? {
        if room == 0 {
            return Err(full());
        }
        let all = data.numeric(term.column)?;
        let values = rows.iter().map(|&r| term.value(all[r])).collect();
        return Ok(vec![Regressor { name: term.name.to_string(), values }]);
    }
    let levels = levels(data, term.column, rows)?;
    let base = match reference {
        None => 0,
        Some(wanted) => levels.labels.iter().position(|l| l == wanted).ok_or_else(|| {
            fail(format!("reference level {wanted} is not in column {}", term.column))
        })?,
    };
    if levels.labels.len().saturating_sub(1) > room {
        return Err(full());
    }
    Ok((0..levels.labels.len())
        .filter(|&level| level != base)
        .map(|level| Regressor {
            name: format!("{}{}", term.column, levels.labels[level]),
            values: levels.codes.iter().map(|&c| f64::from(u8::from(c == level))).collect(),
        })
        .collect())
}
