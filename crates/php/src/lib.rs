#![cfg_attr(windows, feature(abi_vectorcall))]

mod econometrics;
mod survey;

use datastat_core::{
    allowed_threads, ceiling_from_ini, Dataset as Data, Encoding, Error, Matrix, Options,
};
use ext_php_rs::boxed::ZBox;
use ext_php_rs::exception::PhpException;
use ext_php_rs::flags::{ClassFlags, IniEntryPermission};
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ArrayKey, ZendHashTable, Zval};
use ext_php_rs::zend::{ce, ExecutorGlobals, IniEntryDef, IniEntryDefs};
use econometrics::Econometrics;
use std::sync::Arc;
use survey::Survey;

#[php_class]
#[php(name = "DataStat\\Exception")]
#[php(extends(ce = ce::exception, stub = "\\Exception"))]
#[derive(Default)]
pub struct DataStatException;

fn fail(message: impl ToString) -> PhpException {
    PhpException::from_class::<DataStatException>(message.to_string())
}

fn core_error(error: Error) -> PhpException {
    fail(error)
}

const DEFAULT_MAX_GROUPS: usize = 100_000;

#[php_class]
#[php(name = "DataStat\\Dataset")]
#[php(flags = ClassFlags::Final)]
pub struct Dataset {
    data: Arc<Data>,
    max_groups: usize,
}

#[php_impl]
impl Dataset {
    #[php(optional = options)]
    pub fn from_csv(path: String, options: Option<&ZendHashTable>) -> PhpResult<Dataset> {
        // A leitura em Rust não passa pelas verificações do PHP.
        let basedir = ExecutorGlobals::get().ini_values().get("open_basedir").cloned().flatten();
        if basedir.is_some_and(|value| !value.is_empty()) {
            return Err(fail("reading refused: open_basedir is set"));
        }
        if path.contains("://") {
            return Err(fail("only file paths are accepted"));
        }
        let (mut options, max_groups) = parse_options(options)?;
        options.threads = allowed_threads(options.threads, thread_ceiling());
        let data = Data::from_path(path.as_ref(), &options).map_err(core_error)?;
        Ok(Dataset { data: Arc::new(data), max_groups })
    }

    pub fn row_count(&self) -> usize {
        self.data.row_count()
    }

    pub fn columns(&self) -> Vec<String> {
        self.data.columns().to_vec()
    }

    pub fn describe(&self, column: String) -> PhpResult<ZBox<ZendHashTable>> {
        let d = self.data.describe(&column).map_err(core_error)?;
        let mut out = ZendHashTable::new();
        out.insert("count", d.count)?;
        out.insert("missing", d.missing)?;
        for (name, value) in [
            ("mean", d.mean),
            ("std", d.std),
            ("min", d.min),
            ("q1", d.q1),
            ("median", d.median),
            ("q3", d.q3),
            ("max", d.max),
        ] {
            out.insert(name, value)?;
        }
        Ok(out)
    }

    pub fn group_by(&self, key: String, value: String) -> PhpResult<ZBox<ZendHashTable>> {
        let groups = self.data.group_by(&key, &value).map_err(core_error)?;
        check_size(groups.len(), self.max_groups)?;
        let mut out = ZendHashTable::new();
        for group in groups {
            let mut item = ZendHashTable::new();
            item.insert("count", group.count)?;
            item.insert("sum", group.sum)?;
            item.insert("mean", group.mean)?;
            item.insert("min", group.min)?;
            item.insert("max", group.max)?;
            out.insert(array_key(&group.key), item)?;
        }
        Ok(out)
    }

    pub fn correlation(&self, x: String, y: String) -> PhpResult<Option<f64>> {
        self.data.correlation(&x, &y).map_err(core_error)
    }

    pub fn correlation_matrix(&self, columns: &ZendHashTable) -> PhpResult<ZBox<ZendHashTable>> {
        let columns = column_list(columns)?;
        check_matrix(columns.len(), self.max_groups)?;
        let matrix = self.data.correlation_matrix(&columns).map_err(core_error)?;
        matrix_table(&columns, &matrix)
    }

    pub fn econometrics(&self) -> Econometrics {
        Econometrics { data: Arc::clone(&self.data), max_groups: self.max_groups }
    }

    pub fn survey(&self) -> Survey {
        Survey { data: Arc::clone(&self.data), max_groups: self.max_groups }
    }

    pub fn linear_regression(&self, x: String, y: String) -> PhpResult<ZBox<ZendHashTable>> {
        let r = self.data.linear_regression(&x, &y).map_err(core_error)?;
        let mut out = ZendHashTable::new();
        out.insert("slope", r.slope)?;
        out.insert("intercept", r.intercept)?;
        out.insert("r2", r.r2)?;
        Ok(out)
    }
}

/// `[coluna => [coluna => valor]]`, na ordem pedida.
fn matrix_table(columns: &[String], matrix: &Matrix) -> PhpResult<ZBox<ZendHashTable>> {
    let mut out = ZendHashTable::new();
    for (name, row) in columns.iter().zip(matrix) {
        let mut item = ZendHashTable::new();
        for (other, value) in columns.iter().zip(row) {
            item.insert(array_key(other), *value)?;
        }
        out.insert(array_key(name), item)?;
    }
    Ok(out)
}

