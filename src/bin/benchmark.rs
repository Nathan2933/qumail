//! Independent cryptographic benchmark binary for QuMail.
//!
//! Run: `cargo run --release --bin benchmark`
//!
//! Does not change the messaging server (`cargo run --bin qumail`).
//! Timed regions contain only cryptographic work (no printing).
//!
//! ML-DSA sign/verify here use `pqc_dilithium` with one persistent keypair
//! (same primitive as `src/crypto/mldsa.rs` after stored-key reconstruction).
//!
//! Kyber encapsulate/decapsulate are timed via `pqc_kyber`. The chat receive
//! path decrypts AES with a stored shared secret and does not call Kyber
//! decapsulation today.

use std::fs::File;
use std::hint::black_box;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use pqc_dilithium::{verify as dilithium_verify, Keypair as DilithiumKeypair};
use pqc_kyber::{
    decapsulate as kyber_decapsulate, encapsulate as kyber_encapsulate, keypair as kyber_keypair,
};
use qumail::crypto::hybrid::HybridCrypto;
use qumail::crypto::utils::{decrypt_aes_gcm, encrypt_aes_gcm};
use rand::RngCore;
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey};
use ring::rand::SystemRandom;
use ring::signature::{self, KeyPair as RingKeyPair};

const WARMUP_FAST: usize = 50;
const ITERS_FAST: usize = 1000;
const WARMUP_SLOW: usize = 20;
const ITERS_SLOW: usize = 100;

const AES_SIZES: &[usize] = &[1024, 10 * 1024, 100 * 1024, 1024 * 1024];
const HYBRID_PLAINTEXT_BYTES: usize = 1024;

#[derive(Clone)]
struct BenchRow {
    algorithm: String,
    operation: String,
    message_size_bytes: u64,
    iterations: usize,
    avg_us: f64,
    median_us: f64,
    min_us: f64,
    max_us: f64,
    stddev_us: f64,
    throughput_mb_s: Option<f64>,
    label_note: &'static str,
}

fn parse_output_path() -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--output" || arg == "-o" {
            if let Some(path) = args.next() {
                return PathBuf::from(path);
            }
        } else if let Some(path) = arg.strip_prefix("--output=") {
            return PathBuf::from(path);
        } else if !arg.starts_with('-') {
            return PathBuf::from(arg);
        }
    }
    PathBuf::from("benchmark_results.csv")
}

fn main() {
    println!("QuMail crypto benchmark (release; std::time::Instant; no I/O in timers)");
    if let Ok(cwd) = std::env::current_dir() {
        println!("Working directory: {}", cwd.display());
    }
    println!();

    let mut rows: Vec<BenchRow> = Vec::new();

    println!("Running Kyber768 / ML-KEM (pqc_kyber)...");
    rows.extend(bench_kyber());

    println!("Running Dilithium3 / ML-DSA (pqc_dilithium, not app stub)...");
    rows.extend(bench_dilithium());

    println!("Running ECDH-P384 / ECDSA-P384 (ring, same as hybrid.rs)...");
    rows.extend(bench_ecdh());
    rows.extend(bench_ecdsa());

    println!("Running AES-256-GCM (src/crypto/utils.rs)...");
    rows.extend(bench_aes());

    println!("Running hybrid sender pipeline...");
    rows.push(bench_hybrid_sender());

    print_table(&rows);

    let csv_path = parse_output_path();
    write_csv(&csv_path, &rows).expect("failed to write benchmark CSV");
    println!();
    match std::fs::canonicalize(&csv_path) {
        Ok(abs) => println!("CSV written to: {}", abs.display()),
        Err(_) => println!("CSV written to: {}", csv_path.display()),
    }
}

