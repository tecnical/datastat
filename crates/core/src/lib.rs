//! Leitura de CSV e estatísticas, sem dependência do PHP.

mod load;
mod stats;
mod survey;

pub use load::{Column, Dataset, Encoding, Error, Options, MISSING};
pub use stats::{Describe, Group, Matrix, Regression};
