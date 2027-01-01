//! **The certificates' own algorithm** (REMOTE §15.5): a trust root whose CA,
//! server leaf and client key are all ML-DSA-87 authenticates both ways, and a
//! device's own ML-DSA-87 key does so under either root.

use super::*;
use crate::registry::Grade;
use crate::test_support::wire::{Device, rooted};
use crate::wire::provision;
use rustls::SignatureScheme;

/// A provider that verifies ML-DSA-87 and nothing else, so a handshake under it
/// proves every signature in it was one — the chain's and the handshake's own.
fn strict() -> Arc<CryptoProvider> {
    let whole = provider();
    let mapping: Vec<_> = whole
        .signature_verification_algorithms
        .mapping
        .iter()
        .filter(|(scheme, _)| *scheme == SignatureScheme::ML_DSA_87)
        .copied()
        .collect();
    let (_, all) = *mapping.first().expect("the provider has ML-DSA-87");
    Arc::new(CryptoProvider {
        signature_verification_algorithms: rustls::crypto::WebPkiSupportedAlgorithms {
            all,
            mapping: Box::leak(mapping.into_boxed_slice()),
        },
        ..rustls::crypto::aws_lc_rs::default_provider()
    })
}

/// `device`'s leaf under the root in `dir`, signed as the door signs it, and
/// the material a client then holds.
fn seated(dir: &std::path::Path, device: &Device) -> Material {
    provision::sign(dir, "phone", Grade::Operator, &device.public).expect("signed");
    let text = |name: &str| std::fs::read_to_string(dir.join(name)).expect("a PEM");
    let claimed = serde_json::json!({ "ca": text("ca.pem"), "cert": text("phone.pem") });
    device.material(&dir.join("entry"), &claimed, "127.0.0.1:0")
}

/// **The proof the move rests on**: an ML-DSA-87 CA, an ML-DSA-87 server leaf
/// and a client signing with its own ML-DSA-87 key complete mutual TLS, on the
/// shipping provider and on one that can verify nothing else.
#[test]
fn an_ml_dsa_87_trust_root_authenticates_both_ways() {
    let tmp = TempDir::new().expect("tmp");
    mint(tmp.path());
    let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
    let client = seated(tmp.path(), &Device::new());
    for provider in [provider(), strict()] {
        let (_, server) = shake(
            server_with(&server, Arc::clone(&provider)).expect("server"),
            client_with(&client, provider).expect("client"),
        )
        .expect("both ends verified");
        assert_eq!(server.peer_certificates().map(<[_]>::len), Some(1));
    }
}

/// The rollout's middle: a server still on its P-256 root serves a client whose
/// own key is already ML-DSA-87, and one whose key is still P-256.
#[test]
fn a_p256_trust_root_serves_a_device_key_of_either_algorithm() {
    for device in [Device::new(), Device::p256()] {
        let tmp = TempDir::new().expect("tmp");
        rooted(tmp.path(), &["ec", "-pkeyopt", "ec_paramgen_curve:P-256"]);
        let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
        let client = seated(tmp.path(), &device);
        shake(
            server_config(&server).expect("server"),
            client_config(&client).expect("client"),
        )
        .expect("both ends verified");
    }
}
