use crate::{array_key, check_matrix, check_size, column_list, core_error, matrix_table};
use datastat_core::Dataset as Data;
use ext_php_rs::boxed::ZBox;
use ext_php_rs::flags::ClassFlags;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;
use std::sync::Arc;

/// Análise de questionários sobre os dados já carregados; sai de `Dataset::survey()`.
#[php_class]
#[php(name = "DataStat\\Survey")]
#[php(flags = ClassFlags::Final)]
pub struct Survey {
    pub(crate) data: Arc<Data>,
    pub(crate) max_groups: usize,
}

#[php_impl]
impl Survey {
    pub fn frequencies(&self, column: String) -> PhpResult<ZBox<ZendHashTable>> {
        let counts = self.data.frequencies(&column).map_err(core_error)?;
        check_size(counts.len(), self.max_groups)?;
        let mut out = ZendHashTable::new();
        for (answer, count) in counts {
            out.insert(array_key(&answer), count)?;
        }
        Ok(out)
    }

    #[php(defaults(smooth = true), optional = smooth)]
    pub fn polychoric_matrix(
        &self,
        columns: &ZendHashTable,
        smooth: bool,
    ) -> PhpResult<ZBox<ZendHashTable>> {
        let columns = column_list(columns)?;
        check_matrix(columns.len(), self.max_groups)?;
        let matrix = self.data.polychoric_matrix(&columns, smooth).map_err(core_error)?;
        matrix_table(&columns, &matrix)
    }

    pub fn cronbach_alpha(&self, columns: &ZendHashTable) -> PhpResult<Option<f64>> {
        self.data.cronbach_alpha(&column_list(columns)?).map_err(core_error)
    }
}
