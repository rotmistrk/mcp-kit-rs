mod memory;
mod fetch;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: mcp-kit <memory|fetch> --stdio");
        std::process::exit(2);
    }

    match args[1].as_str() {
        "memory" => memory::run(),
        "fetch" => fetch::run(),
        "--help" | "-h" => {
            println!("mcp-kit 0.1.0");
            println!("Usage: mcp-kit <memory|fetch> --stdio");
            println!();
            println!("Subcommands:");
            println!("  memory   Persistent key-value memory store");
            println!("  fetch    Fetch web pages as markdown");
        }
        other => {
            eprintln!("Unknown subcommand: {other}");
            eprintln!("Usage: mcp-kit <memory|fetch> --stdio");
            std::process::exit(2);
        }
    }
}
