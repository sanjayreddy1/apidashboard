# LogLens Five-Minute Quickstart

1. **Open a file**: Click **Open Log** in the desktop app, or run `loglens inspect <file>`.
2. **Filter & search**:
   - Plain text: switch mode to `Plain` and type any substring.
   - Regex: switch mode to `Regex` and enter a Rust regex.
   - Structured Query: use `level:error AND service:api NOT timeout`.
3. **Time-range & histogram**: Click any bar in the histogram to filter to that time window, or type an ISO timestamp in **Jump ISO time...**.
4. **Pattern clustering**: Click **Patterns** to group millions of lines into Drain templates and jump to a sample occurrence.
5. **Share safely**: Keep **Redact** checked and click **CSV** or **JSONL** to mask IPs, emails, and tokens on export.
