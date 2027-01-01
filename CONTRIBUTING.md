# Contributing to mThreads

Thanks for helping. mThreads is a community project. New transforms, file-format fixes, bug reports, docs and UI polish are all welcome.

## Ways to help

- **Report a bug**: open an issue with the *Bug report* template. A small `.mthx` file that shows the problem helps a lot.
- **Propose a transform**: use the *New transform* template. Say which data source it uses, whether that source needs an API key, and what its terms of use allow.
- **Fix a ["good first issue"](https://github.com/dipanshwave/mThreads/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)**: these are small and self-contained, and a maintainer can help you along. The [roadmap](ROADMAP.md) lists bigger items marked "help wanted".
- **Improve Maltego-format import**: Maltego formats are undocumented, so real-world files that don't import correctly are very useful. Remove any sensitive data first.

## Getting set up

1. Install Rust through [rustup](https://rustup.rs). The minimum supported version is in `Cargo.toml` (`rust-version`).
2. On Linux, install the GUI build dependencies:

   ```sh
   # Debian / Ubuntu
   sudo apt install build-essential pkg-config libxkbcommon-dev libgl1-mesa-dev \
     libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev
   # Fedora
   sudo dnf install gcc pkgconf-pkg-config libxkbcommon-devel mesa-libGL-devel \
     wayland-devel libX11-devel libXcursor-devel libXrandr-devel libXi-devel
   ```

   Windows works with both the MSVC and the GNU toolchain.
3. Clone the repo and run it:

   ```sh
   git clone https://github.com/dipanshwave/mThreads
   cd mThreads
   cargo run                    # GUI
   cargo run -- --list          # list transforms
   cargo run -- --run dns.to_ip Domain example.com
   ```

> **Machine-local tweaks.** If you need special build settings (for example a custom `TEMP` directory), put them in `.cargo/config.toml`. That file is git-ignored, so it won't affect anyone else.

## Before you open a pull request

CI runs these on Linux, Windows and macOS. Run them locally first:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

- **Tests must not touch the network.** Unit tests run offline in CI. Test parsers and helpers on fixed input strings. To check a transform against the live service, use `--run` by hand and describe the result in the PR.
- Keep PRs focused: one feature or fix per PR is easier to review.
- If you add a user-facing feature, update `README.md`, and update `docs/` too where relevant.
- Use clear commit messages. A prefix helps, but isn't required: `transform: add urlscan lookup`, `format: fix mtgx link labels`, `ui: …`, `docs: …`.

## Updating the README animation

`docs/demo.gif` is recorded from the real app. If you change how the UI looks, please regenerate it:

```sh
cargo run --release -- --record-demo target/demo-frames   # plays a scripted demo (needs internet)
ffmpeg -framerate 10 -pattern_type glob -i 'target/demo-frames/frame_*.png' \
  -vf "scale=960:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" docs/demo.gif
```

The script lives in `src/app/demo.rs`. It always uses default settings in the Light theme, so your API keys and theme never appear in the recording (set `MTHREADS_DEMO_THEME=dark` or `hacker` to record another theme). The person in the demo is made up and their photo is a generated cartoon avatar. `docs/screenshots/` holds stills taken from the same recording.

## Guides

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): how the pieces fit together.
- [docs/ADDING_A_TRANSFORM.md](docs/ADDING_A_TRANSFORM.md): adding transforms, machines, entity types and file formats, step by step.

## Ground rules for data sources

mThreads is meant for lawful, ethical investigation. A transform must:

- use public, documented APIs or public web pages, and respect each site's terms and rate limits;
- never bypass authentication, paywalls, CAPTCHAs or access controls;
- never collect credentials or private data that isn't already public;
- ask the user for their own API key when a service needs one. Never commit keys or tokens.

PRs that break these rules will be closed.

## Clean-room policy

mThreads is an independent tool. It is not affiliated with Maltego Technologies, and it contains no Maltego code, icons or other assets. Don't contribute code, artwork or text copied from Maltego or any other proprietary product. Interoperability with file formats, based on public documentation or your own sample files, is fine.

## License

Unless you say otherwise, any contribution you intentionally submit for inclusion is dual-licensed under MIT OR Apache-2.0, as described in the README, with no additional terms or conditions.

## Code of conduct

Everyone taking part is expected to follow our [Code of Conduct](CODE_OF_CONDUCT.md).
