//! **The certificates' own algorithm** (REMOTE §15.5): a trust root whose CA,
//! server leaf and client key are all ML-DSA-87 authenticates both ways, and a
//! P-256 key or signature anywhere in either chain is refused.
//!
//! Each refusal is held to one end by giving the other rustls' whole provider,
//! which accepts P-256 — so the refusal can only be the shipping one's.

use super::*;
use crate::registry::Grade;
use crate::test_support::wire::{Device, rooted};
use crate::wire::provision;

/// A peer that still verifies every algorithm rustls does, P-256 among them.
fn whole() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// A trust root from before ML-DSA: a P-256 CA and P-256 leaves.
fn p256(dir: &std::path::Path) {
    rooted(dir, &["ec", "-pkeyopt", "ec_paramgen_curve:P-256"]);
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
/// and a client signing with its own ML-DSA-87 key complete mutual TLS on the
/// shipping provider, which can verify nothing else.
#[test]
fn an_ml_dsa_87_trust_root_authenticates_both_ways() {
    let tmp = TempDir::new().expect("tmp");
    mint(tmp.path());
    let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
    let client = seated(tmp.path(), &Device::new());
    let (_, server) = shake(
        server_config(&server).expect("server"),
        client_config(&client).expect("client"),
    )
    .expect("both ends verified");
    assert_eq!(server.peer_certificates().map(<[_]>::len), Some(1));
}

/// How many certificates the server verified once `client` dialled it, or the
/// refusal. No certificate at all is a peer that reaches the
/// registration door and never the wire (REMOTE §15.2).
fn presented(server: Arc<ServerConfig>, client: &Material) -> Result<usize, String> {
    let client = client_with(client, whole()).expect("client");
    shake(server, client).map(|(_, server)| server.peer_certificates().map_or(0, <[_]>::len))
}

/// **The server names ML-DSA-87 as the only signature it verifies.** So a client
/// whose own key is P-256, though the ML-DSA-87 CA signed its leaf, has nothing
/// it may present, and is nobody.
#[test]
fn a_p256_client_key_is_nobody_to_the_server() {
    let schemes = provider()
        .signature_verification_algorithms
        .supported_schemes();
    assert_eq!(schemes, [SignatureScheme::ML_DSA_87]);

    let tmp = TempDir::new().expect("tmp");
    mint(tmp.path());
    let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
    let client = seated(tmp.path(), &Device::p256());
    let control = server_with(&server, whole()).expect("server");
    assert_eq!(presented(control, &client), Ok(1));
    let shipping = server_config(&server).expect("server");
    assert_eq!(presented(shipping, &client), Ok(0));
}

/// **A P-256 CA vouches for nobody**: a client whose own key is ML-DSA-87 is
/// refused under one, because the signature on its leaf is the CA's.
#[test]
fn a_leaf_a_p256_ca_signed_is_refused_by_the_server() {
    let tmp = TempDir::new().expect("tmp");
    p256(tmp.path());
    let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
    let client = seated(tmp.path(), &Device::new());
    let control = server_with(&server, whole()).expect("server");
    assert_eq!(presented(control, &client), Ok(1));
    let shipping = server_config(&server).expect("server");
    let refusal = presented(shipping, &client).expect_err("refused");
    assert!(refusal.starts_with("server refused"), "{refusal}");
}

/// **The client refuses P-256**: a server presenting a P-256 leaf under a P-256
/// CA is not one it will speak to.
#[test]
fn the_client_refuses_a_p256_server() {
    let tmp = TempDir::new().expect("tmp");
    p256(tmp.path());
    let server = material(tmp.path(), Role::Server, "127.0.0.1:0");
    let client = seated(tmp.path(), &Device::new());
    let serve = || server_with(&server, whole()).expect("server");
    shake(serve(), client_with(&client, whole()).expect("client")).expect("the control");
    shake(serve(), client_config(&client).expect("client")).expect_err("refused");
}
