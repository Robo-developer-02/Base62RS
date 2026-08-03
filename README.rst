# base62_rust

Rust port of the Python `base62` library — encode/decode integers and byte strings to Base62.

## Build

```bash
cargo build --release
cargo test
```

## CLI

```bash
base62_rust encode <number>
base62_rust decode <string>
base62_rust encodebytes <hex>
base62_rust decodebytes <base62-string>
```

## Library

```rust
use base62_rust::base62::*;

let e = encode_default(34441886726);          // "base62"
let d = decode_default("base62").unwrap();    // 34441886726

let eb = encode_bytes_default(b"hello");
let db = decode_bytes_default(&eb).unwrap();  // b"hello"
```

## Differential test (vs Python)

```bash
python differential_test.py
```
Update `RUST_EXE` in the script to your built binary path first.

## Notes

- `encode`/`decode` work on `u128`.
- `encode_bytes`/`decode_bytes` use `num_bigint::BigUint` internally, so inputs longer than 16 bytes work correctly.