# KeepAwake

KeepAwake is a small open-source Rust project created as a learning exercise to explore real-world Rust concepts through a concrete desktop application. Its goal is to keep a machine awake (prevent sleep/display/suspend) by managing a short-lived system process. The project is intentionally simple so you can follow the code and learn about Rust async, modular design, dependency inversion, and a modern GUI with Iced.

## Project goals

- Learn and demonstrate Rust concepts in a small, practical app.
- Provide a clear separation of concerns (application, domain, infrastructure).
- Show how to integrate async system interactions (process management) with a GUI.
- Be easy to extend for other operating systems or controllers.

## Stack

- Rust (stable) — core language
- Tokio — async runtime used for process handling and synchronization primitives
- Iced — GUI framework used for the desktop application
- chrono — date/time used for session IDs and timestamps
- thiserror — ergonomic error types
- tokio::process — spawn and control child processes (used to run `caffeinate` on macOS)

Platform note: The default infrastructure controller uses the macOS `caffeinate` command to prevent sleep. The code is structured so you can implement other SystemPowerController implementations (for example, Windows or Linux solutions) and plug them into the application layer.

## High-level architecture

The repo is organized into three main layers:

- application
  - KeepAwakeService orchestrates wake sessions and tracks the currently active session ID.
  - Exposes start/stop semantics and enforces one active session at a time.
- domain
  - Models: `WakeSession`, `WakeMode`, `WakeDuration`.
  - Ports: `SystemPowerController` trait (async) that abstracts the actual system-specific implementation.
  - Errors: domain-level error types (`KeepAwakeError`) with helpful messages.
- infrastructure
  - `CaffeinateController` — macOS-specific implementation that starts and stops `caffeinate` processes and tracks them by session ID.

This separation follows dependency inversion: the application layer depends on the domain trait, while concrete implementations live in infrastructure.

## How it works (brief)

- UI (Iced) triggers start/stop actions.
- KeepAwakeService creates a new `WakeSession` with a timestamp-based ID and calls the injected `SystemPowerController` to start a system-level prevention mechanism.
- The infrastructure controller spawns a `caffeinate` child process (on macOS) and tracks it by session id. Stopping a session kills the associated process.

## Building & running

Prerequisites:
- Rust toolchain (rustup + stable Rust)
- On macOS: `caffeinate` is required (it ships with macOS by default)
- Cargo and the usual Rust dev tools

Build & run:
```sh
# clone the repo
git clone https://github.com/yannamsellem/keep-awake
cd keep-awake

# run (debug)
cargo run

# or build release binary
cargo build --release
./target/release/keep-awake
```

Because this is a GUI application using Iced, run it from a desktop session (not a headless environment). The default controller targets macOS. On other OSes you can implement a new controller that implements the `SystemPowerController` trait.

## Project structure (based on src)

- src/
  - main.rs — Iced application glue, UI, async Tasks that call the service
  - application/
    - mod.rs
    - service.rs — KeepAwakeService<T: SystemPowerController>
  - domain/
    - mod.rs
    - models.rs — WakeMode, WakeDuration, WakeSession
    - ports.rs — SystemPowerController trait
    - errors.rs — KeepAwakeError (using thiserror)
  - infrastructure/
    - mod.rs
    - caffeinate.rs — CaffeinateController (spawns `caffeinate` processes)

## Extending to other platforms

The domain defines a `SystemPowerController` trait with two async methods:
- start(&mut self, session: &WakeSession) -> Result<(), KeepAwakeError>
- stop(&mut self, session_id: &str) -> Result<(), KeepAwakeError>

To support other platforms:
1. Implement the trait in a new module (for example, `infrastructure/windows.rs` or `infrastructure/linux.rs`).
2. Wire your controller into `main.rs` by constructing your implementation and passing it to `KeepAwakeService::new`.
3. Ensure your implementation correctly manages child processes or OS-specific APIs and maps errors to `KeepAwakeError`.

## Contributing

Contributions are welcome! This project is primarily intended as a learning resource, so clear, small, and well-explained changes are appreciated.

Guidelines:
- Open an issue first if your change is non-trivial or introduces a new platform backend.
- Follow Rust idioms and best practices. Run:
  - `cargo fmt` to format your code
  - `cargo clippy` to catch common issues
- Write small commits with clear messages describing the intent.
- Keep the same module structure and layering (application/domain/infrastructure).
- Add tests when applicable; the project currently contains no tests, so any test coverage is a plus.
- When adding a new platform controller:
  - Implement the `SystemPowerController` trait.
  - Map platform errors into `KeepAwakeError` variants, or add new variants if needed.
  - Document platform-specific prerequisites in the README.
- For UI changes: keep the user interaction simple and avoid blocking the UI thread. Use async Tasks for background operations (as in main.rs).

How to contribute:
1. Fork the repo.
2. Create a feature branch: `git checkout -b feat/your-change`.
3. Make changes, run `cargo fmt`, `cargo clippy`, and (if applicable) tests.
4. Open a pull request with a description of your changes and why they help the learning goals of the project.

## Troubleshooting

- If `caffeinate` cannot be spawned: ensure you are on macOS and that `caffeinate` is available.
- If the GUI does not display: make sure you run the binary in a desktop session. Iced requires a windowing environment.
- If you see permission or process errors: check the exact error messages printed by the app and file an issue with relevant logs.

## A note for learners

This project is intentionally small and focused. Read the source files in the `application/`, `domain/`, and `infrastructure/` directories for concrete examples of:
- trait-based dependency inversion,
- error handling with thiserror,
- async process management with tokio,
- integrating an async background service with a GUI using Iced Tasks.

If you find opportunities to make improvements (better error messages, test coverage, or cross-platform controllers), please contribute — the code is structured to make those changes straightforward.
