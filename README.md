# json-parser

A tiny Rust tool that pretty-prints or validates JSON files using `serde_json`.

Summary

- Reads a JSON file path from the command line and prints a nicely formatted JSON or reports parse errors.

Usage

Build:

```powershell
cargo build --release
```

Run:

```powershell
cargo run --release -- path/to/file.json
```

Example

```powershell
cargo run --release -- sample.json
```

Notes / Next steps

- Add support for reading from stdin if `-` is provided as the file path.
- Add unit tests covering valid and invalid JSON input.

License

MIT — see LICENSE file.
