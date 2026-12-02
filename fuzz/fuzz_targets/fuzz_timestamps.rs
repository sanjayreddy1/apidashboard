#![no_main]
use libfuzzer_sys::fuzz_target;
use loglens_formats::timestamp::parse_timestamp_ms;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let _ = parse_timestamp_ms(&s);
});
