# Desktop profile

Use for software installed and run on a user's Windows or macOS machine, in any language: GUI apps, tray or background apps, and distributed CLI tools. Apply only the platforms and distribution channels the project supports; do not report a missing platform as a defect. For web content inside the app, also use `frontend.md`.

- Establish the supported OS versions, CPU architectures, install channels (direct download, store, package manager) and privilege level before judging behavior.
- Record which platform each check ran on. A result from one OS does not establish behavior on another; without a run, CI job or other evidence for a platform, mark its runtime behavior `Not verified`. Code can still prove a platform-specific mechanism.

## Files and paths

- Check path construction and comparison for hard-coded separators, drive letters and UNC paths, case-insensitive but case-preserving file systems, Unicode normalization, and names or lengths Windows rejects. Focus on names that come from users, archives or synced data.
- Verify that config, data, cache and logs use the platform's per-user locations, and that nothing writes into the install directory or a signed app bundle.
- Trace saves of important data through a crash, full disk and concurrent access. Replacing or deleting an open file commonly succeeds on macOS and fails on Windows; check what happens to user data when it does.

## System behavior

- Check single- versus multiple-instance behavior, shared state between instances, and cleanup of child processes, temporary files and locks after a normal exit, crash or forced quit.
- Review sleep/wake, network changes, time zone and clock changes for timers, connections and scheduled work the app depends on.
- Trace denied or revoked OS permissions (for example macOS files, camera or accessibility access) and verify the app reports them and recovers.
- For UI, check display scaling, multiple monitors, keyboard shortcuts and platform accessibility support on critical flows.

## Security

- Treat the installed binary and its resources as readable by the user; embedded secrets are not secret. Check that stored credentials use Keychain, Credential Manager or an equivalent instead of plain files, logs or command-line arguments.
- Trace input from custom URL schemes, file associations, drag and drop, command-line arguments, local servers and IPC. Local HTTP or WebSocket servers may be reachable from web pages; check binding address, origin checks and authentication.
- Review privileged helpers, services and installers for who can invoke them, writable paths they load or execute from, and DLL or executable search order on Windows.
- Check macOS entitlements and hardened runtime exceptions against actual need.
- In apps with a web view (Tauri, Electron or similar), trace what page content can reach natively. For Tauri, review commands and their argument validation, capabilities and scopes, and CSP. For Electron, review context isolation, sandboxing, Node integration, preload APIs and navigation. Remote or user-controlled content raises the impact.

## Production readiness checks

- Inspect the release pipeline for signing of every shipped executable, macOS notarization and stapling, Windows signing and timestamping, and protection of signing keys. Verify the actual artifact where available; configuration alone does not prove a signed release.
- Check install, upgrade over an older version, uninstall and offline first launch on a clean supported system, including runtime dependencies that developer machines already have.
- For automatic updates, verify that signatures are checked before installation, interrupted updates leave a working app, and architecture and channel selection are correct. Establish how a bad release is stopped or replaced: installed copies cannot be rolled back like a server.
- Check local data and settings migrations from every version still supported, including skipped versions, failure midway and a user returning to an older version.
- Establish how crashes and failures in the field become visible, with appropriate consent and redaction. Check that server APIs remain compatible with older installed versions.

## Performance checks

- Measure release builds on representative hardware for each platform: startup, memory over a long session, and responsiveness during critical work. Check for file, network or CPU work blocking the UI thread.
- Check idle CPU use, wakeups, polling and disk writes of background apps; these cost battery even when no window is open.
