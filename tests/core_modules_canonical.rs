use fileblade::core_modules::canonical::{
    canonical_json, compact_ascii_json, fingerprint, path_id, python_float_hex, python_float_repr,
    scoped_path_id, sha256_hex, short_digest, stable_id, stable_id_bytes,
};
use serde_json::json;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

#[test]
fn ascii_encoding_matches_python_json_dumps() {
    assert_eq!(canonical_json(&json!("é")), "\"\\u00e9\"");
    assert_eq!(canonical_json(&json!("\u{1f600}")), "\"\\ud83d\\ude00\"");
    assert_eq!(
        canonical_json(&json!("line\n\ttab\u{7f}\"\\")),
        "\"line\\n\\ttab\\u007f\\\"\\\\\""
    );
    assert_eq!(
        canonical_json(&json!({"b": 1, "a": [true, false, null]})),
        "{\"a\":[true,false,null],\"b\":1}"
    );
    assert_eq!(
        compact_ascii_json(&json!({"b": 1, "a": 2})),
        "{\"b\":1,\"a\":2}",
        "the compact encoder keeps insertion order, as json.dumps does"
    );
}

#[test]
fn float_text_matches_python_repr_and_hex() {
    for (value, expected) in [
        (1.0f64, "1.0"),
        (-0.0, "-0.0"),
        (0.5, "0.5"),
        (1e16, "1e+16"),
        (1e15, "1000000000000000.0"),
        (1e-5, "1e-05"),
        (0.0001, "0.0001"),
        (1.5e300, "1.5e+300"),
        (-2.25, "-2.25"),
    ] {
        assert_eq!(python_float_repr(value), expected, "{value}");
    }
    assert_eq!(python_float_hex(1.0), "0x1.0000000000000p+0");
    assert_eq!(python_float_hex(-2.5), "-0x1.4000000000000p+1");
    assert_eq!(python_float_hex(0.0), "0x0.0p+0");
}

#[test]
fn hashing_helpers_match_the_python_shapes() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(stable_id(&["scope", "/path"]).len(), 16);
    assert_eq!(
        stable_id(&["scope", "/path"]),
        sha256_hex(b"scope\0/path")[..16].to_string()
    );
    assert_eq!(short_digest("value"), sha256_hex(b"value")[..8].to_string());
    assert_eq!(
        fingerprint(&json!({"a": 1})),
        sha256_hex(b"{\"a\":1}").to_string()
    );
}

#[test]
fn row_ids_hash_the_raw_path_bytes_rather_than_a_lossy_rendering() {
    let path = Path::new(OsStr::from_bytes(b"/tmp/repo-\xff/SKILL.md"));
    let mut preimage = b"project\0/tmp/repo-".to_vec();
    preimage.push(0xff);
    preimage.extend_from_slice(b"/SKILL.md");
    assert_eq!(
        scoped_path_id("project", path),
        sha256_hex(&preimage)[..16].to_string()
    );
    assert_ne!(
        scoped_path_id("project", path),
        stable_id(&["project", &path.to_string_lossy()])
    );
    assert_eq!(
        path_id(path),
        sha256_hex(path.as_os_str().as_bytes())[..16].to_string()
    );
    assert_eq!(stable_id_bytes(&[b"a", b"b"]), stable_id(&["a", "b"]));
}
