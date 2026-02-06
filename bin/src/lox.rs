fn main() -> Result<(), String> {
    if let Err(error) = run() {
        eprintln!("Error: {error}")
        std::process::exit(64);
    }
}
