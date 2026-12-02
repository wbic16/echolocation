//! Sieve tests (SIEVES.md). The gate's promises, checked:
//! conforming phexts pass; binary is refused, never decoded; non-conforming
//! encoding is rejected at the first offending offset; 50 MiB is the cap;
//! receipts carry no offending content.

use echolocation::sieve::{
    screen_bytes, screen_file, screen_reader, Rejection, Sieve, MAX_PHEXT_BYTES,
};
use libphext::phext;
use std::io::Cursor;

/// A small conforming phext: two scrolls in two books, with multibyte
/// UTF-8 text — built through libphext, never hand-rolled.
fn conforming_phext() -> Vec<u8> {
    let mut doc = String::new();
    doc.push_str("echolocation/signature 1\nname: test harness\n");
    doc.push(phext::SCROLL_BREAK);
    doc.push_str("héllo — multibyte ✓ text\n");
    doc.push(phext::BOOK_BREAK);
    doc.push_str("second book, plain text\n");
    doc.push(phext::SHELF_BREAK);
    doc.into_bytes()
}

#[test]
fn conforming_phext_passes_all_sieves() {
    assert!(screen_bytes(&conforming_phext()).is_ok());
}

#[test]
fn empty_input_passes() {
    // A missing medium reads as an empty document (SPEC §10); the gate
    // must not invent an offense for silence.
    assert!(screen_bytes(&[]).is_ok());
}

#[test]
fn binary_magics_are_refused() {
    let families: &[&[u8]] = &[
        b"\x7fELF\x02\x01\x01\0",
        b"MZ\x90\0\x03\0\0\0",
        b"PK\x03\x04\x14\0\0\0",
        b"\x1f\x8b\x08\0\0\0\0\0",
        b"\x89PNG\r\n\x1a\n\0\0\0\r",
        b"\xff\xd8\xff\xe0\0\x10JFIF",
        b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n",
        b"SQLite format 3\0\x10\0\0\0",
        b"\0asm\x01\0\0\0",
        b"\xca\xfe\xba\xbe\0\0\0\x34",
    ];
    for magic in families {
        let mut blob = magic.to_vec();
        blob.extend_from_slice(&[0u8; 64]);
        let r = screen_bytes(&blob).unwrap_err();
        assert_eq!(r.sieve, Sieve::Binary, "magic {:?}", &magic[..4]);
        assert!(r.code.starts_with("binary-magic:"), "code {}", r.code);
        assert_eq!(r.offset, Some(0));
    }
}

#[test]
fn magicless_binary_is_refused_by_content() {
    // No known signature: a repeating sweep of control bytes (skipping
    // the phext delimiter values) is binary whatever family it is.
    let mut blob = Vec::new();
    let mut b: u8 = 0x04;
    while blob.len() < 512 {
        if !matches!(b, 0x07 | 0x0A | 0x17..=0x1A | 0x1C..=0x1F) {
            blob.push(b);
        }
        b = if b >= 0x1F { 0x04 } else { b + 1 };
    }
    let r = screen_bytes(&blob).unwrap_err();
    assert_eq!(r.sieve, Sieve::Binary);
    assert_eq!(r.code, "binary-content");
}

#[test]
fn nul_byte_is_non_conforming_at_its_offset() {
    let r = screen_bytes(b"abc\0def").unwrap_err();
    assert_eq!(r.sieve, Sieve::Encoding);
    assert_eq!(r.code, "non-conforming-byte");
    assert_eq!(r.offset, Some(3));
}

#[test]
fn stray_control_byte_is_non_conforming() {
    // 0x0B (vertical tab) is neither a phext delimiter nor text.
    let r = screen_bytes(b"line one\x0bline two").unwrap_err();
    assert_eq!(r.code, "non-conforming-byte");
    assert_eq!(r.offset, Some(8));
}

#[test]
fn invalid_utf8_is_rejected_at_its_offset() {
    let r = screen_bytes(b"ok \xff\xfe").unwrap_err();
    assert_eq!(r.sieve, Sieve::Encoding);
    assert_eq!(r.code, "invalid-utf8");
    assert_eq!(r.offset, Some(3));
}

