//! Leitura de CSV e estatísticas, sem dependência do PHP.

mod load;
mod stats;
mod threads;
mod econometrics;
mod survey;

pub use econometrics::{Coefficient, Fit, Model, Split};
pub use load::{Column, Dataset, Encoding, Error, Options, MISSING};
pub use threads::{allowed_threads, ceiling_from_ini, spawned_workers};
pub use stats::{Describe, Group, Matrix, Regression};
