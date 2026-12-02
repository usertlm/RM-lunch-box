//! Pre-ported mods: hot mods a developer ported into `.hmod` content packs, listed in a
//! signed index. The launcher checks the index's signature, looks a mod up by its Modrinth
//! project, version and original jar SHA-512, and installs the pack only when its SHA-256
//! matches the signed entry. A forged index, a tampered pack or an entry for another engine
//! API is refused, and the launcher falls back to the jar-level port (phase A to C).

use rust_minecraft_release_sign::{verify_message, PublicKey};
use serde::Deserialize;

/// The pre-ported index: the engine API version it targets and its entries.
#[derive(Debug, Deserialize)]
pub struct Preport {
    pub api: String,
    pub mods: Vec<Mod>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct Mod {
    /// Modrinth project id (or slug).
    pub modrinth: String,
    /// Modrinth version id.
    pub version: String,
    /// The original jar's SHA-512, so a different file never matches.
    pub sha512: String,
    /// Where the pre-ported `.hmod` downloads from.
    pub pack_url: String,
    /// The pack's SHA-256.
    pub pack_sha256: String,
    /// What the pack covers.
    #[serde(default)]
    pub features: Vec<String>,
    /// What it doesn't.
    #[serde(default)]
    pub missing: Vec<String>,
}

/// The bytes a signature covers: the index's API version, then the index itself.
pub fn message(api: &str, bytes: &[u8]) -> Vec<u8> {
    let mut m = format!("rust-minecraft preport {api}\n").into_bytes();
    m.extend_from_slice(bytes);
    m
}

/// Verifies the index's signature and parses it. A forged or unsigned index, or one for
/// another engine API, is refused.
pub fn verify_index(
    bytes: &[u8],
    signature: &str,
    api: &str,
    keys: &[PublicKey],
) -> Result<Preport, String> {
    if !verify_message(&message(api, bytes), signature, keys) {
        return Err("the pre-ported index's signature doesn't match RustMinecraft's key.".into());
    }
    let index: Preport = serde_json::from_slice(bytes)
        .map_err(|e| format!("the pre-ported index doesn't parse: {e}"))?;
    if index.api != api {
        return Err(format!(
            "the pre-ported index is for API {}, not {api}.",
            index.api
        ));
    }
    Ok(index)
}

impl Preport {
    /// The entry for a Modrinth version whose original jar has this SHA-512.
    pub fn find(&self, modrinth: &str, version: &str, sha512: &str) -> Option<&Mod> {
        self.mods.iter().find(|m| {
            m.modrinth == modrinth && m.version == version && m.sha512 == sha512
        })
    }
}

/// A downloaded pack's SHA-256 must match the signed entry's.
pub fn check_pack(pack: &[u8], sha256: &str) -> Result<(), String> {
    let got = rust_minecraft_release_sign::sha256_hex(pack);
    if got.eq_ignore_ascii_case(sha256) {
        Ok(())
    } else {
        Err("the pre-ported pack doesn't match its signed SHA-256 (tampered?).".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_minecraft_release_sign::{sha256_hex, SigningKey};

    fn index_json(api: &str) -> String {
        format!(
            r#"{{"api":"{api}","mods":[{{"modrinth":"create","version":"v1","sha512":"aa",
                "pack_url":"https://x/create.hmod","pack_sha256":"{}",
                "features":["content"],"missing":["machines"]}}]}}"#,
            sha256_hex(b"pack")
        )
    }

    #[test]
    fn a_signed_index_is_verified_and_found() {
        let (key, _) = SigningKey::generate().unwrap();
        let bytes = index_json("0.2").into_bytes();
        let signature = key.sign_message(&message("0.2", &bytes));
        let index = verify_index(&bytes, &signature, "0.2", &[key.public()]).unwrap();
        let found = index.find("create", "v1", "aa").unwrap();
        assert_eq!(found.pack_sha256, sha256_hex(b"pack"));
        assert_eq!(found.features, ["content"]);
        assert_eq!(index.find("other", "v1", "aa"), None);
        assert!(check_pack(b"pack", &sha256_hex(b"pack")).is_ok());
    }

    #[test]
    fn a_forged_index_is_refused() {
        let (key, _) = SigningKey::generate().unwrap();
        let (other, _) = SigningKey::generate().unwrap();
        let bytes = index_json("0.2").into_bytes();
        // Signed by another key, or not signed at all.
        let other_sig = other.sign_message(&message("0.2", &bytes));
        assert!(verify_index(&bytes, &other_sig, "0.2", &[key.public()]).is_err());
        assert!(verify_index(&bytes, "garbage", "0.2", &[key.public()]).is_err());
    }

    #[test]
    fn a_tampered_pack_is_refused() {
        let e = check_pack(b"evil", &sha256_hex(b"good")).unwrap_err();
        assert!(e.contains("tampered"), "{e}");
    }

    #[test]
    fn an_index_for_another_api_is_refused() {
        let (key, _) = SigningKey::generate().unwrap();
        let bytes = index_json("0.2").into_bytes();
        let signature = key.sign_message(&message("0.2", &bytes));
        assert!(verify_index(&bytes, &signature, "0.3", &[key.public()]).is_err());
    }
}
