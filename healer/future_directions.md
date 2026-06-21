# Future Directions

**Created:** 2026-06-20  
**Last Updated:** 2026-06-21  
**Purpose:** Document what stubs and testing remain for future work.

## Current State (2026-06-21)

The xfs_healer C program has been fully translated to Rust (1793 lines, 7 files):

| File | Lines | Purpose |
|------|------:|---------|
| `types.rs` | 286 | XFS ioctl types, constants, structs |
| `shared.rs` | 179 | Core types: HealerContext, HmePrefix, WeakHandle, RepairOutcome |
| `healer_main.rs` | 386 | Main program logic + tests |
| `repair.rs` | 178 | Repair logic + tests |
| `weakhandle.rs` | 195 | Weak file handle management |
| `stubs.rs` | 539 | FFI stubs (24 functions) |
| `lib.rs` | 10 | Module entry point |

### What works now (2026-06-21)

- **11/11 tests pass** (cargo test)
  - `test_event_not_actionable` — validates SICK/LOST/RUNNING/UNMOUNT/SHUTDOWN classification
  - `test_event_repairable` — validates repair decision logic
  - `test_from_repair_oflags` — validates repair outcome determination from scrub flags
  - `test_domain_constants` — validates XFS_HEALTH_MONITOR_DOMAIN_* values
  - `test_scrub_type_constants` — validates XFS_SCRUB_TYPE_* values
  - `test_hme_prefix` — validates HmePrefix helper methods
  - `test_repair_outcome_translation` — validates RepairOutcome enum mapping
  - `test_mock_basic` — validates MockState initialization
  - `test_mock_clear` — validates mock state clearing
  - `test_mock_realpath` — validates realpath mock
  - `test_mock_systemd_path` — validates systemd path instance wrapper
  - `test_xfd_open_mock` — validates xfd_open mock

- **0 compilation errors** (cargo check passes clean)
- **cargo test passes all 11 tests**
- macOS testing fully functional via stubs

### Fixes applied 2026-06-21

20 errors fixed across all files:

| # | Fix | Error Codes |
|---|-----|-------------|
| 1 | Rename `FspropAutofscc` → `FspropAutofsck` | E0425/E0433 |
| 2 | Rename `FspropAutofcoc` → `FspropAutofsck` | E0425/E0433 |
| 3 | Add `flags: geometry_flags` to `xfs_fsop_geom` | E0609 |
| 4 | Fix `geometry_flags(x)` → `FlagWrapper(x)` | E0423 |
| 5 | Fix `MockState` static with `LazyLock<Mutex<>>` | E0015 |
| 6 | Remove duplicate `impl statmount offset()` | E0592 |
| 7 | Make `XFS_HEALER_SVCNAME` pub const | E0425 |
| 8 | Remove duplicate `FSPROP_MAX_VALUELEN` | E0659 |
| 9 | Make `_pad1`, `_pad2`, `_pad3` pub | E0616 |
| 10 | Add `#[derive(Debug)]` to `WorkQueue` and `WeakHandle` | E0277 |
| 11 | Fix `types` re-export visibility (remove from lib.rs) | E0365 |
| 12 | Fix all unsafe blocks in `reopen_from()` | E0133 |
| 13 | Fix raw pointer pattern matching for `WeakHandle` | E0308 |
| 14 | Fix MockMntEnt field type with Vec + size-parametrized `string_to_cstr` | E0308 |
| 15 | Fix `.as_ptr()` on raw `*const u8` pointer | E0599 |
| 16 | Fix ioctl casts from u32 → u64 | E0308 |
| 17 | Rename `fsprop_autofscc_read` → `fsprop_autofsck_read` in healer_main | E0425 |

## Remaining Work

### Warning Cleanup (non-blocking)

The crate compiles but has 43 warnings:

1. **Unused imports** (7)
   - `xfd_open_impl as xfd_open` in stubs.rs
   - `std::ffi::CString` in stubs.rs
   - `std::mem::MaybeUninit` in stubs.rs
   - `crate::types::*` in repair.rs
   - `healer_main::main` in lib.rs
   - Test module imports in stubs.rs

2. **Unused variables** (8)
   - `domain` in shared.rs:131
   - `pfx` in shared.rs:145
   - `ctx` in multiple repair.rs functions
   - `gen` in weakhandle.rs:97
   - `handle_size` in weakhandle.rs:104
   - `smbuf` mutability in weakhandle.rs:68

3. **Dead code** (12+)
   - Many functions in healer_main.rs (progname, event_not_actionable, etc.) are never called
   - `mask()` method in repair.rs not used
   - `fmt_macurtins()` in stubs.rs not used

4. **FFI safety warnings** (14)
   - `FatfpropAutofsck` enum in extern block is not FFI-safe (missing `#[repr(C)]`)
   - `weakhandle::WeakHandle` in extern block is not FFI-safe (missing `#[repr(C)]`)
   - `shared::HealerContext` in extern block is not FFI-safe
   - `shared::HmePrefix` in extern block is not FFI-safe
   - Note: These warnings are acceptable for stubs-only testing, but need fixing for production

5. **Deprecated static_ref** (1)
   - Mutable reference to `GMOUNT_STATE` static in stubs.rs:137

### Work Remaining (Strategic)

| Priority | Task | Effort | Why |
|----------|------|-------:|-----|
| 1 | Add `#[repr(C)]` to `FspropAutofsck` enum | Small | Eliminates FFI safety warnings |
| 2 | Add `#[repr(C)]` to WeakHandle struct | Small | Eliminates 5 FFI safety warnings |
| 3 | Suppress or document extern block warnings | Small | Not critical for stubs-only mode |
| 4 | Fix static_mut_refs warning for `GMOUNT_STATE` | Medium | Better Rust 2024 compatibility |
| 5 | Clean up unused imports and variables | Medium | Code cleanliness |
| 6 | Create unit tests for repair.rs functions | Medium | Test coverage |
| 7 | Create unit tests for weakhandle.rs | Medium | Test coverage |
| 8 | Create unit tests for healer_main.rs functions | Medium | Test coverage |
| 9 | Integration test for full event cycle | Large | End-to-end verification |

## Environment Notes

- **Build via devbox:** `devbox run "cargo check --manifest-path ./healer/Cargo.toml"`
- **macOS testing:** stubs-only (no kernel ioctls). All 11 tests pass on macOS.
- **Linux testing:** stubs still needed until linked against real `libxfs.so`, `libfrog.so`, `libhandle.so`
- **Current directory for editing:** `/private/tmp/xfs_progs/healer/src/`
- **Original source sync:** `/private/tmp/xfs_progs/xfsprogs-dev/healer/` (mirror, orphans edits after sync)

## How to Verify

```bash
# Check that crate compiles
devbox run "cargo check --manifest-path ./healer/Cargo.toml"

# Run all tests
devbox run "cargo test --manifest-path ./healer/Cargo.toml"

# Verify all 11 tests pass
# Expected output: "test result: ok. 11 passed; 0 failed"
```