fn bench_kyber() -> Vec<BenchRow> {
    let mut rng = rand::thread_rng();

    let keygen = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(kyber_keypair(&mut rng).expect("kyber keygen"));
    });

    let keys = kyber_keypair(&mut rng).expect("kyber setup keypair");
    let pk = keys.public;

    let encaps = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(kyber_encapsulate(&pk, &mut rng).expect("kyber encaps"));
    });

    let (ct, ss) = kyber_encapsulate(&keys.public, &mut rng).expect("kyber setup encaps");
    let sk = keys.secret;
    let recovered = kyber_decapsulate(&ct, &sk).expect("kyber setup decaps");
    assert_eq!(ss.as_ref(), recovered.as_ref(), "Kyber decaps must match encaps");

    let decaps = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(kyber_decapsulate(&ct, &sk).expect("kyber decaps"));
    });

    vec![
        row(
            "Kyber768",
            "keygen",
            0,
            ITERS_FAST,
            &keygen,
            None,
            "direct pqc_kyber::keypair (Kyber768); same crate as src/crypto/mlkem.rs",
        ),
        row(
            "Kyber768",
            "encapsulation",
            0,
            ITERS_FAST,
            &encaps,
            None,
            "direct pqc_kyber::encapsulate (not the Vec/PublicKey conversion wrapper)",
        ),
        row(
            "Kyber768",
            "decapsulation",
            0,
            ITERS_FAST,
            &decaps,
            None,
            "direct pqc_kyber::decapsulate (chat receive path does not call this)",
        ),
    ]
}

fn bench_dilithium() -> Vec<BenchRow> {
    let msg = b"QuMail ML-DSA benchmark message";

    let keygen = measure(WARMUP_SLOW, ITERS_SLOW, || {
        black_box(DilithiumKeypair::generate());
    });

    let keys = DilithiumKeypair::generate();
    let sign = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(keys.sign(msg));
    });

    let sig = keys.sign(msg);
    if dilithium_verify(&sig, msg, &keys.public).is_err() {
        panic!("Dilithium verify must succeed on setup");
    }

    let verify = measure(WARMUP_FAST, ITERS_FAST, || {
        let result = dilithium_verify(&sig, msg, &keys.public);
        black_box(result.is_ok());
        if result.is_err() {
            panic!("dilithium verify failed");
        }
    });

    vec![
        row(
            "Dilithium3",
            "keygen",
            0,
            ITERS_SLOW,
            &keygen,
            None,
            "direct pqc_dilithium::Keypair::generate (same crate as src/crypto/mldsa.rs)",
        ),
        row(
            "Dilithium3",
            "sign",
            msg.len() as u64,
            ITERS_FAST,
            &sign,
            None,
            "direct pqc_dilithium sign with one fixed keypair (app wrapper now signs with stored secret)",
        ),
        row(
            "Dilithium3",
            "verify",
            msg.len() as u64,
            ITERS_FAST,
            &verify,
            None,
            "direct pqc_dilithium::verify (same primitive as MLDSA::verify)",
        ),
    ]
}

fn bench_ecdh() -> Vec<BenchRow> {
    let rng = SystemRandom::new();

    let keygen = measure(WARMUP_FAST, ITERS_FAST, || {
        let sk = EphemeralPrivateKey::generate(&agreement::ECDH_P384, &rng).expect("ecdh keygen");
        black_box(sk.compute_public_key().expect("ecdh public"));
    });

    let peer_sk = EphemeralPrivateKey::generate(&agreement::ECDH_P384, &rng).expect("peer key");
    let peer_pk = peer_sk.compute_public_key().expect("peer public");
    let peer_pk_bytes = peer_pk.as_ref().to_vec();

    // ring consumes EphemeralPrivateKey in agree_ephemeral, so each iteration
    // generates a fresh ephemeral (same as HybridCrypto::encapsulate).
    let agree = measure(WARMUP_FAST, ITERS_FAST, || {
        let ephemeral = EphemeralPrivateKey::generate(&agreement::ECDH_P384, &rng).expect("eph");
        let _eph_pub = ephemeral.compute_public_key().expect("eph pub");
        let peer = UnparsedPublicKey::new(&agreement::ECDH_P384, &peer_pk_bytes);
        let secret = agreement::agree_ephemeral(ephemeral, &peer, |m| m.to_vec()).expect("agree");
        black_box(secret);
    });

    vec![
        row(
            "ECDH-P384",
            "keygen",
            0,
            ITERS_FAST,
            &keygen,
            None,
            "ring ECDH_P384 generate + compute_public_key (same as hybrid.rs)",
        ),
        row(
            "ECDH-P384",
            "key_agreement",
            0,
            ITERS_FAST,
            &agree,
            None,
            "ephemeral generate + public + agree_ephemeral vs fixed peer (sender-style)",
        ),
    ]
}