#[test]
fn overlong_utf8_is_rejected() {
    // U+0000 written in two bytes is an overlong encoding — and a classic
    // smuggling route for a NUL that a naive scan would wave through.
    let r = screen_bytes(b"\xc0\x80").unwrap_err();
    assert_eq!(r.code, "invalid-utf8");
    assert_eq!(r.offset, Some(0));
}

#[test]
fn exactly_at_cap_passes_size() {
    let at_cap = vec![b'a'; MAX_PHEXT_BYTES as usize];
    assert!(screen_bytes(&at_cap).is_ok());
}

#[test]
fn one_byte_over_cap_is_refused_by_size() {
    let over = vec![b'a'; MAX_PHEXT_BYTES as usize + 1];
    let r = screen_bytes(&over).unwrap_err();
    assert_eq!(r.sieve, Sieve::Size);
    assert_eq!(r.code, "too-large");
    assert_eq!(r.size, Some(MAX_PHEXT_BYTES + 1));
}

#[test]
fn size_sieve_fires_before_binary() {
    // An oversized binary blob is refused for its size: the cheapest,
    // earliest fact about it, and the receipt says so.
    let mut over = b"\x7fELF".to_vec();
    over.resize(MAX_PHEXT_BYTES as usize + 1, 0);
    let r = screen_bytes(&over).unwrap_err();
    assert_eq!(r.sieve, Sieve::Size);
}

#[test]
fn receipts_carry_no_offending_content() {
    let secret = b"TOPSECRET-PAYLOAD";
    let mut blob = b"\x7fELF".to_vec();
    blob.extend_from_slice(secret);
    let r: Rejection = screen_bytes(&blob).unwrap_err();
    let receipt = format!("{}", r);
    assert!(!receipt.contains("TOPSECRET"), "receipt leaked: {}", receipt);
}

#[test]
fn screen_file_rejects_oversize_by_metadata() {
    let path = std::env::temp_dir().join(format!("sieve-test-{}-over", std::process::id()));
    let f = std::fs::File::create(&path).unwrap();
    f.set_len(MAX_PHEXT_BYTES + 1).unwrap();
    drop(f);
    let err = screen_file(&path).unwrap_err();
    let _ = std::fs::remove_file(&path);
    match err {
        echolocation::sieve::ScreenError::Rejected(r) => {
            assert_eq!(r.sieve, Sieve::Size);
            assert_eq!(r.code, "too-large");
        }
        other => panic!("expected size rejection, got {}", other),
    }
}

#[test]
fn screen_file_accepts_conforming() {
    let path = std::env::temp_dir().join(format!("sieve-test-{}-ok", std::process::id()));
    std::fs::write(&path, conforming_phext()).unwrap();
    let bytes = screen_file(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(bytes, conforming_phext());
}

#[test]
fn screen_reader_aborts_past_cap() {
    let over = vec![b'a'; MAX_PHEXT_BYTES as usize + 4096];
    let err = screen_reader(Cursor::new(over)).unwrap_err();
    match err {
        echolocation::sieve::ScreenError::Rejected(r) => assert_eq!(r.sieve, Sieve::Size),
        other => panic!("expected size rejection, got {}", other),
    }
}

#[test]
fn file_medium_refuses_a_binary_medium() {
    use echolocation::{FileMedium, Medium};
    let path = std::env::temp_dir().join(format!("sieve-test-{}-bin", std::process::id()));
    std::fs::write(&path, b"\x89PNG\r\n\x1a\nnot a phext").unwrap();
    let mut medium = FileMedium::new(path.clone());
    let result = medium.read();
    let _ = std::fs::remove_file(&path);
    let err = result.unwrap_err();
    assert!(
        format!("{}", err).contains("binary"),
        "expected a sieve refusal, got: {}",
        err
    );
}

#[test]
fn file_medium_reads_a_conforming_medium() {
    use echolocation::{FileMedium, Medium};
    let path = std::env::temp_dir().join(format!("sieve-test-{}-med", std::process::id()));
    let doc = conforming_phext();
    std::fs::write(&path, &doc).unwrap();
    let mut medium = FileMedium::new(path.clone());
    let read = medium.read().unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(read.as_bytes(), doc.as_slice());
}
