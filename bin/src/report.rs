use ariadne::{Color, Label, Report, ReportKind};
use ci_interpreter::RuntimeError;
use ci_parser::ParserError;

pub type ErrorReport<'r> = ariadne::Report<'r, (String, std::ops::Range<usize>)>;

/// Trait to generate an error report.
pub trait Reporter {
    fn report(&self, filename: &str) -> ErrorReport<'_>;
}

impl Reporter for RuntimeError {
    fn report(&self, _filename: &str) -> ErrorReport<'_> {
        unimplemented!()
    }
}

impl Reporter for ParserError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();
        let span = self.span();
        let label = Label::new((filename.clone(), span.clone()))
            .with_message(self.reason().to_string())
            .with_color(Color::Red);

        Report::build(ReportKind::Error, (filename.clone(), span.clone()))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_code(3)
            .with_message(self.reason().to_string())
            .with_label(label)
            .finish()
    }
}
