# LogLens Threat Model

## Security Guarantees

1. **Zero Network Access by Default**
   - `loglens-core` and `loglens-formats` contain no HTTP client or network dependencies.
   - `src-tauri/tauri.conf.json` enforces a strict Content Security Policy (`default-src 'self'; connect-src 'self';`) that blocks outbound network connections from the WebView.
   - No telemetry, analytics, or automatic crash uploads exist.

2. **Least-Privilege Tauri v2 Capabilities**
   - `src-tauri/capabilities/default.json` grants only `core:default`, `dialog:allow-open`, and `dialog:allow-save`.
   - Files are opened only via explicit user-initiated OS file dialogs (or explicit CLI paths).

3. **Untrusted Log Input Handling**
   - Real-world logs may contain invalid UTF-8, multi-megabyte lines, control characters, or malformed JSON/regex-hostile payloads.
   - All parsers operate on `&[u8]` and decode lossily (`String::from_utf8_lossy`).
   - Rust `regex` guarantees linear-time matching (no catastrophic backtracking / ReDoS).
   - `fuzz/` targets (`fuzz_parsers`, `fuzz_timestamps`) continuously test parsers against arbitrary byte sequences.

4. **PII Redaction on Export**
   - CSV/JSONL export includes built-in redaction (`RedactConfig`) to mask IPv4 addresses, email addresses, and common API/Bearer/JWT tokens before sharing incident bundles.

5. **Supply Chain Hygiene**
   - CI runs `cargo-deny` (`deny.toml`) for license/advisory checks and `cargo-audit` for vulnerability scanning.
