//! Leitura de CSV e estatísticas, sem dependência do PHP.

mod load;

pub use load::{Column, Dataset, Error, Options, MISSING};
