use clap::Parser;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Generate synthetic multi-GB JSON/logfmt log files for benchmarking")]
struct Args {
    #[arg(long, default_value = "sample_1gb.log")]
    out: PathBuf,
    #[arg(long, default_value_t = 1024)]
    size_mb: u64,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let target_bytes = args.size_mb * 1024 * 1024;
    let file = File::create(&args.out)?;
    let mut writer = BufWriter::with_capacity(1024 * 1024, file);

    let levels = ["info", "info", "info", "warn", "error", "debug"];
    let services = ["auth", "api-gateway", "billing", "worker", "db-proxy"];
    let msgs = [
        "request completed successfully",
        "connection to 10.0.1.42 failed after 120 ms",
        "cache miss for session key",
        "retrying upstream call",
        "token validation succeeded",
    ];

    let mut written = 0u64;
    let mut i = 0u64;
    while written < target_bytes {
        let lvl = levels[(i as usize) % levels.len()];
        let svc = services[(i as usize) % services.len()];
        let msg = msgs[(i as usize) % msgs.len()];
        let sec = 1_796_212_800 + (i / 100);
        let line = format!(
            "{{\"ts\":{sec},\"level\":\"{lvl}\",\"service\":\"{svc}\",\"req_id\":{i},\"msg\":\"{msg}\"}}\n"
        );
        writer.write_all(line.as_bytes())?;
        written += line.len() as u64;
        i += 1;
    }
    writer.flush()?;
    println!("Generated {} bytes ({} lines) at {}", written, i, args.out.display());
    Ok(())
}
