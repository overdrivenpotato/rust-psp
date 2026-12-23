# Changelog

Notable changes to the `psp` crate and the `cargo-psp` tools. Each section is
copied into the matching [GitHub release](https://github.com/AndrewAltimit/rust-psp/releases).

## [1.1.2]

### Fixed

- `std::sync::Mutex` did not lock. The lightweight mutex lock, try-lock, unlock and
  status calls were imported from `ThreadManForUser`, but `Kernel_Library` exports
  them, so the imports never resolved. Regression tests are in `ci/tests`.
- `std::sync::Mutex::lock` ends the program when the firmware refuses the lock, for
  example because the thread already holds it. It used to return as if locked.
- `sceKernelLockMutexCB` is now `sceKernelLockLwMutexCB`, its real name, and takes the
  `timeout` argument it was missing. The old binding never resolved either.

## [1.1.1]

### Fixed

- `sceGumPushMatrix` saved the matrix one slot above where `sceGumPopMatrix`
  reads it, so a pop did not restore what the push saved, and the first draw
  after a push overwrote the saved copy. Code whose first drawing call was a
  push lost every mesh after the first pop. Ported from upstream
  overdrivenpotato/rust-psp@34f233c, with regression tests in `ci/tests`.
- `sceGuCheckList` returned the display list size in 32-bit words. It now returns
  bytes, like `sceGuFinish`. Ported from upstream overdrivenpotato/rust-psp@95583f1.
  If you multiplied the result by 4 to get bytes, remove that.

## [1.1.0]

### Upgrading from 1.0.0

- Use `nightly-2026-04-13`. Current nightlies do not build the `psp` crate.
- Some raw `psp::sys` networking bindings now take port arguments as `u32`
  instead of `u16`. Callers passing a `u16` need `.into()`.
- `psp::net::resolve_hostname` now returns octets in the correct order. Remove
  any workaround that reversed them.
- Cancelling the Wi-Fi dialog now returns `NET_ERROR_CANCELLED` (`-2`), not `-1`.
  Check it with `NetError::is_cancelled()`.

### Added

- `psp::mpeg`: H.264 decoding on the Media Engine with `AvcDecoder`.
- Kernel mode: `gpio`, `syscon`, and `sysreg` modules, and USB bus driver bindings.
- `psp::net::is_connected()`.
- `std` works from git and path dependencies without copying the overlay.
- Prebuilt host tools for Linux (x86_64, aarch64), macOS (Apple silicon, Intel),
  and Windows (x86_64), one archive per platform.

### Fixed

- The global allocator uses a single arena instead of one kernel block per
  allocation, which hung the firmware after roughly 1500-2000 live blocks.
- Syscalls with five or more arguments in the font, kernel, thread, and
  networking bindings use the correct calling convention.
- `std` on real hardware: `HashMap::new()` and `Instant::now()` no longer crash.
- `static mut` was removed from the kernel and dialog modules.
- `cargo-psp` rebuilds its sysroot when the nightly's `rust-src` changes.
- The `system-font` example compiles.

### Security

- `serde_json` 1.0.157 in `cargo-psp` (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- Unmaintained `paste` and `bincode` dependencies were removed.

## [1.0.0]

First release of this fork. See
[docs/fork-changes.md](docs/fork-changes.md) for the differences from upstream.