fn bench_ecdsa() -> Vec<BenchRow> {
    let rng = SystemRandom::new();
    let msg = b"QuMail ECDSA-P384 benchmark message";

    let keygen = measure(WARMUP_FAST, ITERS_FAST, || {
        let pkcs8 = signature::EcdsaKeyPair::generate_pkcs8(
            &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
            &rng,
        )
        .expect("ecdsa keygen");
        black_box(pkcs8);
    });

    let pkcs8 = signature::EcdsaKeyPair::generate_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        &rng,
    )
    .expect("ecdsa keygen");
    let pair = signature::EcdsaKeyPair::from_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        pkcs8.as_ref(),
        &rng,
    )
    .expect("ecdsa parse");
    let public_bytes = pair.public_key().as_ref().to_vec();

    let sign = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(pair.sign(&rng, msg).expect("ecdsa sign"));
    });

    let sig = pair.sign(&rng, msg).expect("ecdsa setup sig");
    let public = signature::UnparsedPublicKey::new(&signature::ECDSA_P384_SHA384_ASN1, &public_bytes);
    public.verify(msg, sig.as_ref()).expect("ecdsa setup verify");

    let verify = measure(WARMUP_FAST, ITERS_FAST, || {
        black_box(public.verify(msg, sig.as_ref()).expect("ecdsa verify"));
    });

    vec![
        row(
            "ECDSA-P384",
            "keygen",
            0,
            ITERS_FAST,
            &keygen,
            None,
            "ring ECDSA_P384_SHA384_ASN1_SIGNING generate_pkcs8",
        ),
        row(
            "ECDSA-P384",
            "sign",
            msg.len() as u64,
            ITERS_FAST,
            &sign,
            None,
            "ring ECDSA_P384_SHA384_ASN1 (same algorithm as HybridCrypto::hybrid_sign classical half)",
        ),
        row(
            "ECDSA-P384",
            "verify",
            msg.len() as u64,
            ITERS_FAST,
            &verify,
            None,
            "ring ECDSA_P384_SHA384_ASN1 verify",
        ),
    ]
}

fn bench_aes() -> Vec<BenchRow> {
    let mut rows = Vec::new();
    let mut rng = rand::thread_rng();
    let mut key = [0u8; 32];
    rng.fill_bytes(&mut key);

    let mut encrypt_rows = Vec::new();
    let mut decrypt_rows = Vec::new();

    for &size in AES_SIZES {
        let mut plaintext = vec![0u8; size];
        rng.fill_bytes(&mut plaintext);

        let (warmup, iters) = if size >= 100 * 1024 {
            (WARMUP_SLOW, ITERS_SLOW)
        } else {
            (WARMUP_FAST, ITERS_FAST)
        };

        let enc_samples = measure(warmup, iters, || {
            black_box(encrypt_aes_gcm(&plaintext, &key).expect("aes enc"));
        });
        let size_mb = size as f64 / (1024.0 * 1024.0);
        let enc_tp = size_mb / (mean(&enc_samples) / 1_000_000.0);

        encrypt_rows.push(row(
            "AES-256-GCM",
            "encrypt",
            size as u64,
            iters,
            &enc_samples,
            Some(enc_tp),
            "via src/crypto/utils.rs encrypt_aes_gcm (includes nonce + key setup)",
        ));

        let (ciphertext, nonce) = encrypt_aes_gcm(&plaintext, &key).expect("aes setup enc");
        let dec_samples = measure(warmup, iters, || {
            black_box(decrypt_aes_gcm(&ciphertext, &key, &nonce).expect("aes dec"));
        });
        let dec_tp = size_mb / (mean(&dec_samples) / 1_000_000.0);

        decrypt_rows.push(row(
            "AES-256-GCM",
            "decrypt",
            size as u64,
            iters,
            &dec_samples,
            Some(dec_tp),
            "via src/crypto/utils.rs decrypt_aes_gcm",
        ));
    }

    rows.extend(encrypt_rows);
    rows.extend(decrypt_rows);
    rows
}

