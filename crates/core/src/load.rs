mod reader;
mod split;
mod threads;

use reader::{lines_at, scan, Fields, Stop};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::File;
use std::ops::ControlFlow;
use std::path::Path;

pub use threads::{allowed_threads, ceiling_from_ini};

/// Código de texto que representa célula vazia.
pub const MISSING: u32 = u32::MAX;

/// Abaixo disto, dividir o arquivo custa mais do que rende.
const PARALLEL_MIN: u64 = 4 * 1024 * 1024;

const MAX_PIECES: usize = 256;

/// Tamanho não informado pelo sistema de arquivos: sem divisão em trechos.
const UNKNOWN_LEN: u64 = u64::MAX;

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
    /// Threads da carga; 0 usa todas as disponíveis.
    pub threads: usize,
    /// Só para testes: ignora o tamanho mínimo e corta o arquivo em trechos deste tamanho.
    #[doc(hidden)]
    pub chunk_bytes: Option<usize>,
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
            threads: 1,
            chunk_bytes: None,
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
    /// Falha da própria biblioteca.
    Internal(String),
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
            Error::Internal(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub struct Dataset {
    names: Vec<String>,
    columns: Vec<Column>,
    rows: usize,
    threads: usize,
    parallel_chunks: usize,
}

impl Dataset {
    /// Lê em duas passagens: a primeira define o tipo das colunas, a segunda carrega.
    /// Com várias threads, cada passagem divide o arquivo em trechos.
    pub fn from_path(path: &Path, opts: &Options) -> Result<Dataset, Error> {
        let meta = std::fs::metadata(path).map_err(io_error)?;
        if !meta.is_file() {
            return Err(Error::Io("the path is not a regular file".into()));
        }

        // Um único descritor para tudo: trocar o arquivo no caminho não mistura dados.
        let file = File::open(path).map_err(io_error)?;
        // Arquivos de `/proc` e de alguns sistemas FUSE informam tamanho zero: lê até o fim.
        let len = match file.metadata().map_err(io_error)?.len() {
            0 => UNKNOWN_LEN,
            len => len,
        };

        // O primeiro registro define as colunas e a largura, antes de dividir o arquivo.
        let mut width = None;
        let mut header = None;
        let head = scan(&file, len, opts, 0, None, &mut width, |fields, _, is_header| {
            header = Some(read_header(fields, is_header, opts)?);
            Ok(ControlFlow::Break(()))
        })?;
        let Some((names, selected)) = header else {
            return Err(Error::Empty);
        };

        let workers = match opts.threads {
            0 => threads::available(),
            n => n.min(MAX_PIECES),
        };
        // Os cortes são só um palpite: se o arquivo não puder ser lido aqui, a leitura em ordem
        // decide qual erro vence.
        let mut pieces = pieces(opts, len, workers);
        if pieces > 1
            && opts.chunk_bytes.is_none()
            && split::far_over_max(&file, head.end, len, opts.max_rows)
        {
            pieces = 1;
        }
        let cuts = match split::cuts(&file, len, head.end, pieces, opts.quoting, workers) {
            Err(Error::Io(_)) => Vec::new(),
            found => found?,
        };
        let input = Input { file: &file, len, opts, width, selected: &selected };
        let (accepted, parallel_chunks) = input.first_pass(chunks(&cuts), workers)?;
        let rows: usize = accepted.iter().map(|(_, count)| count.rows).sum();

        let first_text: Vec<Option<u64>> = (0..names.len())
            .map(|column| accepted.iter().find_map(|(_, count)| count.first_text[column]))
            .collect();
        let offsets: Vec<u64> = first_text.iter().flatten().copied().collect();
        let mut text_lines = lines_at(&file, &offsets)?.into_iter();
        let mut columns: Vec<Column> = first_text
            .iter()
            .map(|first| match first {
                None => Column::Numeric(vec![0.0; rows]),
                Some(_) => Column::Text {
                    codes: vec![0; rows],
                    dict: Vec::new(),
                    first_text_line: text_lines.next().unwrap_or(0),
                },
            })
            .collect();

        input.second_pass(&accepted, &mut columns, workers)?;

        Ok(Dataset { names, columns, rows, threads: workers, parallel_chunks })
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

    /// Threads que este `Dataset` pode usar.
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// Trechos lidos em paralelo na carga; 0 quando ela usou uma thread.
    #[doc(hidden)]
    pub fn parallel_chunks(&self) -> usize {
        self.parallel_chunks
    }
}

/// Nomes das colunas carregadas e suas posições dentro do registro.
fn read_header(
    fields: &Fields<'_>,
    is_header: bool,
    opts: &Options,
) -> Result<(Vec<String>, Vec<usize>), Error> {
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
    let selected: Vec<usize> = match &opts.columns {
        None => (0..all.len()).collect(),
        Some(wanted) => {
            if let Some(unknown) = wanted.iter().find(|w| !all.contains(w)) {
                return Err(Error::UnknownColumn(unknown.clone()));
            }
            (0..all.len()).filter(|&i| wanted.contains(&all[i])).collect()
        }
    };
    Ok((selected.iter().map(|&i| all[i].clone()).collect(), selected))
}

fn pieces(opts: &Options, len: u64, workers: usize) -> usize {
    if workers < 2 || len == UNKNOWN_LEN {
        return 1;
    }
    match opts.chunk_bytes {
        Some(size) => (len / size.max(1) as u64).min(64) as usize,
        None if len < PARALLEL_MIN => 1,
        None => workers,
    }
}

/// Um trecho do arquivo: começa em `start` e vai até `stop`, ou até o fim.
#[derive(Clone, Copy)]
struct Chunk {
    start: u64,
    stop: Option<Stop>,
}

fn chunks(cuts: &[Stop]) -> Vec<Chunk> {
    let starts = std::iter::once(0).chain(cuts.iter().map(|cut| cut.at));
    let stops = cuts.iter().copied().map(Some).chain(std::iter::once(None));
    starts.zip(stops).map(|(start, stop)| Chunk { start, stop }).collect()
}

/// O que a primeira passagem sabe de um trecho.
struct Count {
    rows: usize,
    /// Deslocamento do primeiro texto de cada coluna carregada.
    first_text: Vec<Option<u64>>,
    proven: bool,
}

/// O que todas as threads leem.
struct Input<'a> {
    file: &'a File,
    len: u64,
    opts: &'a Options,
    width: Option<usize>,
    selected: &'a [usize],
}

impl Input<'_> {
    fn count(&self, chunk: Chunk, limit: usize) -> Result<Count, Error> {
        let mut rows = 0;
        let mut first_text = vec![None; self.selected.len()];
        let mut width = self.width;
        let visit = |fields: &Fields<'_>, offset: u64, is_header: bool| -> Result<ControlFlow<()>, Error> {
            if !is_header {
                if rows == limit {
                    return Err(Error::TooManyRows { max: self.opts.max_rows });
                }
                rows += 1;
                for (&index, first) in self.selected.iter().zip(first_text.iter_mut()) {
                    let field = fields.get(index);
                    if first.is_none() && !field.is_empty() && number(field, self.opts.decimal).is_none() {
                        *first = Some(offset);
                    }
                }
            }
            Ok(ControlFlow::Continue(()))
        };
        let scanned =
            scan(self.file, self.len, self.opts, chunk.start, chunk.stop, &mut width, visit)?;
        Ok(Count { rows, first_text, proven: scanned.proven })
    }

    /// Conta os trechos em paralelo e os aceita em ordem. Do primeiro que der erro ou não
    /// provar o corte em diante, o arquivo é lido em uma thread: erros e linhas são os de sempre.
    /// Devolve os trechos aceitos e quantos deles foram lidos em paralelo.
    fn first_pass(
        &self,
        chunks: Vec<Chunk>,
        workers: usize,
    ) -> Result<(Vec<(Chunk, Count)>, usize), Error> {
        let max = self.opts.max_rows;
        let total = chunks.len();
        let counts = threads::map(chunks.clone(), workers, |chunk| self.count(chunk, max))?;
        let mut accepted = Vec::with_capacity(total);
        let mut rows = 0;
        for (chunk, count) in chunks.into_iter().zip(counts) {
            match count {
                Ok(count) if count.proven => {
                    rows += count.rows;
                    if rows > max {
                        return Err(Error::TooManyRows { max });
                    }
                    accepted.push((chunk, count));
                }
                Err(error) if chunk.stop.is_none() && rows == 0 => return Err(error),
                _ => {
                    let parallel = if total > 1 { accepted.len() } else { 0 };
                    let tail = Chunk { start: chunk.start, stop: None };
                    let count = self.count(tail, max - rows)?;
                    accepted.push((tail, count));
                    return Ok((accepted, parallel));
                }
            }
        }
        let parallel = if total > 1 { total } else { 0 };
        Ok((accepted, parallel))
    }

    /// Cada trecho escreve na sua fatia das colunas; os dicionários são unidos depois.
    fn second_pass(
        &self,
        accepted: &[(Chunk, Count)],
        columns: &mut [Column],
        workers: usize,
    ) -> Result<(), Error> {
        let mut rest: Vec<Slot<'_>> = columns
            .iter_mut()
            .map(|column| match column {
                Column::Numeric(values) => Slot::Numeric(values),
                Column::Text { codes, .. } => Slot::Text(codes),
            })
            .collect();
        let jobs: Vec<(Chunk, usize, Vec<Slot<'_>>)> = accepted
            .iter()
            .map(|(chunk, count)| {
                let slots = rest.iter_mut().map(|slot| slot.split_off(count.rows)).collect();
                (*chunk, count.rows, slots)
            })
            .collect();
        drop(rest);

        let mut local: Vec<Vec<Vec<String>>> =
            threads::map(jobs, workers, |(chunk, rows, slots)| self.fill(chunk, rows, slots))?
                .into_iter()
                .collect::<Result<_, _>>()?;

        for (index, column) in columns.iter_mut().enumerate() {
            let Column::Text { codes, dict, .. } = column else { continue };
            let mut rest: &mut [u32] = codes;
            let mut known: HashMap<String, u32> = HashMap::new();
            for ((_, count), dicts) in accepted.iter().zip(&mut local) {
                let part = take(&mut rest, count.rows);
                let texts = std::mem::take(&mut dicts[index]);
                if dict.is_empty() {
                    // Primeiro trecho com texto: os códigos dele já são os finais.
                    if accepted.len() > 1 {
                        known.extend(texts.iter().cloned().zip(0..));
                    }
                    *dict = texts;
                    continue;
                }
                let codes_of: Vec<u32> = texts
                    .into_iter()
                    .map(|text| {
                        *known.entry(text).or_insert_with_key(|text| {
                            dict.push(text.clone());
                            (dict.len() - 1) as u32
                        })
                    })
                    .collect();
                for code in part.iter_mut().filter(|code| **code != MISSING) {
                    *code = codes_of[*code as usize];
                }
            }
        }
        Ok(())
    }

    /// Devolve o dicionário local de cada coluna.
    fn fill(&self, chunk: Chunk, rows: usize, mut slots: Vec<Slot<'_>>) -> Result<Vec<Vec<String>>, Error> {
        let changed = || Error::Io("the file changed while being read".into());
        let mut dicts: Vec<Vec<String>> = vec![Vec::new(); slots.len()];
        let mut seen: Vec<HashMap<String, u32>> = vec![HashMap::new(); slots.len()];
        let mut row = 0;
        let mut width = self.width;
        let visit = |fields: &Fields<'_>, _: u64, is_header: bool| -> Result<ControlFlow<()>, Error> {
            if is_header {
                return Ok(ControlFlow::Continue(()));
            }
            if row == rows || self.selected.iter().any(|&i| i >= fields.len()) {
                return Err(changed());
            }
            let columns = self.selected.iter().zip(&mut slots).zip(&mut dicts).zip(&mut seen);
            for (((&index, slot), dict), codes_by_text) in columns {
                let field = fields.get(index);
                match slot {
                    Slot::Numeric(values) => {
                        values[row] = if field.is_empty() {
                            f64::NAN
                        } else {
                            number(field, self.opts.decimal).ok_or_else(changed)?
                        }
                    }
                    Slot::Text(codes) => {
                        codes[row] = if field.is_empty() {
                            MISSING
                        } else if let Some(code) = codes_by_text.get(field) {
                            *code
                        } else {
                            let code = dict.len() as u32;
                            dict.push(field.to_string());
                            codes_by_text.insert(field.to_string(), code);
                            code
                        }
                    }
                }
            }
            row += 1;
            Ok(ControlFlow::Continue(()))
        };
        let scanned = scan(self.file, self.len, self.opts, chunk.start, chunk.stop, &mut width, visit)
            .map_err(|_| changed())?;
        if !scanned.proven || row != rows {
            return Err(changed());
        }
        Ok(dicts)
    }
}

/// A fatia de uma coluna que um trecho preenche.
enum Slot<'a> {
    Numeric(&'a mut [f64]),
    Text(&'a mut [u32]),
}

impl<'a> Slot<'a> {
    /// Separa as primeiras `rows` posições.
    fn split_off(&mut self, rows: usize) -> Slot<'a> {
        match self {
            Slot::Numeric(rest) => Slot::Numeric(take(rest, rows)),
            Slot::Text(rest) => Slot::Text(take(rest, rows)),
        }
    }
}

fn take<'a, T>(rest: &mut &'a mut [T], count: usize) -> &'a mut [T] {
    let (head, tail) = std::mem::take(rest).split_at_mut(count);
    *rest = tail;
    head
}

fn io_error(error: impl fmt::Display) -> Error {
    Error::Io(error.to_string())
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
