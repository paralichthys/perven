use std::fmt;

use crate::model::{Exception, SourceLocation, StackFrame, StackTrace};

/// Parses a Java exception header and its standard stack frames.
pub fn parse(input: &str) -> Result<StackTrace, ParseError> {
    let mut lines = input.lines().enumerate();
    let Some((header_index, header_line)) = lines.find(|(_, line)| !line.trim().is_empty()) else {
        return Err(ParseError::EmptyInput);
    };

    let (exception_type, message) =
        parse_header(header_line).ok_or_else(|| ParseError::InvalidHeader {
            line_number: header_index + 1,
            line: header_line.to_owned(),
        })?;

    let mut frames = Vec::new();
    for (line_index, line) in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if !trimmed.starts_with("at ") {
            return Err(ParseError::UnexpectedLine {
                line_number: line_index + 1,
                line: line.to_owned(),
            });
        }

        let frame = parse_frame(trimmed).ok_or_else(|| ParseError::InvalidFrame {
            line_number: line_index + 1,
            line: line.to_owned(),
        })?;
        frames.push(frame);
    }

    Ok(StackTrace {
        exception: Exception {
            exception_type,
            message,
            frames,
            cause: None,
            suppressed: Vec::new(),
        },
    })
}

/// An error encountered while parsing a Java exception and its frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    EmptyInput,
    InvalidHeader { line_number: usize, line: String },
    InvalidFrame { line_number: usize, line: String },
    UnexpectedLine { line_number: usize, line: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => formatter.write_str("stack trace input is empty"),
            Self::InvalidHeader { line_number, line } => {
                write!(
                    formatter,
                    "invalid exception header on line {line_number}: {line}"
                )
            }
            Self::InvalidFrame { line_number, line } => {
                write!(
                    formatter,
                    "invalid stack frame on line {line_number}: {line}"
                )
            }
            Self::UnexpectedLine { line_number, line } => {
                write!(
                    formatter,
                    "unrecognized stack trace line {line_number}: {line}"
                )
            }
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_header(line: &str) -> Option<(String, Option<String>)> {
    let header = if let Some(thread_header) = line.trim().strip_prefix("Exception in thread ") {
        let thread_header = thread_header.strip_prefix('"')?;
        let closing_quote = thread_header.find('"')?;
        thread_header[closing_quote + 1..].trim()
    } else {
        line.trim()
    };

    let (exception_type, message) = if let Some((exception_type, message)) = header.split_once(": ")
    {
        (exception_type.trim(), Some(message.trim().to_owned()))
    } else if let Some(exception_type) = header.strip_suffix(':') {
        (exception_type.trim(), None)
    } else {
        (header, None)
    };

    if exception_type.is_empty() || exception_type.chars().any(char::is_whitespace) {
        return None;
    }

    Some((exception_type.to_owned(), message))
}

fn parse_frame(line: &str) -> Option<StackFrame> {
    let body = line.strip_prefix("at ")?;
    let source_start = body.find('(')?;
    let method_path = body[..source_start].trim();
    let source_text = body[source_start + 1..].strip_suffix(')')?.trim();
    if source_text.is_empty() {
        return None;
    }

    // Java 9+ prefixes frames with a module name, such as `java.base/`.
    let method_path = method_path
        .split_once('/')
        .map_or(method_path, |(_, class_and_method)| class_and_method);
    let (class_name, method_name) = method_path.rsplit_once('.')?;
    if class_name.is_empty() || method_name.is_empty() {
        return None;
    }

    let source = match source_text {
        "Native Method" => SourceLocation::Native,
        "Unknown Source" => SourceLocation::Unknown,
        source => {
            let (file_name, line_number) = match source.rsplit_once(':') {
                Some((file_name, line_number)) => match line_number.parse::<u32>() {
                    Ok(line_number) if !file_name.is_empty() => (file_name, Some(line_number)),
                    _ => (source, None),
                },
                None => (source, None),
            };
            SourceLocation::File {
                file_name: file_name.to_owned(),
                line_number,
            }
        }
    };

    Some(StackFrame {
        class_name: class_name.to_owned(),
        method_name: method_name.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use crate::model::SourceLocation;

    use super::{ParseError, parse};

    #[test]
    fn parses_standard_exception_fixture() {
        let trace = parse(include_str!("../tests/fixtures/standard_exception.txt"))
            .expect("fixture should parse");

        assert_eq!(
            trace.exception.exception_type,
            "java.lang.NullPointerException"
        );
        assert_eq!(
            trace.exception.message.as_deref(),
            Some("Cannot invoke \"String.length()\" because \"name\" is null")
        );
        assert_eq!(trace.exception.frames.len(), 2);
        assert_eq!(trace.exception.frames[0].class_name, "com.example.Greeting");
        assert_eq!(trace.exception.frames[0].method_name, "format");
        assert_eq!(
            trace.exception.frames[0].source,
            SourceLocation::File {
                file_name: "Greeting.java".to_owned(),
                line_number: Some(18),
            }
        );
    }

    #[test]
    fn parses_header_without_message_and_native_and_unknown_sources() {
        let trace = parse(
            "Exception in thread \"main\" java.lang.LinkageError:\n\
             \tat example.Native.call(Native Method)\n\
             \tat example.Generated.run(Unknown Source)",
        )
        .expect("header and source variants should parse");

        assert_eq!(trace.exception.exception_type, "java.lang.LinkageError");
        assert_eq!(trace.exception.message, None);
        assert_eq!(trace.exception.frames[0].source, SourceLocation::Native);
        assert_eq!(trace.exception.frames[1].source, SourceLocation::Unknown);
    }

    #[test]
    fn parses_file_without_line_number_and_module_qualified_frame() {
        let trace = parse(
            "java.lang.RuntimeException\n\
             \tat java.base/java.lang.Thread.run(Thread.java)",
        )
        .expect("module-qualified frame should parse");

        assert_eq!(trace.exception.frames[0].class_name, "java.lang.Thread");
        assert_eq!(
            trace.exception.frames[0].source,
            SourceLocation::File {
                file_name: "Thread.java".to_owned(),
                line_number: None,
            }
        );
    }

    #[test]
    fn rejects_caused_by_until_relationship_parsing_is_implemented() {
        let error = parse(
            "java.lang.RuntimeException: outer\n\
             \tat example.Main.run(Main.java:10)\n\
             Caused by: java.lang.IllegalStateException: inner",
        )
        .expect_err("cause lines are not supported in this phase");

        assert_eq!(
            error,
            ParseError::UnexpectedLine {
                line_number: 3,
                line: "Caused by: java.lang.IllegalStateException: inner".to_owned(),
            }
        );
    }

    #[test]
    fn reports_empty_and_malformed_input() {
        assert_eq!(parse(" \n\t\n"), Err(ParseError::EmptyInput));
        assert!(matches!(
            parse("not a stack trace"),
            Err(ParseError::InvalidHeader { line_number: 1, .. })
        ));
        assert!(matches!(
            parse("java.lang.RuntimeException\n  at missing-source"),
            Err(ParseError::InvalidFrame { line_number: 2, .. })
        ));
    }
}
