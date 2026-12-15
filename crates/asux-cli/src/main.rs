#![forbid(unsafe_code)]

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "asux",
    version,
    about = "Diagnostica la compatibilidad de laptops ASUS con Linux"
)]
struct Cli {}

fn main() {
    let _ = Cli::parse();
}
