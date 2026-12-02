//! The Sieves — the intake gate for incoming phexts. See SIEVES.md for the
//! contract this module implements.
//!
//! Every phext arriving from an external source passes three sieves, in
//! order, before any part of this library parses it:
//!
//! 1. SIZE — an incoming phext is at most [`MAX_PHEXT_BYTES`] bytes.
//! 2. BINARY REFUSAL — binary content is refused outright. It is never
//!    used, parsed, decoded, or transcoded anywhere in this library; the
//!    refusal below runs before any phext parsing is invoked, and there is
//!    no code path from a refusal to a decoder.
//! 3. ENCODING CONFORMANCE — every byte must be a phext structural
//!    delimiter (libphext's own byte set) or part of a valid UTF-8 text
//!    sequence. Anything else is non-conforming binary encoding and is
//!    rejected at the first offending offset.
//!
//! A rejection is a receipt, not a sample: it names the sieve, a reason
//! code, and a byte offset or size. It never carries the offending bytes.

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// The largest incoming phext, in bytes: 50 MiB.
pub const MAX_PHEXT_BYTES: u64 = 50 * 1024 * 1024;

/// How much of an input the binary-content heuristic samples.
const BINARY_SAMPLE_BYTES: usize = 8192;

/// Which sieve rejected an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sieve {
    Size,
    Binary,
    Encoding,
}

impl fmt::Display for Sieve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sieve::Size => write!(f, "size"),
            Sieve::Binary => write!(f, "binary"),
            Sieve::Encoding => write!(f, "encoding"),
        }
    }
}

/// A sieve rejection receipt. Carries numbers and codes only — never any
/// part of the rejected content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub sieve: Sieve,
    /// Machine-readable reason: "too-large", a binary family label
    /// (e.g. "binary-magic:elf"), "binary-content",
    /// "non-conforming-byte", or "invalid-utf8".
    pub code: &'static str,
    /// Byte offset of the first offending byte, where one exists.
    pub offset: Option<usize>,
    /// Input size in bytes, where known.
    pub size: Option<u64>,
}

impl Rejection {
    fn new(sieve: Sieve, code: &'static str) -> Rejection {
        Rejection {
            sieve,
            code,
            offset: None,
            size: None,
        }
    }
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sieve rejection [{}] {}", self.sieve, self.code)?;
        if let Some(o) = self.offset {
            write!(f, " at offset {}", o)?;
        }
        if let Some(s) = self.size {
            write!(f, " (size {})", s)?;
        }
        Ok(())
    }
}

impl std::error::Error for Rejection {}

/// The ways screening a file can fail: a rejection, or an io error that is
/// not the input's fault.
#[derive(Debug)]
pub enum ScreenError {
    Rejected(Rejection),
    Io(io::Error),
}

impl fmt::Display for ScreenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScreenError::Rejected(r) => write!(f, "{}", r),
            ScreenError::Io(e) => write!(f, "io error: {}", e),
        }
    }
}

impl std::error::Error for ScreenError {}

impl From<Rejection> for ScreenError {
    fn from(r: Rejection) -> Self {
        ScreenError::Rejected(r)
    }
}

impl From<io::Error> for ScreenError {
    fn from(e: io::Error) -> Self {
        ScreenError::Io(e)
    }
}

// ---------------------------------------------------------------------------
// Byte classification — libphext's delimiter set is the authority.
// ---------------------------------------------------------------------------

/// Phext structural delimiter bytes, taken from libphext's own constants
/// (libphext::phext): library/chain/cowbell/line breaks and the 3D–10D
/// dimensional breaks.
fn is_delimiter(b: u8) -> bool {
    matches!(
        b,
        libphext::phext::LIBRARY_BREAK_U8
            | libphext::phext::CHAIN_BREAK_U8
            | libphext::phext::CHAIN_CLOSE_U8
            | libphext::phext::MORE_COWBELL_U8
            | libphext::phext::LINE_BREAK_U8
            | libphext::phext::SCROLL_BREAK_U8
            | libphext::phext::SECTION_BREAK_U8
            | libphext::phext::CHAPTER_BREAK_U8
            | libphext::phext::BOOK_BREAK_U8
            | libphext::phext::VOLUME_BREAK_U8
            | libphext::phext::COLLECTION_BREAK_U8
            | libphext::phext::SERIES_BREAK_U8
            | libphext::phext::SHELF_BREAK_U8
    )
}

/// Bytes that are ordinary text at the ASCII level: printable characters
/// plus tab and carriage return (line-ending whitespace of plain text).
fn is_text_ascii(b: u8) -> bool {
    matches!(b, 0x09 | 0x0D | 0x20..=0x7E)
}

/// Text-ish for the binary heuristic: a delimiter, ASCII text, or a byte
/// that could belong to a multibyte UTF-8 sequence.
fn is_textish(b: u8) -> bool {
    is_delimiter(b) || is_text_ascii(b) || b >= 0x80
}

// ---------------------------------------------------------------------------
// Sieve 2 — binary refusal. Magic signatures first, then a content
// heuristic over the leading sample. Refusal is the only outcome: nothing
// here parses, decodes, or transforms the bytes.
// ---------------------------------------------------------------------------

