//! Reads the exact versions of the crypto crates from Cargo.lock so the
//! output manifest can report them (QUMAIL_DEP_<NAME>_VERSION).

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = std::fs::read_to_string("Cargo.lock").unwrap_or_default();
    for name in ["pqc_kyber", "pqc_dilithium", "ring", "actix-web", "sqlx"] {
        let version = lock
            .split("[[package]]")
            .find(|block| block.lines().any(|l| l.trim() == format!("name = \"{}\"", name)))
            .and_then(|block| {
                block
                    .lines()
                    .find_map(|l| l.trim().strip_prefix("version = \"").map(|v| v.trim_end_matches('"').to_string()))
            })
            .unwrap_or_else(|| "unknown".to_string());
        let var = format!("QUMAIL_DEP_{}_VERSION", name.to_uppercase().replace('-', "_"));
        println!("cargo:rustc-env={}={}", var, version);
    }
}
