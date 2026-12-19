use std::fmt;

use crate::model::{Exception, SourceLocation, StackFrame, StackTrace};

/// Parses a Java exception header and its standard stack frames.
pub fn parse(input: &str) -> Result<StackTrace, ParseError> {
    let lines: Vec<_> = input.lines().collect();
    let Some((header_index, header_line)) = lines
        .iter()
        .enumerate()
        .find(|(_, line)| !line.trim().is_empty())
    else {
        return Err(ParseError::EmptyInput);
    };

    let (header_indent, header) = split_indent(header_line);
    let (exception, consumed) = parse_exception_block(&lines, header_index, header_indent, header)?;

    if let Some((line_index, line)) = lines
        .iter()
        .enumerate()
        .skip(consumed)
        .find(|(_, line)| !line.trim().is_empty())
    {
        return Err(ParseError::UnexpectedLine {
            line_number: line_index + 1,
            line: (*line).to_owned(),
        });
    }

    Ok(StackTrace { exception })
}

fn parse_exception_block(
    lines: &[&str],
    header_index: usize,
    header_indent: &str,
    header: &str,
) -> Result<(Exception, usize), ParseError> {
    let (exception_type, message) =
        parse_header(header).ok_or_else(|| ParseError::InvalidHeader {
            line_number: header_index + 1,
            line: lines[header_index].to_owned(),
        })?;

    let mut exception = Exception {
        exception_type,
        message,
        frames: Vec::new(),
        frames_omitted: 0,
        cause: None,
        suppressed: Vec::new(),
    };
    let mut line_index = header_index + 1;
    let mut body_started = false;
    let mut continuation_start = None;
    let mut malformed_frame = None;

    while let Some(line) = lines.get(line_index) {
        if line.trim().is_empty() {
            line_index += 1;
            continue;
        }

        let (indent, content) = split_indent(line);
        if indent.starts_with(header_indent) && indent.len() > header_indent.len() {
            if content.starts_with("at ") {
                if let Some(frame) = parse_frame(content) {
                    exception.frames.push(frame);
                    body_started = true;
                    line_index += 1;
                    continue;
                }

                if !body_started && exception.message.is_some() {
                    continuation_start.get_or_insert(line_index);
                    malformed_frame.get_or_insert((line_index, (*line).to_owned()));
                    append_message_line(&mut exception.message, line);
                    line_index += 1;
                    continue;
                }

                return Err(ParseError::InvalidFrame {
                    line_number: line_index + 1,
                    line: (*line).to_owned(),
                });
            }

            if let Some(omitted) = parse_omitted_frames(content) {
                exception.frames_omitted = omitted;
                body_started = true;
                line_index += 1;
                continue;
            }

            if let Some(suppressed_header) = content.strip_prefix("Suppressed: ") {
                let (suppressed, next_line) =
                    parse_exception_block(lines, line_index, indent, suppressed_header)?;
                exception.suppressed.push(suppressed);
                body_started = true;
                line_index = next_line;
                continue;
            }
        }

        if indent == header_indent
            && let Some(cause_header) = content.strip_prefix("Caused by: ")
        {
            if exception.cause.is_some() {
                return Err(ParseError::UnexpectedLine {
                    line_number: line_index + 1,
                    line: (*line).to_owned(),
                });
            }

            let (cause, next_line) =
                parse_exception_block(lines, line_index, indent, cause_header)?;
            exception.cause = Some(Box::new(cause));
            body_started = true;
            line_index = next_line;
            continue;
        }

        if !body_started && exception.message.is_some() {
            continuation_start.get_or_insert(line_index);
            append_message_line(&mut exception.message, line);
            line_index += 1;
            continue;
        }

        break;
    }

    if !body_started {
        if let Some((line_index, line)) = malformed_frame {
            return Err(ParseError::InvalidFrame {
                line_number: line_index + 1,
                line,
            });
        }
        if let Some(line_index) = continuation_start {
            return Err(ParseError::UnexpectedLine {
                line_number: line_index + 1,
                line: lines[line_index].to_owned(),
            });
        }
    }

    Ok((exception, line_index))
}

fn append_message_line(message: &mut Option<String>, line: &str) {
    if let Some(message) = message {
        if !message.is_empty() {
            message.push('\n');
        }
        message.push_str(line);
    }
}

fn split_indent(line: &str) -> (&str, &str) {
    let indent_end = line
        .find(|character: char| character != ' ' && character != '\t')
        .unwrap_or(line.len());
    line.split_at(indent_end)
}