/// Known binary family signatures at offset 0, with receipt labels.
const MAGICS: &[(&str, &[u8])] = &[
    ("binary-magic:elf", b"\x7fELF"),
    ("binary-magic:pe", b"MZ"),
    ("binary-magic:zip", b"PK\x03\x04"),
    ("binary-magic:gzip", b"\x1f\x8b"),
    ("binary-magic:png", b"\x89PNG\r\n\x1a\n"),
    ("binary-magic:jpeg", b"\xff\xd8\xff"),
    ("binary-magic:pdf", b"%PDF"),
    ("binary-magic:sqlite", b"SQLite format 3\0"),
    ("binary-magic:wasm", b"\0asm"),
    ("binary-magic:java-class", b"\xca\xfe\xba\xbe"),
    ("binary-magic:macho", b"\xfe\xed\xfa\xce"),
    ("binary-magic:macho", b"\xce\xfa\xed\xfe"),
    ("binary-magic:bzip2", b"BZh"),
    ("binary-magic:zstd", b"\x28\xb5\x2f\xfd"),
    ("binary-magic:7z", b"7z\xbc\xaf\x27\x1c"),
];

fn check_binary(bytes: &[u8]) -> Result<(), Rejection> {
    for (code, magic) in MAGICS {
        if bytes.starts_with(magic) {
            let mut r = Rejection::new(Sieve::Binary, code);
            r.offset = Some(0);
            r.size = Some(bytes.len() as u64);
            return Err(r);
        }
    }
    let sample = &bytes[..bytes.len().min(BINARY_SAMPLE_BYTES)];
    if !sample.is_empty() {
        let mut first_nontext: Option<usize> = None;
        let mut nontext = 0usize;
        for (i, &b) in sample.iter().enumerate() {
            if !is_textish(b) {
                nontext += 1;
                if first_nontext.is_none() {
                    first_nontext = Some(i);
                }
            }
        }
        // More than 30% non-text bytes in the sample: binary content,
        // whatever family it belongs to.
        if nontext * 100 > sample.len() * 30 {
            let mut r = Rejection::new(Sieve::Binary, "binary-content");
            r.offset = first_nontext;
            r.size = Some(bytes.len() as u64);
            return Err(r);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Sieve 3 — encoding conformance. A left-to-right walk: single bytes must
// be delimiters or ASCII text; multibyte sequences must be well-formed
// UTF-8 (no overlongs, no surrogates, nothing past U+10FFFF).
// ---------------------------------------------------------------------------

fn check_encoding(bytes: &[u8]) -> Result<(), Rejection> {
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            if is_delimiter(b) || is_text_ascii(b) {
                i += 1;
            } else {
                let mut r = Rejection::new(Sieve::Encoding, "non-conforming-byte");
                r.offset = Some(i);
                return Err(r);
            }
        } else {
            let len = match b {
                0xC2..=0xDF => 2,
                0xE0..=0xEF => 3,
                0xF0..=0xF4 => 4,
                _ => {
                    let mut r = Rejection::new(Sieve::Encoding, "invalid-utf8");
                    r.offset = Some(i);
                    return Err(r);
                }
            };
            if i + len > bytes.len() {
                let mut r = Rejection::new(Sieve::Encoding, "invalid-utf8");
                r.offset = Some(i);
                return Err(r);
            }
            let mut cp: u32 = (b as u32) & (0x7F >> len);
            let mut ok = true;
            for k in 1..len {
                let c = bytes[i + k];
                if c & 0xC0 != 0x80 {
                    ok = false;
                    break;
                }
                cp = (cp << 6) | (c as u32 & 0x3F);
            }
            let min: u32 = match len {
                2 => 0x80,
                3 => 0x800,
                _ => 0x10000,
            };
            if !ok || cp < min || cp > 0x10FFFF || (0xD800..0xE000).contains(&cp) {
                let mut r = Rejection::new(Sieve::Encoding, "invalid-utf8");
                r.offset = Some(i);
                return Err(r);
            }
            i += len;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The gate
// ---------------------------------------------------------------------------

fn check_size(size: u64) -> Result<(), Rejection> {
    if size > MAX_PHEXT_BYTES {
        let mut r = Rejection::new(Sieve::Size, "too-large");
        r.size = Some(size);
        return Err(r);
    }
    Ok(())
}

/// Screen an in-memory input through all three sieves, in order.
/// Passing this gate is what entitles bytes to be parsed as a phext.
pub fn screen_bytes(bytes: &[u8]) -> Result<(), Rejection> {
    check_size(bytes.len() as u64)?;
    check_binary(bytes)?;
    check_encoding(bytes)?;
    Ok(())
}

/// Screen a file and return its bytes. The size sieve runs on the file's
/// metadata first, so an oversized file is refused before it is read.
pub fn screen_file(path: &Path) -> Result<Vec<u8>, ScreenError> {
    let meta = fs::metadata(path)?;
    check_size(meta.len())?;
    let bytes = fs::read(path)?;
    // The file may have grown between metadata and read; screen_bytes
    // re-runs the size sieve on the actual bytes.
    screen_bytes(&bytes)?;
    Ok(bytes)
}

/// Screen a stream, counting as it reads: the read aborts one byte past
/// the cap, so an oversized stream is refused without being consumed.
pub fn screen_reader<R: Read>(mut reader: R) -> Result<Vec<u8>, ScreenError> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        check_size(buf.len() as u64)?;
    }
    screen_bytes(&buf)?;
    Ok(buf)
}
