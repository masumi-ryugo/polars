#![no_main]

use libfuzzer_sys::fuzz_target;
use polars_buffer::Buffer;
use polars_parquet::parquet::read::deserialize_metadata;

// Drives polars-parquet's thrift footer decoder directly, bypassing the
// PAR1 magic / footer-length envelope. Targets the hand-written thrift
// implementation in crates/polars-parquet/src/parquet/handwritten_thrift,
// which is the closest analogue of apache/arrow-rs's `parquet_thrift.rs`
// and the place equivalent OOM bugs were found there.
fuzz_target!(|data: &[u8]| {
    if data.len() > 1 << 16 {
        return;
    }
    let buffer = Buffer::from_vec(data.to_vec());
    let _ = deserialize_metadata(buffer);
});
