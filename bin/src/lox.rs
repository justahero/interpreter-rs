use std::io::Write;

use ariadne::{Color, Label, Report, ReportKind, Source};
use ci_interpreter::Execute;
use ci_parser::LoxParser;
use ci_scanner::Scanner;
use clap::Parser;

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
    let mut line = 1;
    println!("Welcome to Lox");

    loop {
        print!("lox:{line:03}> ");
        std::io::stdout().flush().expect("Failed to flush stdout");

        let mut buffer = String::new();
        stdin.read_line(&mut buffer)?;
        line += 1;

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
    let parser = LoxParser::new(Scanner::new(source));
    match parser.parse_program() {
        Ok(statements) => {
            for statement in statements {
                match statement.execute() {
                    Ok(_) => (),
                    Err(error) => eprintln!("Runtime error: {error}"),
                }
            }
        }
        Err(errors) => {
            for err in errors {
                let label = Label::new((filename, err.span()))
                    .with_message(err.reason().to_string())
                    .with_color(Color::Red);

                Report::build(ReportKind::Error, (filename, err.span()))
                    .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
                    .with_code(3)
                    .with_message(err.to_string())
                    .with_label(label)
                    .finish()
                    .eprint((filename, Source::from(source)))
                    .expect("Failed to report error :(")
            }
        }
    }

    Ok(())
}
