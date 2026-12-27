use csv::{ByteRecord, ReaderBuilder};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// Código de texto que representa célula vazia.
pub const MISSING: u32 = u32::MAX;

/// Limite de um registro: aspas não fechadas não podem levar o arquivo todo para a memória.
const MAX_RECORD: usize = 16 * 1024 * 1024;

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
        let meta = std::fs::metadata(path).map_err(io_error)?;
        if !meta.is_file() {
            return Err(Error::Io("o caminho não é um arquivo comum".into()));
        }

        // Um único descritor para as duas passagens: trocar o arquivo no caminho não mistura dados.
        let file = File::open(path).map_err(io_error)?;
        let mut names: Vec<String> = Vec::new();
        let mut text_offset: Vec<Option<u64>> = Vec::new();
        let mut rows = 0usize;
        scan(&file, opts, |fields, offset, is_header| {
            if names.is_empty() {
                names = if is_header {
                    fields.iter().map(|s| s.to_string()).collect()
                } else {
                    (0..fields.len()).map(|i| i.to_string()).collect()
                };
                text_offset = vec![None; names.len()];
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
            for (field, first) in fields.iter().zip(text_offset.iter_mut()) {
                if first.is_none() && !field.is_empty() && number(field, opts.decimal).is_none() {
                    *first = Some(offset);
                }
            }
            Ok(())
        })?;

        let offsets: Vec<u64> = text_offset.iter().flatten().copied().collect();
        let mut text_lines = lines_at(&file, &offsets)?.into_iter();
        let mut columns: Vec<Column> = text_offset
            .iter()
            .map(|first| match first {
                None => Column::Numeric(Vec::with_capacity(rows)),
                Some(_) => Column::Text {
                    codes: Vec::with_capacity(rows),
                    dict: Vec::new(),
                    first_text_line: text_lines.next().unwrap_or(0),
                },
            })
            .collect();
        let mut seen: Vec<HashMap<String, u32>> = names.iter().map(|_| HashMap::new()).collect();
        let mut loaded = 0usize;
        scan(&file, opts, |fields, _, is_header| {
            if is_header {
                return Ok(());
            }
            let changed = || Error::Io("o arquivo mudou durante a leitura".into());
            loaded += 1;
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

        if loaded != rows {
            return Err(Error::Io("o arquivo mudou durante a leitura".into()));
        }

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

fn io_error(error: impl fmt::Display) -> Error {
    Error::Io(error.to_string())
}

/// Linha (a partir de 1) do registro que começa em cada deslocamento, em ordem qualquer.
/// O deslocamento do `csv` vem antes das quebras de linha pendentes, por isso elas são puladas.
fn lines_at(mut file: &File, offsets: &[u64]) -> Result<Vec<u64>, Error> {
    let mut order: Vec<usize> = (0..offsets.len()).collect();
    order.sort_by_key(|&i| offsets[i]);
    let mut lines = vec![0; offsets.len()];
    file.seek(SeekFrom::Start(0)).map_err(io_error)?;
    let mut reader = BufReader::new(file);
    let (mut position, mut line) = (0u64, 1u64);
    for i in order {
        loop {
            let buffer = reader.fill_buf().map_err(io_error)?;
            let Some(&byte) = buffer.first() else { break };
            if position >= offsets[i] && byte != b'\n' && byte != b'\r' {
                break;
            }
            line += u64::from(byte == b'\n');
            position += 1;
            reader.consume(1);
        }
        lines[i] = line;
    }
    Ok(lines)
}

fn parse_error(file: &File, offset: u64, message: String) -> Error {
    match lines_at(file, &[offset]) {
        Ok(lines) => Error::Parse { line: lines[0], message },
        Err(error) => error,
    }
}

/// Interrompe a leitura quando um registro passa de `MAX_RECORD`.
struct Limited<'a, R> {
    inner: R,
    budget: &'a Cell<usize>,
}

impl<R: Read> Read for Limited<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.budget.get() == 0 {
            return Err(io::Error::other("registro grande demais"));
        }
        let size = buffer.len().min(self.budget.get());
        let read = self.inner.read(&mut buffer[..size])?;
        self.budget.set(self.budget.get() - read);
        Ok(read)
    }
}

/// Percorre os registros já validados como UTF-8: (campos, deslocamento, é cabeçalho).
fn scan(
    mut file: &File,
    opts: &Options,
    mut visit: impl FnMut(&[&str], u64, bool) -> Result<(), Error>,
) -> Result<(), Error> {
    file.seek(SeekFrom::Start(0)).map_err(io_error)?;
    // Uma linha sentinela depois do arquivo: se ela não voltar sozinha, há aspas abertas.
    let mark = if opts.delimiter == 0x1f { 0x1e } else { 0x1f };
    let sentinel = [mark; 4];
    let mut tail = vec![b'\n'];
    tail.extend_from_slice(&sentinel);
    tail.push(b'\n');

    let budget = Cell::new(MAX_RECORD);
    let source = Limited { inner: file.chain(tail.as_slice()), budget: &budget };
    let mut reader = ReaderBuilder::new()
        .delimiter(opts.delimiter)
        .quoting(opts.quoting)
        .has_headers(false)
        .flexible(true)
        .from_reader(source);
    let mut record = ByteRecord::new();
    let mut width = None;
    loop {
        let offset = reader.position().byte();
        budget.set(MAX_RECORD);
        let read = reader.read_byte_record(&mut record);
        if budget.get() == 0 {
            return Err(parse_error(
                file,
                offset,
                "registro maior que 16 MiB (aspas não fechadas?)".into(),
            ));
        }
        if !read.map_err(io_error)? {
            // A sentinela foi engolida por um campo entre aspas.
            return Err(Error::Io("aspas não fechadas".into()));
        }
        if record.len() == 1 && record.get(0) == Some(&sentinel[..]) {
            return Ok(());
        }
        if record.iter().any(|field| field.windows(sentinel.len()).any(|w| w == sentinel)) {
            return Err(parse_error(file, offset, "aspas não fechadas".into()));
        }
        let expected = *width.get_or_insert(record.len());
        if record.len() != expected {
            let message = format!("{} campos, esperados {expected}", record.len());
            return Err(parse_error(file, offset, message));
        }
        let is_first = offset == 0;
        let mut fields = Vec::with_capacity(record.len());
        for bytes in &record {
            match std::str::from_utf8(bytes) {
                Ok(field) => fields.push(field),
                Err(_) => {
                    return Err(parse_error(file, offset, "o arquivo não está em UTF-8".into()))
                }
            }
        }
        if is_first {
            if let Some(head) = fields.first_mut() {
                *head = head.trim_start_matches('\u{feff}');
            }
        }
        visit(&fields, offset, is_first && opts.header)?;
    }
}

/// Número finito no formato de `decimal`. Zero à esquerda indica código, não número.
fn number(field: &str, decimal: u8) -> Option<f64> {
    let field = field.trim_matches(' ');
    let digits = field.strip_prefix(['-', '+']).unwrap_or(field).as_bytes();
    if digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit() {
        return None;
    }
    // Inteiros longos são identificadores: `f64` juntaria valores diferentes.
    if digits.len() > 15 && digits.iter().all(u8::is_ascii_digit) {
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
