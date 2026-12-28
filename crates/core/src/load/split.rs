//! Palpite de onde cortar o arquivo. Quem prova cada corte é a leitura do trecho anterior.

use super::reader::{read_at, skip_breaks, Source, Stop};
use super::{io_error, Error};
use crate::threads;
use std::fs::File;
use std::io::{BufRead, BufReader};

const BOM: &[u8] = b"\xef\xbb\xbf";

/// Maior trecho de quebras de linha antes de um corte. Acima disso não se corta: o limite de
/// tamanho de um registro conta essas quebras, e o resultado tem de ser o de uma thread.
const MAX_BLANK: u64 = 64 * 1024;

/// Cortes crescentes em `(from, len)`, no máximo `pieces - 1`.
///
/// Cada um fica depois do primeiro `\n` que, pela paridade das aspas, está fora de um campo.
/// Sem `\n` assim dentro da parte (um campo enorme, ou quebras só de `\r`), a parte não é cortada.
pub(super) fn cuts(
    file: &File,
    len: u64,
    from: u64,
    pieces: usize,
    quoting: bool,
    workers: usize,
) -> Result<Vec<Stop>, Error> {
    let size = len.saturating_sub(from) / pieces.max(1) as u64;
    if pieces < 2 || size == 0 {
        return Ok(Vec::new());
    }
    let start_of = |piece: usize| from + piece as u64 * size;

    // Aspas de cada parte anterior a um limite: a paridade acumulada diz se o limite
    // cai dentro de um campo.
    let counts: Vec<Result<u64, Error>> = if quoting {
        let parts: Vec<usize> = (0..pieces - 1).collect();
        threads::map(parts, workers, |i| quotes(file, start_of(i), start_of(i + 1)))?
    } else {
        (0..pieces - 1).map(|_| Ok(0)).collect()
    };

    let mut cuts: Vec<Stop> = Vec::new();
    let mut inside = false;
    for (piece, count) in counts.into_iter().enumerate() {
        inside ^= count? % 2 == 1;
        let boundary = start_of(piece + 1);
        let Some(newline) = next_newline(file, boundary, boundary + size, inside, quoting)? else {
            continue;
        };
        let at = skip_breaks(file, newline + 1)?;
        let previous = cuts.last().map_or(from, |cut| cut.at);
        if at <= previous || at >= len || at - newline > MAX_BLANK || starts_with_bom(file, at)? {
            continue;
        }
        let mut low = newline;
        let is_break = |byte| matches!(byte, Some(b'\r' | b'\n'));
        while low > from && at - low <= MAX_BLANK && is_break(byte_at(file, low - 1)?) {
            low -= 1;
        }
        if at - low > MAX_BLANK {
            continue;
        }
        cuts.push(Stop { low, at });
    }
    Ok(cuts)
}

/// O arquivo tem muito mais linhas do que `max_rows`, a julgar pelo começo dos dados? Uma thread
/// para na linha excedente; dividir leria o arquivo todo antes de dar o mesmo erro.
pub(super) fn far_over_max(file: &File, from: u64, len: u64, max_rows: usize) -> bool {
    let mut sample = vec![0; 64 * 1024];
    // Uma falha aqui só muda o palpite: a leitura em ordem a encontra de novo.
    let read = read_at(file, &mut sample, from).unwrap_or(0);
    over_limit(&sample[..read], len.saturating_sub(from), max_rows)
}

/// Com margem de 2 vezes, para um começo de linhas curtas não custar o paralelismo.
fn over_limit(sample: &[u8], bytes: u64, max_rows: usize) -> bool {
    let lines = sample.iter().filter(|&&b| b == b'\n').count() as u128;
    !sample.is_empty() && u128::from(bytes) * lines / sample.len() as u128 > max_rows as u128 * 2
}

