# tracing-dinhani

Rust library that installs a `tracing` subscriber with a fixed format.

Columns: local time with milliseconds, level, message padded to 16 characters, fields. Field names are bold and values are magenta.

```
10:04:24.916 | INFO  | Finished         | scanned=2 stripped=2 saved=1040 saved_mb=0.6
```

For personal use. For another format, use `tracing-subscriber` directly.

## Install

```toml
[dependencies]
tracing-dinhani = { git = "https://github.com/dinhani/rust-tracing-dinhani", tag = "v0.1.0" }
tracing = "0.1"
```

## Usage

```rust
use tracing::info;

tracing_dinhani::init();
info!(scanned = 2, "Finished");
```

Call `init` once at the start of `main`.

The level filter comes from `RUST_LOG` (`RUST_LOG=info,oxipng=warn`). INFO by default.