/// Nomes de colunas passados a um método; inteiros valem para arquivos sem cabeçalho.
fn column_list(table: &ZendHashTable) -> PhpResult<Vec<String>> {
    table
        .iter()
        .map(|(_, item)| column_name(item).ok_or_else(|| fail("expected a list of column names")))
        .collect()
}

fn column_name(item: &Zval) -> Option<String> {
    item.string()
        .filter(|_| item.is_string())
        .or_else(|| item.long().map(|n| n.to_string()))
}

/// Montar um array grande demais mata o processo PHP, sem erro tratável.
fn check_size(groups: usize, max_groups: usize) -> PhpResult<()> {
    if groups > max_groups {
        return Err(fail(format!("{groups} groups exceed maxGroups ({max_groups})")));
    }
    Ok(())
}

/// A mesma proteção de `check_size` para matrizes, antes de calcular: conta as células.
fn check_matrix(columns: usize, max_groups: usize) -> PhpResult<()> {
    let cells = columns.saturating_mul(columns);
    if cells > max_groups {
        return Err(fail(format!("{cells} matrix cells exceed maxGroups ({max_groups})")));
    }
    Ok(())
}

/// Mesma regra do PHP: texto que é um inteiro canônico vira chave inteira.
fn array_key(key: &str) -> ArrayKey<'_> {
    match key.parse::<i64>() {
        Ok(number) if number.to_string() == key => ArrayKey::Long(number),
        _ => ArrayKey::Str(key),
    }
}

fn parse_options(table: Option<&ZendHashTable>) -> PhpResult<(Options, usize)> {
    let mut options = Options::default();
    let mut max_groups = DEFAULT_MAX_GROUPS;
    let Some(table) = table else {
        return Ok((options, max_groups));
    };
    for (key, value) in table.iter() {
        let name = key.to_string();
        let byte = || match value.str().map(str::as_bytes) {
            Some([b]) => Ok(*b),
            _ => Err(fail(format!("option {name}: expected a single byte"))),
        };
        let flag = || value.bool().ok_or_else(|| fail(format!("option {name}: expected bool")));
        let positive = || {
            value
                .long()
                .filter(|n| *n > 0)
                .map(|n| n as usize)
                .ok_or_else(|| fail(format!("option {name}: expected a positive integer")))
        };
        match name.as_str() {
            "delimiter" => options.delimiter = byte()?,
            "decimal" => options.decimal = byte()?,
            "header" => options.header = flag()?,
            "quoting" => options.quoting = flag()?,
            "maxRows" => options.max_rows = positive()?,
            "maxGroups" => max_groups = positive()?,
            "encoding" => options.encoding = parse_encoding(value.str())?,
            "columns" => options.columns = Some(parse_columns(value.array())?),
            "threads" => {
                options.threads = value
                    .long()
                    .filter(|n| *n >= 0)
                    .map(|n| n as usize)
                    .ok_or_else(|| fail("option threads: expected a non-negative integer"))?
            }
            _ => return Err(fail(format!("unknown option: {name}"))),
        }
    }
    if !matches!(options.decimal, b'.' | b',') || options.decimal == options.delimiter {
        return Err(fail("option decimal: use '.' or ',', different from delimiter"));
    }
    if matches!(options.delimiter, b'\r' | b'\n' | b'"') {
        return Err(fail("option delimiter: character not allowed"));
    }
    Ok((options, max_groups))
}

fn parse_encoding(value: Option<&str>) -> PhpResult<Encoding> {
    match value.map(str::to_ascii_lowercase).as_deref() {
        Some("utf-8") => Ok(Encoding::Utf8),
        Some("windows-1252") => Ok(Encoding::Windows1252),
        _ => Err(fail("option encoding: use 'utf-8' or 'windows-1252'")),
    }
}

/// Lista não vazia de nomes; inteiros valem para arquivos sem cabeçalho.
fn parse_columns(value: Option<&ZendHashTable>) -> PhpResult<Vec<String>> {
    let invalid = || fail("option columns: expected a non-empty list of column names");
    let list = value.filter(|list| !list.is_empty()).ok_or_else(invalid)?;
    list.iter().map(|(_, item)| column_name(item).ok_or_else(invalid)).collect()
}

/// Só o administrador define: o código PHP não consegue aumentar o teto.
static INI: IniEntryDefs<2> = IniEntryDefs::new([
    IniEntryDef::new(c"datastat.threads", c"0", IniEntryPermission::System),
    IniEntryDef::end(),
]);

/// Teto de threads por `Dataset` definido no `php.ini`; 0 = sem teto.
fn thread_ceiling() -> usize {
    let value = ExecutorGlobals::get()
        .ini_values()
        .get("datastat.threads")
        .cloned()
        .flatten();
    ceiling_from_ini(value.as_deref())
}

pub extern "C" fn startup(_ty: i32, module_number: i32) -> i32 {
    IniEntryDef::register(INI.as_slice(), module_number);
    0
}

#[php_module]
#[php(startup = "startup")]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.class::<DataStatException>().class::<Dataset>().class::<Survey>().class::<Econometrics>()
}
