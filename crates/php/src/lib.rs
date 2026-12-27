use datastat_core::{Dataset as Data, Error, Options};
use ext_php_rs::boxed::ZBox;
use ext_php_rs::exception::PhpException;
use ext_php_rs::flags::ClassFlags;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ArrayKey, ZendHashTable};
use ext_php_rs::zend::{ce, ExecutorGlobals};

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
    data: Data,
    max_groups: usize,
}

#[php_impl]
impl Dataset {
    #[php(optional = options)]
    pub fn from_csv(path: String, options: Option<&ZendHashTable>) -> PhpResult<Dataset> {
        // A leitura em Rust não passa pelas verificações do PHP.
        let basedir = ExecutorGlobals::get().ini_values().get("open_basedir").cloned().flatten();
        if basedir.is_some_and(|value| !value.is_empty()) {
            return Err(fail("leitura recusada: open_basedir está ativo"));
        }
        if path.contains("://") {
            return Err(fail("apenas caminhos de arquivo são aceitos"));
        }
        let (options, max_groups) = parse_options(options)?;
        let data = Data::from_path(path.as_ref(), &options).map_err(core_error)?;
        Ok(Dataset { data, max_groups })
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
        // Montar um array grande demais mata o processo PHP, sem erro tratável.
        if groups.len() > self.max_groups {
            return Err(fail(format!(
                "{} grupos passam de maxGroups ({})",
                groups.len(),
                self.max_groups
            )));
        }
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

    pub fn linear_regression(&self, x: String, y: String) -> PhpResult<ZBox<ZendHashTable>> {
        let r = self.data.linear_regression(&x, &y).map_err(core_error)?;
        let mut out = ZendHashTable::new();
        out.insert("slope", r.slope)?;
        out.insert("intercept", r.intercept)?;
        out.insert("r2", r.r2)?;
        Ok(out)
    }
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
            _ => Err(fail(format!("opção {name}: esperado um único byte"))),
        };
        let flag = || value.bool().ok_or_else(|| fail(format!("opção {name}: esperado bool")));
        let positive = || {
            value
                .long()
                .filter(|n| *n > 0)
                .map(|n| n as usize)
                .ok_or_else(|| fail(format!("opção {name}: esperado inteiro maior que zero")))
        };
        match name.as_str() {
            "delimiter" => options.delimiter = byte()?,
            "decimal" => options.decimal = byte()?,
            "header" => options.header = flag()?,
            "quoting" => options.quoting = flag()?,
            "maxRows" => options.max_rows = positive()?,
            "maxGroups" => max_groups = positive()?,
            _ => return Err(fail(format!("opção desconhecida: {name}"))),
        }
    }
    if !matches!(options.decimal, b'.' | b',') || options.decimal == options.delimiter {
        return Err(fail("opção decimal: use '.' ou ',', diferente de delimiter"));
    }
    if matches!(options.delimiter, b'\r' | b'\n' | b'"') {
        return Err(fail("opção delimiter: caractere não permitido"));
    }
    Ok((options, max_groups))
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.class::<DataStatException>().class::<Dataset>()
}
