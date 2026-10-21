# QuMail

Quantum-safe messaging: ML-KEM-768 (Kyber) and ML-DSA-65 (Dilithium), each
paired with classical P-384 (ECDH / ECDSA), and AES-256-GCM for the payload.
Rust (actix-web) + SQLite backend, React frontend.

## Start and test

```bash
docker compose up --build            # API on http://localhost:8080
docker compose run --rm test         # unit + HTTP tests, then a live end-to-end run against the API
docker compose run --rm batch        # every scenario in scenarios/ -> ./results
```

No API keys or accounts are needed. Without Docker:

```bash
cargo run                            # API on http://localhost:8081 (PORT)
cargo test                           # everything except the live test
QUMAIL_LIVE_API=http://localhost:8081 cargo test --test live -- --ignored
cd frontend && npm install && npm run dev   # UI on http://localhost:5173
```

CI (`.github/workflows/ci.yml`) runs `cargo test` and the same compose stack.

## HTTP API

All routes are under `/api/v1/`. The OpenAPI 3.1 document is
[`openapi.json`](openapi.json) and is also served at `GET /api/v1/openapi.json`.
The test `p2_openapi_matches_the_running_service` fails if the served
document differs from the file or a documented operation is not routed.

| Area | Routes |
|---|---|
| Probes | `GET /health`, `GET /ready` (also under `/api/v1/`) |
| Auth | `POST /auth/register`, `POST /auth/login` |
| Messages | `POST /messages`, `GET /messages/{user_id}`, `GET /messages/{id}/trace`, `POST /messages/{id}/tamper` |
| Jobs | `POST /jobs/benchmark`, `POST /jobs/encrypt-file`, `GET /jobs/{id}` |
| Files | `GET /files/{key}?expires=…&signature=…` |
| Other | `/users`, `/security/*`, `/admin/*`, `/admin-auth/*`, `/benchmarks` |

### Background jobs

`POST /api/v1/jobs/benchmark` and `POST /api/v1/jobs/encrypt-file` answer
`202 {"job_id": …}` with a `Location` header. `GET /api/v1/jobs/{id}` returns
`status` (`queued`, `running`, `succeeded`, `failed`), `progress` (0–100),
the result with its manifest, and signed download `links.files`.

* **benchmark** times ML-KEM, ML-DSA, the hybrid scheme and AES-GCM.
  Body: `iterations`, `payload_bytes`, `seed`, `callback_url` (all optional).
  Writes `results.csv` and `results.json`.
* **encrypt-file** encrypts a file for a recipient (and signs it when
  `sender_email` is given). Send a multipart `file` with `recipient_email`,
  or JSON with a `file_url`. Writes `<name>.qumail.json` and `report.json`.

With `callback_url`, the final job document is POSTed there with:

```
X-QuMail-Timestamp: <unix seconds>
X-QuMail-Signature: sha256=<hex HMAC-SHA256(CALLBACK_SIGNING_SECRET, "<timestamp>.<body>")>
```

Jobs still queued or running when the service stops are marked `failed`
with `JOB_INTERRUPTED` on the next start.

### Safe retries

Every POST accepts `Idempotency-Key`. The same key with the same request
returns the stored response with `Idempotent-Replayed: true`; the work is not
done again. The same key with a different request returns
`409 IDEMPOTENCY_KEY_REUSED`. 5xx responses are not stored, so they can be
retried with the same key. Keys are kept for `IDEMPOTENCY_TTL_HOURS`.

### Files in, files out

Inputs come in as a multipart upload or a `file_url`. Outputs are stored
under `STORAGE_DIR` on local disk and returned as links signed with
HMAC-SHA256 that expire after `LINK_TTL_SECONDS`. There is no S3 store;
the storage module is where one would plug in.

### Errors

Every error has one shape:

```json
{"error": {"code": "RECIPIENT_NOT_FOUND", "message": "Recipient not found", "retryable": false, "details": {}}}
```