fn parse_omitted_frames(content: &str) -> Option<usize> {
    let count = content.strip_prefix("... ")?.strip_suffix(" more")?;
    count.parse().ok()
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
    let header = if let Some(thread_header) = line.trim_start().strip_prefix("Exception in thread ")
    {
        let thread_header = thread_header.strip_prefix('"')?;
        let closing_quote = thread_header.find('"')?;
        thread_header[closing_quote + 1..].trim_start()
    } else {
        line.trim_start()
    };

    let (exception_type, message) = if let Some((exception_type, message)) = header.split_once(": ")
    {
        (exception_type.trim(), Some(message.trim().to_owned()))
    } else if let Some(exception_type) = header.trim_end().strip_suffix(':') {
        (exception_type.trim(), None)
    } else {
        (header.trim_end(), None)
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
    fn parses_caused_by_fixture() {
        let trace = parse(include_str!("../tests/fixtures/caused_by_exception.txt"))
            .expect("caused-by fixture should parse");
        let cause = trace
            .exception
            .cause
            .as_deref()
            .expect("cause should be parsed");

        assert_eq!(
            trace.exception.exception_type,
            "java.lang.IllegalStateException"
        );
        assert_eq!(cause.exception_type, "java.net.ConnectException");
        assert_eq!(cause.message.as_deref(), Some("Connection refused"));
        assert_eq!(cause.frames.len(), 2);
        assert_eq!(cause.frames[0].source, SourceLocation::Native);
    }

    #[test]
    fn parses_suppressed_nested_cause_and_abbreviated_frames() {
        let trace = parse(include_str!(
            "../tests/fixtures/relationships_exception.txt"
        ))
        .expect("nested exception fixture should parse");
        let root = trace.exception;
        let suppressed = &root.suppressed[0];
        let suppressed_cause = suppressed
            .cause
            .as_deref()
            .expect("suppressed exception cause should be parsed");
        let cause = root.cause.as_deref().expect("root cause should be parsed");

        assert_eq!(root.exception_type, "java.lang.IllegalStateException");
        assert_eq!(root.suppressed.len(), 1);
        assert_eq!(suppressed.exception_type, "java.io.IOException");
        assert_eq!(
            suppressed_cause.exception_type,
            "java.lang.IllegalArgumentException"
        );
        assert_eq!(suppressed_cause.frames_omitted, 1);
        assert_eq!(cause.exception_type, "java.lang.RuntimeException");
        assert_eq!(cause.frames_omitted, 0);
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

    #[test]
    fn parses_multiline_exception_messages_before_stack_frames() {
        let trace = parse(
            "junit.framework.AssertionFailedError: \n\
             Expected: window.f=function(a){}\n\
             Actual  : window.f=function(){}\n\
             \tat com.google.javascript.jscomp.CompilerTest.run(CompilerTest.java:42)",
        )
        .expect("multiline exception message should parse before its frames");

        assert_eq!(
            trace.exception.message.as_deref(),
            Some("Expected: window.f=function(a){}\nActual  : window.f=function(){}")
        );
        assert_eq!(trace.exception.frames.len(), 1);
        assert_eq!(trace.exception.frames[0].method_name, "run");

        let thread_trace = parse(
            "Exception in thread \"main\" java.lang.IllegalStateException: \n\
             extra context\n\
             \tat example.Main.run(Main.java:42)",
        )
        .expect("thread headers should also retain empty messages with continuations");
        assert_eq!(
            thread_trace.exception.message.as_deref(),
            Some("extra context")
        );
    }

    #[test]
    fn parses_indented_message_continuation_that_looks_like_a_frame() {
        let trace = parse(
            "java.lang.RuntimeException: failure\n at [context: input, line: 1]\n\
             \tat example.Parser.run(Parser.java:100)",
        )
        .expect("indented message context should remain part of the exception message");

        assert_eq!(
            trace.exception.message.as_deref(),
            Some("failure\n at [context: input, line: 1]")
        );
        assert_eq!(trace.exception.frames.len(), 1);
    }

    #[test]
    fn does_not_treat_malformed_or_trailing_lines_as_message_continuations() {
        assert!(matches!(
            parse("java.lang.RuntimeException: failure\n  at missing-source"),
            Err(ParseError::InvalidFrame { line_number: 2, .. })
        ));
        assert!(matches!(
            parse("java.lang.RuntimeException: failure\ncontinued message without frames"),
            Err(ParseError::UnexpectedLine { line_number: 2, .. })
        ));
        assert!(matches!(
            parse(
                "java.lang.RuntimeException: failure\n\
                   \tat example.Main.run(Main.java:1)\n\
                   trailing diagnostic"
            ),
            Err(ParseError::UnexpectedLine { line_number: 3, .. })
        ));
    }
}
