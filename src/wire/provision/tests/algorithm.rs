//! The one algorithm every certificate is in, and what replacing its trust root
//! takes with it (REMOTE §15.5).

use super::super::{ensure, issue, mint};
use super::described;
use crate::registry::Grade;
use tempfile::TempDir;

/// **A rotation frees every name** (REMOTE §15.5): the leaves issued to other
/// boxes hang from the CA being replaced and go with it, so each may be issued
/// again under the new one — while another server's entry is left alone.
#[test]
fn a_rotation_frees_every_name_and_leaves_other_servers_entries() {
    let tmp = TempDir::new().expect("tmp");
    let dir = tmp.path().join("wire");
    ensure(&dir).expect("mint");
    issue(&dir, "shed", Grade::Foot).expect("issued");
    let elsewhere = dir.join("workspaces/home/client.pem");
    std::fs::create_dir_all(elsewhere.parent().expect("a parent")).expect("entry");
    std::fs::write(&elsewhere, "another server's").expect("entry");

    mint(&dir, "127.0.0.1:0", &[], true).expect("rotated");
    assert!(!dir.join("shed.pem").exists() && !dir.join("shed.key").exists());
    issue(&dir, "shed", Grade::Foot).expect("issued again");
    assert!(elsewhere.is_file());
}

/// Every certificate the mint writes is in the one algorithm, signed and keyed.
#[test]
fn every_certificate_is_ml_dsa_87() {
    let tmp = TempDir::new().expect("tmp");
    ensure(tmp.path()).expect("mint");
    for name in ["ca.pem", "server.pem", "client.pem", "window.pem"] {
        let said = described(&tmp.path().join(name), &["-text"]);
        assert!(said.contains("Signature Algorithm: ML-DSA-87"), "{said}");
        assert!(said.contains("Public Key Algorithm: ML-DSA-87"), "{said}");
    }
}
