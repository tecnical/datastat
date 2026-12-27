use csv::{ByteRecord, ReaderBuilder};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::File;
use std::path::Path;

/// Código de texto que representa célula vazia.
pub const MISSING: u32 = u32::MAX;

pub struct Options {
    pub delimiter: u8,
    pub decimal: u8,
    pub header: bool,
    pub quoting: bool,
    pub max_rows: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options { delimiter: b',', decimal: b'.', header: true, quoting: true, max_rows: 5_000_000 }
    }
}

#[derive(Debug)]
pub enum Column {
    /// `NaN` é célula vazia.
    Numeric(Vec<f64>),
    Text { codes: Vec<u32>, dict: Vec<String>, first_text_line: u64 },
}

#[derive(Debug)]
pub enum Error {
    Io(String),
    Parse { line: u64, message: String },
    TooManyRows { max: usize },
    UnknownColumn(String),
    NotNumeric { column: String, line: u64 },
    DuplicateColumn(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "erro de leitura: {m}"),
            Error::Parse { line, message } => write!(f, "linha {line}: {message}"),
            Error::TooManyRows { max } => write!(f, "o arquivo passa de maxRows ({max})"),
            Error::UnknownColumn(c) => write!(f, "coluna inexistente: {c}"),
            Error::NotNumeric { column, line } => {
                write!(f, "coluna {column} não é numérica (texto na linha {line})")
            }
            Error::DuplicateColumn(c) => write!(f, "coluna repetida no cabeçalho: {c}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub struct Dataset {
    names: Vec<String>,
    columns: Vec<Column>,
    rows: usize,
}

impl Dataset {
    /// Lê em duas passagens: a primeira define o tipo das colunas, a segunda carrega.
    pub fn from_path(path: &Path, opts: &Options) -> Result<Dataset, Error> {
        let meta = std::fs::metadata(path).map_err(|e| Error::Io(e.to_string()))?;
        if !meta.is_file() {
            return Err(Error::Io("o caminho não é um arquivo comum".into()));
        }

        let mut names: Vec<String> = Vec::new();
        let mut text_line: Vec<Option<u64>> = Vec::new();
        let mut rows = 0usize;
        scan(path, opts, |fields, line, is_header| {
            if names.is_empty() {
                names = if is_header {
                    fields.iter().map(|s| s.to_string()).collect()
                } else {
                    (0..fields.len()).map(|i| i.to_string()).collect()
                };
                text_line = vec![None; names.len()];
                if is_header {
                    let mut seen = HashSet::new();
                    if let Some(dup) = names.iter().find(|n| !seen.insert(n.as_str())) {
                        return Err(Error::DuplicateColumn(dup.clone()));
                    }
                    return Ok(());
                }
            }
            if rows == opts.max_rows {
                return Err(Error::TooManyRows { max: opts.max_rows });
            }
            rows += 1;
            for (field, first) in fields.iter().zip(text_line.iter_mut()) {
                if first.is_none() && !field.is_empty() && number(field, opts.decimal).is_none() {
                    *first = Some(line);
                }
            }
            Ok(())
        })?;

        let mut columns: Vec<Column> = text_line
            .iter()
            .map(|first| match first {
                None => Column::Numeric(Vec::with_capacity(rows)),
                Some(line) => Column::Text {
                    codes: Vec::with_capacity(rows),
                    dict: Vec::new(),
                    first_text_line: *line,
                },
            })
            .collect();
        let mut seen: Vec<HashMap<String, u32>> = names.iter().map(|_| HashMap::new()).collect();
        scan(path, opts, |fields, line, is_header| {
            if is_header {
                return Ok(());
            }
            let changed = || Error::Parse { line, message: "o arquivo mudou durante a leitura".into() };
            if fields.len() != columns.len() {
                return Err(changed());
            }
            for ((field, column), codes_by_text) in fields.iter().zip(&mut columns).zip(&mut seen) {
                match column {
                    Column::Numeric(values) => values.push(if field.is_empty() {
                        f64::NAN
                    } else {
                        number(field, opts.decimal).ok_or_else(changed)?
                    }),
                    Column::Text { codes, dict, .. } => codes.push(if field.is_empty() {
                        MISSING
                    } else if let Some(code) = codes_by_text.get(*field) {
                        *code
                    } else {
                        let code = dict.len() as u32;
                        dict.push(field.to_string());
                        codes_by_text.insert(field.to_string(), code);
                        code
                    }),
                }
            }
            Ok(())
        })?;

        Ok(Dataset { names, columns, rows })
    }

    pub fn row_count(&self) -> usize {
        self.rows
    }

    pub fn columns(&self) -> &[String] {
        &self.names
    }

    pub fn column(&self, name: &str) -> Result<&Column, Error> {
        self.names
            .iter()
            .position(|n| n == name)
            .map(|i| &self.columns[i])
            .ok_or_else(|| Error::UnknownColumn(name.to_string()))
    }
}

/// Percorre os registros já validados como UTF-8: (campos, linha, é cabeçalho).
fn scan(
    path: &Path,
    opts: &Options,
    mut visit: impl FnMut(&[&str], u64, bool) -> Result<(), Error>,
) -> Result<(), Error> {
    let file = File::open(path).map_err(|e| Error::Io(e.to_string()))?;
    let mut reader = ReaderBuilder::new()
        .delimiter(opts.delimiter)
        .quoting(opts.quoting)
        .has_headers(false)
        .from_reader(file);
    let mut record = ByteRecord::new();
    let mut first = true;
    loop {
        match reader.read_byte_record(&mut record) {
            Ok(false) => return Ok(()),
            Ok(true) => {}
            Err(e) => {
                let line = e.position().map_or(0, |p| p.line());
                return Err(match e.kind() {
                    csv::ErrorKind::UnequalLengths { expected_len, len, .. } => Error::Parse {
                        line,
                        message: format!("{len} campos, esperados {expected_len}"),
                    },
                    _ => Error::Io(e.to_string()),
                });
            }
        }
        let line = record.position().map_or(0, |p| p.line());
        let mut fields = Vec::with_capacity(record.len());
        for bytes in &record {
            fields.push(std::str::from_utf8(bytes).map_err(|_| Error::Parse {
                line,
                message: "o arquivo não está em UTF-8".into(),
            })?);
        }
        if first {
            if let Some(head) = fields.first_mut() {
                *head = head.trim_start_matches('\u{feff}');
            }
        }
        visit(&fields, line, first && opts.header)?;
        first = false;
    }
}

/// Número finito no formato de `decimal`. Zero à esquerda indica código, não número.
fn number(field: &str, decimal: u8) -> Option<f64> {
    let field = field.trim_matches(' ');
    let digits = field.strip_prefix(['-', '+']).unwrap_or(field).as_bytes();
    if digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit() {
        return None;
    }
    let value: f64 = if decimal == b',' {
        if field.contains('.') {
            return None;
        }
        field.replace(',', ".").parse().ok()?
    } else {
        field.parse().ok()?
    };
    value.is_finite().then_some(value)
}
