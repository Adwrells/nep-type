//! The dictionary pack check used when Android maps the pack from its asset pack.
#![cfg(not(feature = "external-pack"))]
use neptype_engine::dictionary::{pack, pack_matches_manifest};

#[test]
fn only_the_manifest_pack_is_accepted() {
    let pack = pack();
    assert!(pack_matches_manifest(pack));
    assert!(!pack_matches_manifest(&pack[..pack.len() - 1]));
    assert!(!pack_matches_manifest(&[]));
    let mut other = pack[..64].to_vec();
    other[8] ^= 1;
    assert!(!pack_matches_manifest(&other));
}