| Code | Status | Meaning |
|---|---|---|
| `INVALID_JSON`, `INVALID_PATH`, `INVALID_QUERY` | 400 | Request could not be parsed |
| `VALIDATION_ERROR`, `MISSING_FIELD` | 400 | A field is missing or wrong |
| `INVALID_ITERATIONS`, `INVALID_PAYLOAD_SIZE` | 400 | Benchmark settings out of range |
| `INVALID_CALLBACK_URL`, `INVALID_FILE_URL` | 400 | Not an absolute http(s) URL |
| `MISSING_FILE`, `INVALID_MULTIPART`, `INVALID_FILE_KEY` | 400 | Upload problems |
| `INVALID_TAMPER_TARGET` | 400 | Tamper target is not ciphertext or a signature |
| `INVALID_IDEMPOTENCY_KEY` | 400 | Key empty, too long or not visible ASCII |
| `UNAUTHORIZED` | 401 | Bad credentials |
| `INVALID_LINK_SIGNATURE`, `LINK_EXPIRED` | 403 | Download link tampered with or expired |
| `ROUTE_NOT_FOUND` | 404 | No such route (or wrong method for it) |
| `NOT_FOUND`, `MESSAGE_NOT_FOUND`, `JOB_NOT_FOUND`, `FILE_NOT_FOUND`, `BENCHMARKS_NOT_FOUND` | 404 | |
| `SENDER_NOT_FOUND`, `RECIPIENT_NOT_FOUND` | 404 | |
| `ALREADY_EXISTS` | 409 | Unique field taken (e.g. email) |
| `IDEMPOTENCY_KEY_REUSED` | 409 | Same key, different request |
| `IDEMPOTENCY_REQUEST_IN_PROGRESS` | 409 | Same key still running (retryable) |
| `RECIPIENT_HAS_NO_KEYS` | 409 | Recipient has no active key pair |
| `PAYLOAD_TOO_LARGE`, `FILE_TOO_LARGE` | 413 | Over `MAX_UPLOAD_BYTES` |
| `UNSUPPORTED_MEDIA_TYPE` | 415 | |
| `FILE_URL_UNREACHABLE` | 502 | `file_url` download failed (job error) |
| `DATABASE_ERROR`, `STORAGE_UNAVAILABLE` | 503 | Retryable |
| `CRYPTO_ERROR`, `INTERNAL_ERROR`, `ROUNDTRIP_FAILED` | 500 | |
| `JOB_INTERRUPTED` | – | Job error after a restart (retryable) |

### Logs and health

Logs are JSON lines (`LOG_FORMAT=json`, or `pretty`) with timestamp, level,
message, `correlation_id` and, inside jobs, `job_id`. `X-Correlation-Id` is
passed through or generated and returned on every response; jobs keep the id
of the request that started them. `GET /health` is liveness; `GET /ready`
checks the database, storage and a crypto self-test and answers 503 if one
fails.

### Output manifest

Message sends and job results carry a `manifest`: engine name and version,
crypto mode, each algorithm with its library, exact version and licence,
settings, seed, timings, a cost estimate (measured CPU time, bytes in and
out; money cost is zero since nothing is paid for) and warnings.

## Showing what happens under the hood

In the chat, every message has an **Inspect** button. It opens a drawer
(`GET /api/v1/messages/{id}/trace`) that walks the real pipeline for that
message: ML-KEM-768 encapsulation, ECDH P-384, the combined key, AES-256-GCM
and the hybrid signature, with sizes, byte previews and send-time timings.
The signatures and decryption are re-checked live when the drawer opens.

The **Tamper demo** in the same drawer (`POST /api/v1/messages/{id}/tamper`)
flips one bit in a copy of the ciphertext or of one signature and runs the
same checks on it, so you can show decryption being refused and the hybrid
signature dropping to one layer. The stored message is never changed.

## Batch runner

```bash
qumail-cli batch run scenarios/ --api http://localhost:8080 --out results/
```

Runs every scenario file (or a single file) against the API and writes
`results/<scenario>/result.json`, downloaded job files and
`results/summary.json`. It exits non-zero if any scenario fails. Each POST
carries an Idempotency-Key built from the run id, so `--run-id` lets you
re-run a batch safely. See [`src/batch.rs`](src/batch.rs) for the file format.

## Configuration

Every setting comes from the environment; [`.env.example`](.env.example)
lists them all with their defaults. The defaults are for development, and
the service logs a warning at start-up for each secret still on its default.

## Known limits

* The receive path decrypts with the shared secret stored at send time;
  recipient-side classical ECDH decapsulation is not implemented
  (`HybridCrypto::decapsulate`). Encrypted file bundles say so in their
  manifest warnings.
* Messages always use the hybrid scheme; the admin `crypto_mode` is recorded
  but does not change the algorithms.
* The message and job routes do not check a JWT yet.
