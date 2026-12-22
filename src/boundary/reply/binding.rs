//! **The binding in force on the wire** (REMOTE §9.29, bl-2ee3): how the
//! `governing` reply spells the provider, model, effort and priority lane one
//! conversation's model calls run on, and how a seat reads it back.
//!
//! Beside [`workflow`](super::workflow) and in its shape — encoder and decoder
//! of one body in one file. The body **is a `roles` row** with one key more:
//! `role`, `provider`, `model`, `effort`, `priority` are spelled by the same
//! function that spells `reply/roles`' rows, so a seat reads a workspace's
//! default and a conversation's own with one reader, and `marked` says which
//! of the two this is.
//!
//! **`null` is a role with no entry**, the one state with no binding to
//! state; the decoder reads absence the same way (REMOTE §3.2: a post-floor
//! key an older server never wrote).

use serde_json::Value;

use super::rows::decode::role_row as row_of;
use super::rows::role_row;
use crate::boundary::codec::fields::bool_of;
use crate::config_edit::branch::model_mark::RoleBinding;

/// The binding as its body, or `null`.
pub(super) fn value(binding: Option<&RoleBinding>) -> Value {
    binding.map_or(Value::Null, |binding| {
        let mut body = role_row(&binding.row);
        if let Some(map) = body.as_object_mut() {
            map.insert("marked".to_owned(), Value::Bool(binding.marked));
        }
        body
    })
}

/// The inverse of [`value`] for a present, non-null value, read strictly.
pub(super) fn binding_of(v: &Value) -> Result<RoleBinding, String> {
    let o = v.as_object().ok_or("binding: not an object")?;
    Ok(RoleBinding {
        row: row_of(v)?,
        marked: bool_of(o, "marked")?,
    })
}
