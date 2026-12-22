//! Unit tests for the off-heap store: accounting, refusal, lifecycle.

use oxihybrid_static_store::*;

#[test]
fn roundtrip_put_get() {
    let mut s = Store::with_capacity(1024);
    assert!(s.put(fnv1a(b"lang:en_us"), b"hello world").is_ok());
    assert_eq!(s.get(fnv1a(b"lang:en_us")), Some(&b"hello world"[..]));
    assert_eq!(s.entries(), 1);
    assert_eq!(s.used(), 11);
}

#[test]
fn overwrite_accounts_delta() {
    let mut s = Store::with_capacity(100);
    s.put(1, &[0u8; 40]).unwrap();
    s.put(1, &[0u8; 10]).unwrap(); // frees 30
    assert_eq!(s.used(), 10);
    s.put(1, &[0u8; 90]).unwrap(); // 10 -> 90 = 90 total
    assert_eq!(s.used(), 90);
    assert_eq!(s.entries(), 1);
}

#[test]
fn capacity_refuses_but_overwrite_within_budget_ok() {
    let mut s = Store::with_capacity(50);
    s.put(1, &[1u8; 40]).unwrap();
    assert!(s.put(2, &[2u8; 11]).is_err()); // 51 > 50
    assert!(s.put(1, &[3u8; 50]).is_ok());  // overwrite, same budget
    assert_eq!(s.used(), 50);
    assert_eq!(s.entries(), 1);
}

#[test]
fn remove_and_clear() {
    let mut s = Store::with_capacity(64);
    s.put(7, b"abc").unwrap();
    assert!(s.remove(7));
    assert!(!s.remove(7));
    assert_eq!(s.used(), 0);
    s.put(8, b"xy").unwrap();
    s.clear();
    assert_eq!(s.entries(), 0);
    assert_eq!(s.used(), 0);
    assert!(s.get(8).is_none());
}

#[test]
fn missing_get_is_none_and_empty_value_is_legal() {
    let s = Store::with_capacity(8);
    assert!(s.get(42).is_none());
    let mut s = s;
    s.put(42, b"").unwrap();
    assert_eq!(s.get(42), Some(&b""[..]));
    assert_eq!(s.used(), 0);
}

#[test]
fn fnv1a_matches_reference_vectors() {
    // Reference FNV-1a 64 values (the Java side mirrors these constants).
    assert_eq!(fnv1a(b""), 0xcbf29ce484222325);
    assert_eq!(fnv1a(b"a"), 0xaf63dc4c8601ec8c);
    assert_eq!(fnv1a(b"foobar"), 0x85944171f73967e8);
}
