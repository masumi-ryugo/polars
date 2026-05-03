#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use polars_arrow::io::ipc::read::{read_stream_metadata, StreamReader};

// Drives polars-arrow's IPC StreamReader over arbitrary bytes. Uses
// polars's independent IPC implementation (i.e. NOT the apache/arrow-rs
// one), so this is distinct coverage from the equivalent harness on the
// arrow-rs side.
fuzz_target!(|data: &[u8]| {
    if data.len() > 1 << 16 {
        return;
    }

    let mut reader = Cursor::new(data);
    let Ok(metadata) = read_stream_metadata(&mut reader) else {
        return;
    };

    let mut stream = StreamReader::new(reader, metadata, None);
    // Cap iterations: an attacker-controlled header that overstates the
    // record-batch count could otherwise loop on tiny batches forever.
    for batch in (&mut stream).take(1024) {
        let _ = batch;
    }
});
