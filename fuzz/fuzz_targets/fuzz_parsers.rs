#![no_main]
use libfuzzer_sys::fuzz_target;
use loglens_formats::parse_line_bytes;

fuzz_target!(|data: &[u8]| {
    let _ = parse_line_bytes(data, None);
});