fn bench_hybrid_sender() -> BenchRow {
    let hybrid = HybridCrypto::new().expect("hybrid init");
    let (public_key, secret_key) = hybrid.generate_hybrid_keypair().expect("hybrid keys");
    let dilithium = DilithiumKeypair::generate();
    let rng = SystemRandom::new();
    let ecdsa = signature::EcdsaKeyPair::from_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        &secret_key.classical_sig,
        &rng,
    )
    .expect("hybrid ecdsa");

    let mut plaintext = vec![0u8; HYBRID_PLAINTEXT_BYTES];
    rand::thread_rng().fill_bytes(&mut plaintext);

    let samples = measure(WARMUP_SLOW, ITERS_SLOW, || {
        let encapsulation = hybrid.encapsulate(&public_key).expect("hybrid encaps");
        let (ciphertext, nonce) =
            encrypt_aes_gcm(&plaintext, &encapsulation.combined_secret).expect("hybrid aes");
        let pqc_sig = dilithium.sign(&ciphertext);
        let classical_sig = ecdsa.sign(&rng, &ciphertext).expect("hybrid ecdsa sign");
        black_box((
            encapsulation.pqc_ciphertext,
            encapsulation.classical_ephemeral_public,
            ciphertext,
            nonce,
            pqc_sig,
            classical_sig,
        ));
    });

    row(
        "Hybrid",
        "sender_pipeline",
        HYBRID_PLAINTEXT_BYTES as u64,
        ITERS_SLOW,
        &samples,
        None,
        "HybridCrypto::encapsulate (Kyber + ECDH + SHA-384) + AES-GCM + pqc_dilithium sign + ECDSA sign; 1 KB payload; Dilithium is crate-direct, not mldsa.rs",
    )
}

fn measure<F: FnMut()>(warmup: usize, iters: usize, mut f: F) -> Vec<f64> {
    for _ in 0..warmup {
        f();
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let start = Instant::now();
        f();
        samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    samples
}

fn mean(samples: &[f64]) -> f64 {
    samples.iter().sum::<f64>() / samples.len() as f64
}

fn stats(samples: &[f64]) -> (f64, f64, f64, f64, f64) {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = sorted.len();
    let avg = mean(&sorted);
    let median = if n % 2 == 0 {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    } else {
        sorted[n / 2]
    };
    let min = sorted[0];
    let max = sorted[n - 1];
    let denom = if n > 1 { (n - 1) as f64 } else { 1.0 };
    let var = sorted
        .iter()
        .map(|x| {
            let d = x - avg;
            d * d
        })
        .sum::<f64>()
        / denom;
    (avg, median, min, max, var.sqrt())
}

fn row(
    algorithm: &str,
    operation: &str,
    message_size_bytes: u64,
    iterations: usize,
    samples: &[f64],
    throughput_mb_s: Option<f64>,
    label_note: &'static str,
) -> BenchRow {
    let (avg, median, min, max, stddev) = stats(samples);
    BenchRow {
        algorithm: algorithm.to_string(),
        operation: operation.to_string(),
        message_size_bytes,
        iterations,
        avg_us: avg,
        median_us: median,
        min_us: min,
        max_us: max,
        stddev_us: stddev,
        throughput_mb_s,
        label_note,
    }
}

fn fmt_time(us: f64) -> String {
    format!("{:>10.1} us", us)
}

fn table_name(row: &BenchRow) -> String {
    match (row.algorithm.as_str(), row.operation.as_str()) {
        ("Kyber768", "keygen") => "ML-KEM KeyGen".into(),
        ("Kyber768", "encapsulation") => "ML-KEM Encapsulation".into(),
        ("Kyber768", "decapsulation") => "ML-KEM Decapsulation".into(),
        ("Dilithium3", "keygen") => "ML-DSA KeyGen".into(),
        ("Dilithium3", "sign") => "ML-DSA Sign".into(),
        ("Dilithium3", "verify") => "ML-DSA Verify".into(),
        ("ECDH-P384", "keygen") => "ECDH-P384 KeyGen".into(),
        ("ECDH-P384", "key_agreement") => "ECDH-P384 Agreement".into(),
        ("ECDSA-P384", "keygen") => "ECDSA-P384 KeyGen".into(),
        ("ECDSA-P384", "sign") => "ECDSA Sign".into(),
        ("ECDSA-P384", "verify") => "ECDSA Verify".into(),
        ("AES-256-GCM", "encrypt") => {
            format!("AES-256-GCM {} Encrypt", size_label(row.message_size_bytes))
        }
        ("AES-256-GCM", "decrypt") => {
            format!("AES-256-GCM {} Decrypt", size_label(row.message_size_bytes))
        }
        ("Hybrid", "sender_pipeline") => "Hybrid Sender Pipeline".into(),
        _ => format!("{} {}", row.algorithm, row.operation),
    }
}

fn size_label(bytes: u64) -> &'static str {
    match bytes {
        1024 => "1 KB",
        10240 => "10 KB",
        102400 => "100 KB",
        1048576 => "1 MB",
        _ => "?",
    }
}

