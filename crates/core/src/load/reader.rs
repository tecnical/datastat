//! Leitura de um trecho do arquivo, registro a registro.
//!
//! Tudo é lido por posição, sem usar o cursor do descritor: várias threads leem o mesmo arquivo.

use super::{io_error, Encoding, Error, Options};
use csv::{ByteRecord, ReaderBuilder, StringRecord};
use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::ops::ControlFlow;

/// Limite de um registro: aspas não fechadas não podem levar o arquivo todo para a memória.
const MAX_RECORD: usize = 16 * 1024 * 1024;

/// Teto do que um registro faz o leitor consumir, com folga para o buffer e linhas vazias.
const MAX_CONSUMED: usize = MAX_RECORD + 1024 * 1024;

pub(super) fn read_at(file: &File, buffer: &mut [u8], position: u64) -> io::Result<usize> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_at(file, buffer, position)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::FileExt::seek_read(file, buffer, position)
    }
}

/// Os bytes de `position` até `end`.
pub(super) struct Source<'a> {
    pub file: &'a File,
    pub position: u64,
    pub end: u64,
}

impl Read for Source<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = self.end.saturating_sub(self.position);
        let size = left.min(buffer.len() as u64) as usize;
        if size == 0 {
            return Ok(0);
        }
        let read = read_at(self.file, &mut buffer[..size], self.position)?;
        self.position += read as u64;
        Ok(read)
    }
}

/// Primeiro byte a partir de `position` que não é quebra de linha.
pub(super) fn skip_breaks(file: &File, position: u64) -> Result<u64, Error> {
    let mut reader = BufReader::with_capacity(256, Source { file, position, end: u64::MAX });
    let mut position = position;
    loop {
        let buffer = reader.fill_buf().map_err(io_error)?;
        let breaks = buffer.iter().take_while(|&&b| b == b'\r' || b == b'\n').count();
        let done = breaks < buffer.len() || buffer.is_empty();
        position += breaks as u64;
        reader.consume(breaks);
        if done {
            return Ok(position);
        }
    }
}

/// Linha (a partir de 1) do registro que começa em cada deslocamento, em ordem qualquer.
/// O deslocamento do `csv` vem antes das quebras de linha pendentes, por isso elas são puladas.
pub(super) fn lines_at(file: &File, offsets: &[u64]) -> Result<Vec<u64>, Error> {
    let mut order: Vec<usize> = (0..offsets.len()).collect();
    order.sort_by_key(|&i| offsets[i]);
    let mut lines = vec![0; offsets.len()];
    let mut reader = BufReader::new(Source { file, position: 0, end: u64::MAX });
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

fn too_large(file: &File, offset: u64) -> Error {
    parse_error(file, offset, "record larger than 16 MiB (unclosed quote?)".into())
}

/// Interrompe a leitura quando um registro consome mais de `MAX_CONSUMED`.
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

/// Onde um trecho deve parar: no registro que começa em `at`.
/// `low` é o começo da sequência de `\r` e `\n` que termina em `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stop {
    pub low: u64,
    pub at: u64,
}

pub(super) struct Scanned {
    /// A leitura terminou exatamente onde devia: no `Stop`, ou no fim do arquivo.
    pub proven: bool,
    /// Posição depois do último registro entregue.
    pub end: u64,
}

