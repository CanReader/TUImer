# TUIimer

TUIimer  — a polished, keyboard-first terminal timer and focused-work companion.

Elegant, fast, and unobtrusive: TUIimer gives you a beautiful terminal-based timer with flexible modes (countdown, pomodoro/work-pause cycles) and configurable notifications. It is implemented in Rust with clean separation between CLI, app logic, and TUI widgets.

---

## Key features

- Beautiful terminal UI with keyboard-driven controls and multiple timer modes.
- Flexible duration parsing: accept `ss`, `mm:ss`, or `hh:mm:ss` formats.
- Optional decisecond display for high-precision timing.
- Toggleable desktop notifications and (feature-gated) sound alerts.
- Persistent settings and logs; simple configuration and reproducible builds.

---

## Quick start

Prerequisites

- Rust and Cargo (stable). Install via rustup: https://rustup.rs

Build

```bash
cargo build --release
```

Run

```bash
# release build
cargo run --release -- [OPTIONS]

# development
cargo run -- [OPTIONS]
```

Show help

```bash
cargo run -- --help
```

Run tests

```bash
cargo test
```

Formatting & linting

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
```

---

## Usage examples

Start a 10 minute countdown:

```bash
cargo run -- --countdown 10:00
```

Start a pomodoro (25m work, 5m pause):

```bash
cargo run -- --work 25:00 --pause 5:00
```

Show deciseconds:

```bash
cargo run -- --decis
```

Open menu at start:

```bash
cargo run -- --menu
```

Reset stored values to defaults:

```bash
cargo run -- --reset
```

Use a sound notification (requires building with `sound` feature):

```bash
cargo run --features sound -- --sound /path/to/notify.wav
```

Specify a custom log directory (pass no path to use the default application log directory):

```bash
cargo run -- --log /path/to/logdir
cargo run -- --log  # uses configured default log directory
```

---

## Command-line options (high-level)

The CLI is implemented with `clap` and supports options such as:

- `--countdown, -c <DURATION>` — Countdown duration (`ss`, `mm:ss`, `hh:mm:ss`).
- `--work, -w <DURATION>`      — Work interval for pomodoro cycles.
- `--pause, -p <DURATION>`     — Pause interval for pomodoro cycles.
- `--decis, -d`                — Show deciseconds.
- `--mode, -m <MODE>`          — Start with a specific mode.
- `--style, -s <STYLE>`        — Display style.
- `--menu`                     — Open the menu on start.
- `--reset, -r`                — Reset stored values to their defaults.
- `--notification`             — Toggle desktop notifications (experimental).
- `--blink`                    — Toggle blink animation on completion.
- `--sound` (feature)          — Path to a sound file to play on completion.
- `--log [DIR]`                — Optional path for logging directory.

Run `--help` for full descriptions and accepted values.

---

## Configuration and storage

Settings and runtime state are handled via the `src/config.rs` and `src/storage.rs` modules. Application logs are managed by `src/logging.rs` and default to a platform-appropriate application data directory unless overridden via `--log`.

---

## Development guide

- Entry point: `src/main.rs`
- Application core: `src/app.rs`
- CLI definitions: `src/args.rs`
- Widgets: `src/widgets/`

Best practices

- Keep commits small and descriptive.
- Add tests for bug fixes and new functionality.
- Run formatting and lints before opening a PR.

Commands

```bash
# build
cargo build

# run tests
cargo test

# format
cargo fmt --all

# lint
cargo clippy --all-targets --all-features
```

---

## Contributing

Please see `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md` for contribution guidelines and community expectations.

We welcome issues, ideas, and pull requests. If you'd like help picking a first issue, open an issue and tag it `good-first-issue`.

---

## License

This project is available under the MIT License. See `LICENSE` for details.

---

## Contact

For questions or to report sensitive issues, please use the repository issue tracker or the contact address in `CODE_OF_CONDUCT.md`.

Thank you for using TUIimer — may your focus be long and your interruptions few.

