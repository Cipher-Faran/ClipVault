# Contributing

Use a topic branch and a pull request against `main`. Describe the user-visible problem and how you reproduced it with synthetic clips.

## Local checks

On Windows install Node.js 24, Rust stable with the MSVC toolchain, C++ Build Tools and WebView2. Run these commands from the repository root.

```powershell
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
npm run tauri dev
```

For interface changes check both themes, keyboard focus, reduced motion and the minimum window size. Use sample data for screenshots. See [SECURITY.md](SECURITY.md) for sensitive reports.

## Releases

Keep package, lockfile, Cargo and Tauri versions aligned. Update the changelog, run the release checks and push an annotated version tag matching the application version. The Windows workflow builds the installer, portable ZIP and SHA-256 checksums. Verify the release assets before announcing the build.