/// Percorre os registros de `start` até `stop` (ou o fim), já validados como UTF-8:
/// (campos, deslocamento no arquivo, é cabeçalho).
#[allow(clippy::too_many_arguments)]
pub(super) fn scan(
    file: &File,
    len: u64,
    opts: &Options,
    start: u64,
    stop: Option<Stop>,
    width: &mut Option<usize>,
    mut visit: impl FnMut(&Fields<'_>, u64, bool) -> Result<ControlFlow<()>, Error>,
) -> Result<Scanned, Error> {
    // Uma linha sentinela depois do arquivo: se ela não voltar sozinha, há aspas abertas.
    let mark = if opts.delimiter == 0x1f { 0x1e } else { 0x1f };
    let sentinel = [mark; 4];
    let mut tail = vec![b'\n'];
    tail.extend_from_slice(&sentinel);
    tail.push(b'\n');

    let budget = Cell::new(MAX_CONSUMED);
    let inner = Source { file, position: start, end: len }.chain(tail.as_slice());
    let mut reader = ReaderBuilder::new()
        .delimiter(opts.delimiter)
        .quoting(opts.quoting)
        .has_headers(false)
        .flexible(true)
        .from_reader(Limited { inner, budget: &budget });
    let mut record = ByteRecord::new();
    let mut decoded: Vec<String> = Vec::new();
    let mut end = start;
    loop {
        let offset = start + reader.position().byte();
        budget.set(MAX_CONSUMED);
        let read = reader.read_byte_record(&mut record);
        if budget.get() == 0 {
            return Err(too_large(file, offset));
        }
        if !read.map_err(io_error)? {
            // A sentinela foi engolida por um campo entre aspas.
            return Err(Error::Io("unclosed quote".into()));
        }
        if record.len() == 1 && record.get(0) == Some(&sentinel[..]) {
            return Ok(Scanned { proven: stop.is_none(), end });
        }
        let after = start + reader.position().byte();
        // Mede o registro, sem as quebras pendentes: o resultado não depende de onde o trecho começa.
        if after - offset > MAX_RECORD as u64 - 8
            && after.saturating_sub(skip_breaks(file, offset)?) > MAX_RECORD as u64
        {
            return Err(too_large(file, offset));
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
        let flow = match opts.encoding {
            Encoding::Utf8 => {
                // Valida o registro no lugar e devolve o buffer: nenhuma alocação por linha.
                let text = match StringRecord::from_byte_record(record) {
                    Ok(text) => text,
                    Err(_) => {
                        let message = "the file is not valid UTF-8 (try the encoding option)";
                        return Err(parse_error(file, offset, message.into()));
                    }
                };
                let flow = visit(&Fields { values: Values::Utf8(&text), is_first }, offset, is_header)?;
                record = text.into_byte_record();
                flow
            }
            Encoding::Windows1252 => {
                decoded.resize_with(record.len(), String::new);
                for (buffer, bytes) in decoded.iter_mut().zip(&record) {
                    buffer.clear();
                    decode_windows_1252(bytes, buffer);
                }
                visit(&Fields { values: Values::Decoded(&decoded), is_first }, offset, is_header)?
            }
        };
        end = after;
        if flow.is_break() {
            return Ok(Scanned { proven: false, end });
        }
        if let Some(stop) = stop {
            if after >= stop.low {
                return Ok(Scanned { proven: after <= stop.at, end });
            }
        }
    }
}

/// Decodifica para dentro de `buffer`, que é reaproveitado: nenhuma alocação por campo depois
/// que ele tem tamanho.
fn decode_windows_1252(bytes: &[u8], buffer: &mut String) {
    let mut decoder = encoding_rs::WINDOWS_1252.new_decoder_without_bom_handling();
    // O decodificador não aumenta o `String`: o espaço é reservado antes.
    buffer.reserve(decoder.max_utf8_buffer_length(bytes.len()).unwrap_or(usize::MAX));
    let _ = decoder.decode_to_string(bytes, buffer, true);
}

enum Values<'a> {
    Utf8(&'a StringRecord),
    Decoded(&'a [String]),
}

/// Os campos de um registro, já como texto.
pub(super) struct Fields<'a> {
    values: Values<'a>,
    is_first: bool,
}

impl Fields<'_> {
    pub fn len(&self) -> usize {
        match self.values {
            Values::Utf8(record) => record.len(),
            Values::Decoded(fields) => fields.len(),
        }
    }

    /// O BOM sai só do primeiro campo do primeiro registro.
    pub fn get(&self, index: usize) -> &str {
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
