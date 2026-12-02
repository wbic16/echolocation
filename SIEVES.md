# The Sieves — the intake contract for incoming phexts

Echolocation runs over shared media, and a shared medium admits strangers.
Jonas Piva's federation work met the failure mode directly: *poorly formed
federation phext contamination* — content arriving at a medium that is not
a phext at all, or not a well-formed one, and being parsed as if it were.
The sieves are the answer: an intake gate that every phext from an
external source passes **before** any part of this library parses it.

The gate is three sieves, applied in order. An input that fails any sieve
is refused with a receipt and is never parsed. The implementation is
`src/sieve.rs`; in this library the gate sits at the medium boundary —
`FileMedium` screens the medium's bytes on every read, so probes, echoes,
and signatures are only ever parsed from content that passed.

## Sieve 1 — Size

- **Rule:** an incoming phext is at most **50 MiB (52,428,800 bytes)**.
- **Checked first**, and checked cheaply: against a file's metadata
  before the file is read, against a stream by counting as it is read
  (the read aborts one byte past the cap), against an in-memory buffer by
  its length.
- **Receipt:** `size / too-large`, with the input's size.

## Sieve 2 — Binary refusal

- **Rule:** binary content from an external source is **never used,
  parsed, or decoded** — it is refused outright. There is no code path
  from this sieve to a decoder, a transcoder, or a decompression step;
  refusal is the only outcome, and it happens before any phext parsing
  is invoked.
- **Detection, two layers:**
  1. *Magic signatures* at offset 0 for the known binary families: ELF,
     PE, ZIP, gzip, PNG, JPEG, PDF, SQLite, WASM, Java class, Mach-O,
     bzip2, zstd, 7z.
  2. *Content heuristic:* over the leading 8 KiB sample, if more than
     30% of bytes are non-text (neither a phext delimiter, nor ASCII
     text, nor a potential UTF-8 sequence byte), the input is binary
     whatever family it belongs to.
- **Receipt:** `binary / binary-magic:<family>` or
  `binary / binary-content`, with the offset of the first non-text byte
  where one is identified.

## Sieve 3 — Encoding conformance

- **Rule:** every byte of the input must be one of:
  - a **phext structural delimiter** — libphext's own byte set
    (`LIBRARY_BREAK` 0x01, `CHAIN_BREAK` 0x02, `CHAIN_CLOSE` 0x03,
    `MORE_COWBELL` 0x07, `LINE_BREAK` 0x0A, `SCROLL_BREAK` 0x17,
    `SECTION_BREAK` 0x18, `CHAPTER_BREAK` 0x19, `BOOK_BREAK` 0x1A,
    `VOLUME_BREAK` 0x1C, `COLLECTION_BREAK` 0x1D, `SERIES_BREAK` 0x1E,
    `SHELF_BREAK` 0x1F), or
  - **text**: ASCII printable characters, tab, carriage return, or part
    of a well-formed UTF-8 multibyte sequence (no overlong encodings, no
    surrogates, nothing past U+10FFFF).
- Anything else — a NUL byte, a stray control character, a malformed or
  overlong UTF-8 sequence — is **non-conforming binary encoding** and is
  rejected. Phext is a byte format; its own rules, as implemented by
  libphext, define conformance — not generic text-file priors.
- **Receipt:** `encoding / non-conforming-byte` or
  `encoding / invalid-utf8`, with the offset of the first offending byte.

## Receipts

A rejection is a receipt, not a sample. It names the sieve, a
machine-readable reason code, and a byte offset or a size — **never any
part of the rejected content**. A sender (or an operator reading a log)
can learn *why* an input was refused and *where* it first offended,
without the refused bytes ever being republished by the refusal itself.

## Failure catalogue additions (companion to SPEC §10)

- **Oversized input at a medium:** refused at the size sieve before it
  is read in full. The medium's other content is untouched; the refusal
  is a local policy outcome, not a protocol error, and is never answered
  in-band.
- **Binary content at a medium:** refused at the binary sieve, never
  parsed, never decoded. A medium file that has been overwritten with
  binary content reads as a sieve refusal to the local operator — loud
  locally, silent on the wire: a responder never invents a probe from
  refused content, a prober never invents an echo (SPEC §10's silence
  rule, enforced at the gate).
- **Non-conforming encoding:** refused at the encoding sieve with the
  first offending offset. Overlong UTF-8 encodings of ASCII characters
  (the classic NUL-smuggling route) are invalid-utf8 refusals.
- **A phext that passes all three sieves** may still be a malformed
  *scroll* — that is SPEC §6.3's layer, unchanged: skipped, never
  answered, never crashing either side. The sieves decide whether bytes
  may be parsed as a phext at all; the protocol decides what a parsed
  scroll means.

## Dependencies

The sieve module adds **no dependencies**. It is `std` plus the crate's
existing tree:

- `libphext 0.6.6` — the reference implementation; its delimiter
  constants are the conformance authority.
- `xxhash-rust 0.8.21` — pre-existing (signature atoms); unused by the
  sieves.

## Copyright

Copyright (c) Phext, Inc.
