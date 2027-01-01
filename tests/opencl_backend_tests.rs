use std::sync::{Mutex, MutexGuard};

use btc_vanity::opencl_btc::{
    benchmark_btc_prefix, opencl_device_available, search_btc_prefix, OclConfig,
};

/// Makes the tests take turns with the device. Some drivers are not safe to
/// initialise from several threads at once, and searches never do that.
fn device_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|error| error.into_inner())
}

fn small_config() -> OclConfig {
    OclConfig {
        items: 4096,
        group: 64,
        ..OclConfig::default()
    }
}

#[test]
fn opencl_hits_all_verify_on_cpu() {
    let _guard = device_guard();
    if !opencl_device_available() {
        eprintln!("skipped: no OpenCL GPU device");
        return;
    }
    // A two-character prefix yields dozens of hits per dispatch, each
    // re-derived on the CPU from the reconstructed private key.
    let stats = benchmark_btc_prefix("ab", true, small_config(), 20).expect("benchmark runs");
    assert_eq!(stats.hash_mismatches, 0);
    assert!(stats.verified_hits > 0);
    // About 800 hits are expected, so chance alone stays well within 20%.
    let ratio = stats.verified_hits as f64 / stats.expected_hits;
    assert!(
        (0.8..1.2).contains(&ratio),
        "hit rate {ratio:.3} of expected (verified {}, expected {:.1})",
        stats.verified_hits,
        stats.expected_hits
    );
}

#[test]
fn opencl_case_insensitive_hits_verify() {
    let _guard = device_guard();
    if !opencl_device_available() {
        return;
    }
    let stats = benchmark_btc_prefix("zz", false, small_config(), 2).expect("benchmark runs");
    assert_eq!(stats.hash_mismatches, 0);
    assert!(stats.verified_hits > 0);
}

#[test]
fn opencl_search_returns_matching_wallet() {
    let _guard = device_guard();
    if !opencl_device_available() {
        return;
    }
    let pair = search_btc_prefix("Ab", true, small_config()).expect("search finds a match");
    assert!(pair.get_comp_address().starts_with("1Ab"));
    let secp = bitcoin::secp256k1::Secp256k1::new();
    let derived = bitcoin::PublicKey::from_private_key(&secp, pair.get_private_key());
    assert_eq!(&derived, pair.get_public_key());
}

#[test]
fn opencl_rejects_unsupported_patterns() {
    let _guard = device_guard();
    let cfg = small_config();
    for pattern in ["1abc", "abc0", "", "abcdefghijkmnopqrstuvwxyzA"] {
        assert!(search_btc_prefix(pattern, true, cfg).is_err(), "{pattern}");
    }
}