fn quotes(file: &File, start: u64, end: u64) -> Result<u64, Error> {
    let mut reader = BufReader::with_capacity(64 * 1024, Source { file, position: start, end });
    let mut count = 0u64;
    loop {
        let buffer = reader.fill_buf().map_err(io_error)?;
        if buffer.is_empty() {
            return Ok(count);
        }
        count += buffer.iter().filter(|&&b| b == b'"').count() as u64;
        let used = buffer.len();
        reader.consume(used);
    }
}

fn next_newline(
    file: &File,
    start: u64,
    end: u64,
    mut inside: bool,
    quoting: bool,
) -> Result<Option<u64>, Error> {
    let mut reader = BufReader::new(Source { file, position: start, end });
    let mut position = start;
    loop {
        let buffer = reader.fill_buf().map_err(io_error)?;
        if buffer.is_empty() {
            return Ok(None);
        }
        for &byte in buffer {
            if quoting && byte == b'"' {
                inside = !inside;
            } else if byte == b'\n' && !inside {
                return Ok(Some(position));
            }
            position += 1;
        }
        let used = buffer.len();
        reader.consume(used);
    }
}

fn byte_at(file: &File, position: u64) -> Result<Option<u8>, Error> {
    let mut byte = [0u8; 1];
    let read = read_at(file, &mut byte, position).map_err(io_error)?;
    Ok((read == 1).then_some(byte[0]))
}

/// O leitor de CSV apaga um BOM no começo do que lê: um trecho não pode começar por ele.
fn starts_with_bom(file: &File, position: u64) -> Result<bool, Error> {
    for (i, &expected) in BOM.iter().enumerate() {
        if byte_at(file, position + i as u64)? != Some(expected) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn cuts_of(name: &str, content: &[u8], pieces: usize) -> Vec<Stop> {
        let path = std::env::temp_dir().join(format!("datastat-split-{}-{name}", std::process::id()));
        File::create(&path).unwrap().write_all(content).unwrap();
        let file = File::open(&path).unwrap();
        let found = cuts(&file, content.len() as u64, 0, pieces, true, 2).unwrap();
        std::fs::remove_file(&path).unwrap();
        found
    }

    #[test]
    fn cut_skips_newlines_inside_quotes() {
        let content = b"a\n\"x\ny\"\nz\n";
        let mut found = 0;
        for pieces in 2..=content.len() {
            let cuts = cuts_of("quotes", content, pieces);
            assert!(cuts.iter().all(|cut| content[cut.at as usize] != b'y'), "{pieces}: {cuts:?}");
            found += cuts.len();
        }
        assert!(found > 0);
    }

    #[test]
    fn cut_lands_after_crlf_and_blank_lines() {
        let cuts = cuts_of("crlf", b"a\r\n\r\nb\r\n", 4);
        assert_eq!(cuts, vec![Stop { low: 1, at: 5 }]);
    }

    #[test]
    fn a_file_far_over_max_rows_is_not_split() {
        let sample = b"aaaaaaaaa\n".repeat(100); // 10 bytes por linha
        assert!(over_limit(&sample, 10_000_000, 1000));
        assert!(!over_limit(&sample, 10_000_000, 1_000_000));
        assert!(!over_limit(&sample, 10_000_000, 600_000)); // margem de 2 vezes
        assert!(!over_limit(b"sem quebra", 10_000_000, 1));
        assert!(!over_limit(b"", 10_000_000, 1));
    }

    #[test]
    fn no_cut_after_a_long_run_of_blank_lines() {
        let mut content = b"a\n".to_vec();
        content.extend(std::iter::repeat_n(b'\n', 100_000));
        content.extend_from_slice(b"b\n");
        assert!(cuts_of("blank", &content, 4).is_empty());
    }

    #[test]
    fn no_cut_before_bom_or_with_only_cr() {
        assert!(cuts_of("bom", b"a\n\xef\xbb\xbfb\n", 2).is_empty());
        assert!(cuts_of("cr", b"a\rb\rc\rd\r", 4).is_empty());
    }
}
