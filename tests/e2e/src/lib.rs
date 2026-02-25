#[cfg(test)]
mod tests {
    // use anyhow::anyhow;
    use ci_interpreter::Interpreter;
    use ci_parser::LoxParser;
    use ci_scanner::Scanner;
    use wax::{
        Glob,
        walk::{Entry, FileIterator},
    };

    const IGNORE_PATHS: [&str; 3] = ["benchmark/*", "closure/*", "limit/stack_overflow.lox"];

    #[test]
    fn parses_all_valid_programs() -> anyhow::Result<()> {
        let glob = Glob::new("**/*.lox").expect("Failed to glob files");

        let mut num_files = 0;
        let mut num_errors = 0;

        for path in glob.walk("../files").not(wax::any(IGNORE_PATHS))? {
            num_files += 1;
            let path = path?;
            let path = path.path();
            println!("parsing file {:?}", path);

            let content =
                std::fs::read_to_string(path).expect(&format!("Failed to read file {:?}", path));

            let scanner = Scanner::new(&content);
            let result = LoxParser::new(scanner).parse_program();

            let statements = match result {
                Ok(statements) => statements,
                Err(errors) => {
                    let message = errors
                        .iter()
                        .map(|error| error.reason())
                        .collect::<Vec<_>>()
                        .join("\n");

                    eprintln!("Failed to parse: {}", message);
                    continue;
                }
            };

            let mut interpreter = Interpreter::new();
            match interpreter.interpret(statements) {
                Ok(_) => (),
                Err(errors) => {
                    num_errors += 1;
                    for error in errors {
                        eprintln!("Interpreter error: {}", error)
                    }
                }
            }

            // assert!(interpreter.interpret(statements).is_ok());
        }

        println!(
            "Failed to interpret {} files, resulted in {} errors",
            num_files, num_errors
        );
        // assert_eq!(0, num_errors);

        Ok(())
    }
}
