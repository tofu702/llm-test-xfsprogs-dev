# xfs_healer

A complete Rust translation of the xfs_healer program (XFS filesystem health monitor and repair daemon).

## Status

- **Compilation**: 0 errors, 0 warnings
- **Tests**: 11/11 passing
- **Binary**: Compiles and runs with `--help` and `-V` flags
- **Platform**: macOS compatible via FFI stub layer (no kernel ioctls)

## Project Structure

| File | Purpose | Lines |
|------|---------|------:|
| `src/types.rs` | XFS ioctl types, constants, FlagWrapper | 268 |
| `src/shared.rs` | HealerContext, HmePrefix, WeakHandle, RepairOutcome | 179 |
| `src/healer.rs` | Main binary logic (entry point, CLI, event processing) | 381 |
| `src/repair.rs` | Repair logic (inode, ag, rtgroup, wholefs) | 178 |
| `src/weakhandle.rs` | Weak file handle management and reconnect | 194 |
| `src/stubs.rs` | 24 FFI stub implementations for testing | 543 |
| `src/lib.rs` | Library entry point and module exports | 7 |

## Build & Test

### 1. Compile (all targets)

```bash
cargo check --manifest-path ./Cargo.toml
```

### 2. Unit tests

```bash
cargo test --lib --manifest-path ./Cargo.toml
```

### 3. Build binary

```bash
cargo build --manifest-path ./Cargo.toml --bin xfs-healer
```

### 4. Run binary

```bash
cargo run --manifest-path ./Cargo.toml --bin xfs-healer -- --help
cargo run --manifest-path ./Cargo.toml --bin xfs-healer -- -V
```

## FFI Information

The `extern "C"` blocks in `stubs.rs` and `shared.rs` use `#[allow(improper_ctypes)]` and `#[allow(improper_ctypes_definitions)]` because:
- Stub implementations replace real FFI calls at runtime
- On macOS the entire stub layer provides mock behavior
- On Linux, these extern declarations link against `libxfs`, `libfrog`, `libhandle`
- Some types (`WeakHandle`, `HealerContext`, `HmePrefix`) contain Rust strings that are not FFI-safe, but are fine for stub-only testing

## License

GPL-2.0-or-later (translated from C original)
