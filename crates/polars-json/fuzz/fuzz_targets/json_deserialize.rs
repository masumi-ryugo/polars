#![no_main]

use libfuzzer_sys::fuzz_target;
use polars_json::json::{deserialize, infer};

// Drives the polars-json deserialization pipeline:
//   raw bytes -> simd_json::BorrowedValue -> polars_json::infer (schema)
//   -> polars_json::deserialize (Box<dyn Array>)
//
// The byte-level JSON parsing is done by simd_json, which is its own
// already-fuzzed dependency. The polars-specific surface this harness
// covers is `infer` (schema inference) and `deserialize` (typed array
// construction), which is the code path that actually moves polars
// data into Arrow arrays.
fuzz_target!(|data: &[u8]| {
    if data.len() > 1 << 16 {
        return;
    }

    let mut bytes = data.to_vec();
    let Ok(value) = simd_json::to_borrowed_value(&mut bytes) else {
        return;
    };

    let Ok(dtype) = infer(&value) else {
        return;
    };

    let _ = deserialize(&value, dtype, false);
});
