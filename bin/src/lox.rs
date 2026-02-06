use ariadne::{ColorGenerator, Label, Report, ReportKind, Source};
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
    run(&content, filename)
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
        if let Err(error) = run(&buffer, "prompt") {
            eprintln!("Error: {error}");
        }
    }
}

fn run(source: &str, filename: &str) -> anyhow::Result<()> {
    let scanner = Scanner::new(source);
    match scanner.scan() {
        Ok(_tokens) => {
            println!("Successfully parsed tokens.");
        }
        Err(error) => {
            let mut colors = ColorGenerator::new();
            let a = colors.next();

            let error_span = error.span_start..error.span_end;
            let label = Label::new((filename, error_span))
                .with_message(error.message)
                .with_color(a);

            Report::build(ReportKind::Error, (filename, 1..1))
                .with_code(3)
                .with_message("Scan error")
                .with_label(label)
                .with_note(format!("Unknown identifier found"))
                .finish()
                .eprint((filename, Source::from(source)))
                .unwrap();
        }
    }
    Ok(())
}
