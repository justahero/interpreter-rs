use clap::Parser;
use interpreter_scan::Scanner;

#[derive(Parser, Debug)]
struct Cli {
    filename: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let args = Cli::parse();

    let result = if let Some(filename) = args.filename {
        run_file(&filename)
    } else {
        run_prompt()
    };

    if let Err(error) = result {
        eprintln!("Failed to run program: {error}");
        std::process::exit(65);
    }

    Ok(())
}

fn run_file(filename: &str) -> anyhow::Result<()> {
    let content = std::fs::read_to_string(filename)?;
    run(&content)
}

fn run_prompt() -> anyhow::Result<()> {
    let stdin = std::io::stdin();
    println!("Welcome to Lox");

    loop {
        print!("> ");

        let mut buffer = String::new();
        stdin.read_line(&mut buffer)?;

        if buffer.is_empty() {
            return Ok(());
        }

        // ignore errors on a single line
        if let Err(error) = run(&buffer) {
            eprintln!("Error: {error}");
        }
    }
}

fn run(source: &str) -> anyhow::Result<()> {
    let scanner = Scanner::new(source);
    Ok(())
}
