mod banner;
mod font;

use banner::{generate_banner, text_to_ascii};

/// Print help information
fn print_help() {
    println!("ASCII Banner - ASCII Art Text Generator");
    println!();
    println!("Usage:");
    println!("  ascii-banner <text>           Generate ASCII art with border");
    println!("  ascii-banner <text> --no-box  Generate ASCII art without border");
    println!("  ascii-banner --help           Show this help message");
    println!();
    println!("Arguments:");
    println!("  <text>    Text to convert (supports A-Z, 0-9 and common symbols)");
    println!("  --no-box  Don't display border");
    println!("  --help    Show this help message");
    println!();
    println!("Examples:");
    println!("  ascii-banner \"HELLO\"");
    println!("  ascii-banner \"RUST 2024\" --no-box");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // No arguments or --help
    if args.len() < 2 || args.contains(&"--help".to_string()) {
        print_help();
        return;
    }

    // Check for --no-box flag
    let no_box = args.contains(&"--no-box".to_string());

    // Collect text arguments (filter out --no-box)
    let text: String = args[1..]
        .iter()
        .filter(|arg| *arg != "--no-box")
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");

    if text.is_empty() {
        println!("Error: Please enter text to convert");
        return;
    }

    if no_box {
        // Without border
        if let Some(lines) = text_to_ascii(&text) {
            for line in lines {
                println!("{}", line);
            }
        }
    } else {
        // With border
        println!("{}", generate_banner(&text, 1));
    }
}
