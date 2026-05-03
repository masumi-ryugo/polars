#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use polars_parquet::parquet::read::read_metadata;

// Drives polars-parquet's full file metadata reader. `read_metadata` walks
// to the file footer, reads the footer-length prefix, and hands the footer
// bytes to `decode_file_metadata` which goes through polars-parquet's
// hand-written thrift implementation.
fuzz_target!(|data: &[u8]| {
    if data.len() > 1 << 16 {
        return;
    }
    let mut reader = Cursor::new(data);
    let _ = read_metadata(&mut reader);
});