fn fmt_throughput(tp: Option<f64>) -> String {
    match tp {
        Some(v) => format!("{:>10.2} MB/s", v),
        None => format!("{:>15}", "n/a"),
    }
}

fn print_table(rows: &[BenchRow]) {
    println!();
    println!("================ QUMAIL CRYPTO BENCHMARK ================");
    println!();
    println!(
        "{:<36} {:>10} {:>12} {:>12} {:>12} {:>12} {:>12} {:>15}",
        "Operation", "Iters", "Average", "Median", "Min", "Max", "Std Dev", "Throughput"
    );
    println!("{}", "-".repeat(128));

    let mut last_group: Option<&str> = None;
    for r in rows {
        let group = r.algorithm.as_str();
        if last_group.map(|g| g != group).unwrap_or(false) {
            println!();
        }
        last_group = Some(group);
        println!(
            "{:<36} {:>10} {} {} {} {} {} {}",
            table_name(r),
            r.iterations,
            fmt_time(r.avg_us),
            fmt_time(r.median_us),
            fmt_time(r.min_us),
            fmt_time(r.max_us),
            fmt_time(r.stddev_us),
            fmt_throughput(r.throughput_mb_s)
        );
    }

    println!("{}", "=".repeat(64));
    println!();
    println!("Notes:");
    println!("  * Wall-clock after warmup; no console I/O inside timed regions.");
    println!("  * Fast ops: {} warmup + {} measured. Slower ops (ML-DSA KeyGen, AES >= 100 KB, hybrid): {} warmup + {} measured.",
        WARMUP_FAST, ITERS_FAST, WARMUP_SLOW, ITERS_SLOW);
    println!("  * ML-DSA rows use pqc_dilithium with one persistent keypair (same crate as app wrappers).");
    println!("  * ML-KEM encaps/decaps use pqc_kyber directly (receive path does not call decaps).");
    println!("  * Hybrid pipeline payload = {} bytes.", HYBRID_PLAINTEXT_BYTES);
    println!("  * AES throughput_mb_s is in benchmark_results.csv (size_MB / avg_seconds).");
    println!();
    println!("Per-row source:");
    for r in rows {
        println!("  - {}: {}", table_name(r), r.label_note);
    }
}

fn write_csv(path: &PathBuf, rows: &[BenchRow]) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    writeln!(
        f,
        "algorithm,operation,message_size_bytes,iterations,avg_us,median_us,min_us,max_us,stddev_us,throughput_mb_s"
    )?;
    for r in rows {
        let tp = r
            .throughput_mb_s
            .map(|v| format!("{:.6}", v))
            .unwrap_or_default();
        writeln!(
            f,
            "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
            csv_escape(&r.algorithm),
            csv_escape(&r.operation),
            r.message_size_bytes,
            r.iterations,
            r.avg_us,
            r.median_us,
            r.min_us,
            r.max_us,
            r.stddev_us,
            tp
        )?;
    }
    Ok(())
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
