use csv::{ByteRecord, ReaderBuilder, StringRecord};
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

#[derive(Clone, Copy)]
pub enum Encoding {
    Utf8,
    Windows1252,
}

pub struct Options {
    pub delimiter: u8,
    pub decimal: u8,
    pub header: bool,
    pub quoting: bool,
    pub max_rows: usize,
    pub encoding: Encoding,
    /// `None` carrega todas as colunas.
    pub columns: Option<Vec<String>>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            delimiter: b',',
            decimal: b'.',
            header: true,
            quoting: true,
            max_rows: 5_000_000,
            encoding: Encoding::Utf8,
            columns: None,
        }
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
    Empty,
    /// Lista de colunas inválida para a análise pedida.
    Columns { message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "read error: {m}"),
            Error::Parse { line, message } => write!(f, "line {line}: {message}"),
            Error::TooManyRows { max } => write!(f, "file exceeds maxRows ({max})"),
            Error::UnknownColumn(c) => write!(f, "unknown column: {c}"),
            Error::NotNumeric { column, line } => {
                write!(f, "column {column} is not numeric (text at line {line})")
            }
            Error::DuplicateColumn(c) => write!(f, "duplicate column in header: {c}"),
            Error::Empty => write!(f, "the file is empty"),
            Error::Columns { message } => f.write_str(message),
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
            return Err(Error::Io("the path is not a regular file".into()));
        }

        // Um único descritor para as duas passagens: trocar o arquivo no caminho não mistura dados.
        let file = File::open(path).map_err(io_error)?;
        let mut names: Vec<String> = Vec::new();
        let mut text_offset: Vec<Option<u64>> = Vec::new();
        // Posições, dentro do registro, das colunas carregadas.
        let mut selected: Vec<usize> = Vec::new();
        let mut rows = 0usize;
        let mut started = false;
        scan(&file, opts, |fields, offset, is_header| {
            if !started {
                started = true;
                let all: Vec<String> = if is_header {
                    (0..fields.len()).map(|i| fields.get(i).to_string()).collect()
                } else {
                    (0..fields.len()).map(|i| i.to_string()).collect()
                };
                if is_header {
                    let mut seen = HashSet::new();
                    if let Some(dup) = all.iter().find(|n| !seen.insert(n.as_str())) {
                        return Err(Error::DuplicateColumn(dup.clone()));
                    }
                }
                selected = match &opts.columns {
                    None => (0..all.len()).collect(),
                    Some(wanted) => {
                        if let Some(unknown) = wanted.iter().find(|w| !all.contains(w)) {
                            return Err(Error::UnknownColumn(unknown.clone()));
                        }
                        (0..all.len()).filter(|&i| wanted.contains(&all[i])).collect()
                    }
                };
                names = selected.iter().map(|&i| all[i].clone()).collect();
                text_offset = vec![None; names.len()];
                if is_header {
                    return Ok(());
                }
            }
            if rows == opts.max_rows {
                return Err(Error::TooManyRows { max: opts.max_rows });
            }
            rows += 1;
            for (&index, first) in selected.iter().zip(text_offset.iter_mut()) {
                let field = fields.get(index);
                if first.is_none() && !field.is_empty() && number(field, opts.decimal).is_none() {
                    *first = Some(offset);
                }
            }
            Ok(())
        })?;
        if !started {
            return Err(Error::Empty);
        }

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
            let changed = || Error::Io("the file changed while being read".into());
            loaded += 1;
            if selected.iter().any(|&i| i >= fields.len()) {
                return Err(changed());
            }
            for ((&index, column), codes_by_text) in selected.iter().zip(&mut columns).zip(&mut seen) {
                let field = fields.get(index);
                match column {
                    Column::Numeric(values) => values.push(if field.is_empty() {
                        f64::NAN
                    } else {
                        number(field, opts.decimal).ok_or_else(changed)?
                    }),
                    Column::Text { codes, dict, .. } => codes.push(if field.is_empty() {
                        MISSING
                    } else if let Some(code) = codes_by_text.get(field) {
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
            return Err(Error::Io("the file changed while being read".into()));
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
            return Err(io::Error::other("record too large"));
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
    mut visit: impl FnMut(&Fields<'_>, u64, bool) -> Result<(), Error>,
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
    let mut decoded: Vec<String> = Vec::new();
    loop {
        let offset = reader.position().byte();
        budget.set(MAX_RECORD);
        let read = reader.read_byte_record(&mut record);
        if budget.get() == 0 {
            return Err(parse_error(
                file,
                offset,
                "record larger than 16 MiB (unclosed quote?)".into(),
            ));
        }
        if !read.map_err(io_error)? {
            // A sentinela foi engolida por um campo entre aspas.
            return Err(Error::Io("unclosed quote".into()));
        }
        if record.len() == 1 && record.get(0) == Some(&sentinel[..]) {
            return Ok(());
        }
        if record.iter().any(|field| field.windows(sentinel.len()).any(|w| w == sentinel)) {
            return Err(parse_error(file, offset, "unclosed quote".into()));
        }
        let expected = *width.get_or_insert(record.len());
        if record.len() != expected {
            let message = format!("{} fields, expected {expected}", record.len());
            return Err(parse_error(file, offset, message));
        }
        let is_first = offset == 0;
        let is_header = is_first && opts.header;
        match opts.encoding {
            Encoding::Utf8 => {
                // Valida o registro no lugar e devolve o buffer: nenhuma alocação por linha.
                let text = match StringRecord::from_byte_record(std::mem::take(&mut record)) {
                    Ok(text) => text,
                    Err(_) => {
                        let message = "the file is not valid UTF-8 (try the encoding option)";
                        return Err(parse_error(file, offset, message.into()));
                    }
                };
                visit(&Fields { values: Values::Utf8(&text), is_first }, offset, is_header)?;
                record = text.into_byte_record();
            }
            Encoding::Windows1252 => {
                decoded.resize_with(record.len(), String::new);
                for (buffer, bytes) in decoded.iter_mut().zip(&record) {
                    buffer.clear();
                    buffer.push_str(&encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes).0);
                }
                visit(&Fields { values: Values::Decoded(&decoded), is_first }, offset, is_header)?;
            }
        }
    }
}

enum Values<'a> {
    Utf8(&'a StringRecord),
    Decoded(&'a [String]),
}

/// Os campos de um registro, já como texto.
struct Fields<'a> {
    values: Values<'a>,
    is_first: bool,
}

impl Fields<'_> {
    fn len(&self) -> usize {
        match self.values {
            Values::Utf8(record) => record.len(),
            Values::Decoded(fields) => fields.len(),
        }
    }

    /// O BOM sai só do primeiro campo do primeiro registro.
    fn get(&self, index: usize) -> &str {
        let field = match self.values {
            Values::Utf8(record) => &record[index],
            Values::Decoded(fields) => &fields[index],
        };
        if self.is_first && index == 0 {
            field.strip_prefix('\u{feff}').unwrap_or(field)
        } else {
            field
        }
    }
}

/// Número finito no formato de `decimal`. Zero à esquerda indica código, não número.
fn number(field: &str, decimal: u8) -> Option<f64> {
    let field = field.trim_matches(' ');
    let digits = field.strip_prefix(['-', '+']).unwrap_or(field).as_bytes();
    if digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit() {
        return None;
    }
    if digits.iter().all(u8::is_ascii_digit) {
        // Inteiros longos ou com `+` são identificadores (chaves, telefones).
        if digits.len() > 15 || field.starts_with('+') {
            return None;
        }
        // Inteiro curto: exato em `f64`, sem passar pelo `parse`.
        if !digits.is_empty() {
            let value = digits.iter().fold(0u64, |v, &d| v * 10 + u64::from(d - b'0')) as f64;
            return Some(if field.starts_with('-') { -value } else { value });
        }
    }
    let value: f64 = if decimal == b',' {
        if field.contains('.') {
            return None;
        }
        parse_comma(field)?
    } else {
        field.parse().ok()?
    };
    value.is_finite().then_some(value)
}

/// Troca a vírgula por ponto em um buffer na pilha; só campos enormes alocam.
fn parse_comma(field: &str) -> Option<f64> {
    let mut buffer = [0u8; 64];
    let Some(copy) = buffer.get_mut(..field.len()) else {
        return field.replace(',', ".").parse().ok();
    };
    copy.copy_from_slice(field.as_bytes());
    copy.iter_mut().filter(|b| **b == b',').for_each(|b| *b = b'.');
    std::str::from_utf8(copy).ok()?.parse().ok()
}
