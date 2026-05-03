#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use polars_arrow::io::ipc::read::{read_file_metadata, FileReader};

// Drives polars-arrow's IPC FileReader over arbitrary bytes. Different
// container format than the streaming reader (footer-based metadata), so
// it covers a distinct deserialization path.
fuzz_target!(|data: &[u8]| {
    if data.len() > 1 << 16 {
        return;
    }

    let mut reader = Cursor::new(data);
    let Ok(metadata) = read_file_metadata(&mut reader) else {
        return;
    };

    let mut file_reader = FileReader::new(reader, metadata, None, None);
    for batch in (&mut file_reader).take(1024) {
        let _ = batch;
    }
});
