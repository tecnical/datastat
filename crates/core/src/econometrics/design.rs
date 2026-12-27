//! Termos da fórmula, linhas usadas e colunas da matriz de regressão.

use crate::load::{Column, Dataset, Error};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Plain,
    Log,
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
    let (kind, column) = match text.strip_prefix("log(").and_then(|rest| rest.strip_suffix(')')) {
        Some(column) => (Kind::Log, column.trim()),
        None => (Kind::Plain, text),
    };
    Term { name: text, column, kind }
}

impl Term<'_> {
    /// Valor numérico do termo em cada linha; `NaN` onde não há.
    pub fn values(&self, data: &Dataset) -> Result<Vec<f64>, Error> {
        let values = data.numeric(self.column)?;
        Ok(match self.kind {
            Kind::Plain => values.to_vec(),
            Kind::Log => values.iter().map(|&v| if v > 0.0 { v.ln() } else { f64::NAN }).collect(),
        })
    }
}

/// Marca como fora as linhas em que o termo não tem valor.
pub(super) fn require(used: &mut [bool], data: &Dataset, term: &Term) -> Result<(), Error> {
    match data.column(term.column)? {
        Column::Text { codes, .. } if term.kind == Kind::Plain => {
            used.iter_mut().zip(codes).for_each(|(u, &c)| *u &= c != crate::load::MISSING);
        }
        _ => {
            let values = term.values(data)?;
            used.iter_mut().zip(values).for_each(|(u, v)| *u &= !v.is_nan());
        }
    }
    Ok(())
}

/// Uma coluna da matriz de regressão, só com as linhas usadas.
pub(super) struct Regressor {
    pub name: String,
    pub values: Vec<f64>,
}

pub(super) fn regressors(data: &Dataset, term: &Term, rows: &[usize]) -> Result<Vec<Regressor>, Error> {
    let all = term.values(data)?;
    Ok(vec![Regressor { name: term.name.to_string(), values: rows.iter().map(|&r| all[r]).collect() }])
}
