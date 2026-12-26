# Rust profile

Use for Rust code: services, CLI tools, libraries, desktop backends and native modules. Combine it with the profile for the application type, such as `backend.md` or `desktop.md`.

Focus on what the compiler does not guarantee. Do not report style preferences, or treat every `unwrap()`, `clone()` or `unsafe` block as a finding; show a reachable failure or a material cost. Existing Clippy, Miri or `cargo audit` output is a lead to verify, not a finding by itself.

## Running checks safely

- Most Cargo commands that compile, including `cargo check`, `cargo clippy` and `cargo test`, execute build scripts and procedural macros from the project and its dependencies. `.cargo/config.toml` can also set wrappers and runners, and `rust-toolchain.toml` can trigger a toolchain download.
- A disposable copy protects the repository, not the machine or its credentials. Review these files first and use an isolated environment for untrusted code; if that is not possible, record the check as `Not verified`.
- Keep the committed lockfile with `--locked`, and put `target` inside the copy. Record the toolchain, target, features and build profile with each result.

## Correctness

- Trace panics reachable from untrusted input or ordinary failures: indexing, slicing strings at non-character boundaries, `unwrap`/`expect`, division, and `RefCell` borrows. Establish the consequence: a failed request, a lost task, a poisoned lock or the whole process, especially with `panic = "abort"`.
- Check arithmetic on sizes, money, time and external values. Overflow panics in default debug builds but wraps in default release builds; check the effective `overflow-checks` setting. `as` casts can silently truncate, change sign or saturate.
- Look for discarded errors (`let _ =`, `.ok()`, unread `JoinHandle` results) where the failure loses data or hides a broken workflow. Errors while a buffered writer is dropped are ignored; check explicit flushing for important output.
- In async code, check blocking work on executor threads, locks held across `.await`, unbounded tasks or channels, and shutdown of spawned tasks. For `select!`, timeouts and dropped futures, verify that cancellation at each `.await` cannot leave partial state or lose data.
- Compare `#[cfg]` branches, target-specific dependencies and supported feature combinations with what CI compiles and tests. Code for an unbuilt target or feature is unverified, even when the default build passes.

## Security

- For `unsafe`, identify the invariant each relevant block relies on and whether safe callers can break it: bounds, aliasing, initialization, lifetimes, and manual `Send` or `Sync` implementations. A missing `SAFETY` comment is a lead, not proof of unsoundness.
- At FFI boundaries, check pointer and length validity, ownership and which side frees memory, string encoding, layout (`repr(C)`), callback lifetimes and threads, and unwinding. A panic leaving an `extern "C"` function aborts the process on Rust 1.81 and later; on older toolchains it is undefined behavior.
- Trace untrusted input into paths, processes and deserialization. `Path::join` with an absolute path discards the base; check containment after resolving `..` and symlinks. Check size and nesting limits before allocation.
- Review dependency advisories for reachability in the enabled features and targets. Check git dependencies, `[patch]` entries and build scripts that download or run external code.

## Performance checks

- Measure optimized builds with the project's release profile; debug results do not represent production.
- Use profiles to locate allocation, cloning, serialization, lock contention or dynamic dispatch costs on critical paths before recommending changes. Do not propose `unsafe` for speed without measured need and a sound alternative considered.
- Where build time matters, use `cargo build --timings` or CI evidence to identify costly crates, duplicate versions and unused features.

## Architecture checks

- Check crate and feature boundaries against actual reuse and change needs. Cargo unifies features across a build, so mutually exclusive features can conflict; verify that features are additive where crates are combined.
- For published libraries, review semver impact of public types, error enums, trait changes and dependency types exposed in the API, and test the declared `rust-version`.
