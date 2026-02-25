#[cfg(test)]
mod tests {
    use anyhow::anyhow;
    use ci_interpreter::Interpreter;
    use ci_parser::LoxParser;
    use ci_scanner::Scanner;

    #[test]
    fn parses_all_valid_programs() -> anyhow::Result<()> {
        let paths = glob::glob("../files/**/*.lox")?;

        for path in paths {
            let path = path?;
            let content = std::fs::read_to_string(path.clone())
                .expect(&format!("Failed to read file {:?}", path));

            println!("parsing file {path:?}");

            let scanner = Scanner::new(&content);
            let result = LoxParser::new(scanner).parse_program();

            let statements = result.map_err(|errors| {
                let message = errors
                    .iter()
                    .map(|error| error.to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                anyhow!(format!(
                    "Failed to parse file {:?} with errors:\n{}",
                    path, message
                ))
            })?;

            let mut interpreter = Interpreter::new();
            assert!(interpreter.interpret(statements).is_ok());
        }

        Ok(())
    }
}
