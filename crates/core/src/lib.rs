//! Leitura de CSV e estatísticas, sem dependência do PHP.

mod load;
mod stats;
mod econometrics;
mod survey;

pub use econometrics::{Coefficient, Fit, Model, Split};
pub use load::{
    allowed_threads, ceiling_from_ini, Column, Dataset, Encoding, Error, Options, MISSING,
};
pub use stats::{Describe, Group, Matrix, Regression};
