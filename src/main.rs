use std::env;
use std::fs;

use serde_json::Value;

// - std::env: gives access to the process environment and command-line arguments.
//   Typical uses include reading env::args() to obtain input filenames or flags
//   and reading environment variables to configure runtime behavior.
//
// - std::fs: provides filesystem operations for reading from and writing to files.
//   Typical uses include fs::read_to_string to load a JSON file for parsing,
//   fs::write or std::fs::File for producing output, and other utilities for
//   checking file metadata or creating directories.

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: Usage - cargo run <path-of-json-file>");
        return;
    }

    let path = &args[1];

    match fs::read_to_string(path) {
        Ok(content) => match serde_json::from_str::<Value>(&content) {
            Ok(json) => match serde_json::to_string_pretty(&json) {
                Ok(pretty) => println!("Parsed JSON:\n{}", pretty),
                Err(e) => eprintln!("Failed to format JSON: {}", e),
            },
            Err(e) => eprintln!("Invalid JSON: {}", e),
        },
        Err(e) => eprintln!("Failed to read file: {}", e),
    }
}

