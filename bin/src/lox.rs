mod report;

use ariadne::{Color, Fmt, Source};
use ci_interpreter::{Interpreter, Resolver};
use ci_parser::LoxParser;
use ci_scanner::Scanner;
use clap::Parser;
use rustyline::{DefaultEditor, error::ReadlineError};

use crate::report::Reporter;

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
    run(&content, filename, &mut Interpreter::new())
}

fn run_prompt() -> anyhow::Result<()> {
    let mut rl = DefaultEditor::new()?;
    let mut line = 1;
    println!("Welcome to Lox");

    let mut interpreter = Interpreter::new();

    loop {
        let readline = rl.readline(&format!("{}:{line:03}> ", "lox".fg(Color::Blue)));
        match readline {
            Ok(line) => {
                if let Err(error) = run(&line, "prompt", &mut interpreter) {
                    eprintln!("Error: {error}");
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("CTRL-C");
                break;
            }
            Err(error) => {
                // ignore errors on a single line
                eprintln!("Error: {error}");
            }
        }
        line += 1;
    }

    Ok(())
}

/// TODO: update code to support environment or interpreter over all calls or run
///
/// When running in prompt mode each source line is treated separately, a new parser and interpreter are used, therefore losing environment.
fn run(source: &str, filename: &str, interpreter: &mut Interpreter) -> anyhow::Result<()> {
    let parser = LoxParser::new(Scanner::new(source));
    match parser.parse_program() {
        Ok(statements) => {
            let mut resolver = Resolver::new(interpreter);
            match resolver.resolve(&statements[..]) {
                Ok(_) => match interpreter.interpret(statements) {
                    Ok(()) => (),
                    Err(errors) => {
                        for error in errors {
                            error
                                .report(filename)
                                .eprint((filename.to_string(), Source::from(source)))
                                .expect("Failed to report error :(");
                        }
                    }
                },
                Err(error) => {
                    error
                        .report(filename)
                        .eprint((filename.to_string(), Source::from(source)))
                        .expect("Failed to report error :(");
                }
            }
        }
        Err(errors) => {
            for report in errors.iter().map(|error| error.report(filename)) {
                report
                    .eprint((filename.to_string(), Source::from(source)))
                    .expect("Failed to report parser error :(");
            }
        }
    }

    Ok(())
}
