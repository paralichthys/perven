use serde::{Deserialize, Serialize};

/// A Java stack trace and its top-level exception.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackTrace {
    pub exception: Exception,
}

/// An exception and its associated stack frames and nested exceptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exception {
    pub exception_type: String,
    pub message: Option<String>,
    pub frames: Vec<StackFrame>,
    /// Number of trailing frames shared with the enclosing exception.
    pub frames_omitted: usize,
    pub cause: Option<Box<Exception>>,
    pub suppressed: Vec<Exception>,
}

/// A single Java stack frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackFrame {
    pub class_name: String,
    pub method_name: String,
    pub source: SourceLocation,
}

/// Source information attached to a Java stack frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceLocation {
    File {
        file_name: String,
        line_number: Option<u32>,
    },
    Native,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::{Exception, SourceLocation, StackFrame, StackTrace};

    #[test]
    fn stack_trace_serialization_round_trips_nested_exceptions_and_sources() {
        let trace = StackTrace {
            exception: Exception {
                exception_type: "java.lang.IllegalStateException".to_owned(),
                message: Some("request failed".to_owned()),
                frames: vec![StackFrame {
                    class_name: "com.example.Client".to_owned(),
                    method_name: "send".to_owned(),
                    source: SourceLocation::File {
                        file_name: "Client.java".to_owned(),
                        line_number: Some(54),
                    },
                }],
                frames_omitted: 0,
                cause: Some(Box::new(Exception {
                    exception_type: "java.net.ConnectException".to_owned(),
                    message: Some("Connection refused".to_owned()),
                    frames: vec![StackFrame {
                        class_name: "sun.nio.ch.Net".to_owned(),
                        method_name: "connect0".to_owned(),
                        source: SourceLocation::Native,
                    }],
                    frames_omitted: 0,
                    cause: None,
                    suppressed: Vec::new(),
                })),
                suppressed: Vec::new(),
            },
        };

        let json = serde_json::to_string(&trace).expect("model should serialize");
        let decoded: StackTrace = serde_json::from_str(&json).expect("model should deserialize");

        assert_eq!(decoded, trace);
    }

    #[test]
    fn source_location_supports_unknown_source() {
        let source = SourceLocation::Unknown;
        let json = serde_json::to_string(&source).expect("source should serialize");
        let decoded: SourceLocation =
            serde_json::from_str(&json).expect("source should deserialize");

        assert_eq!(decoded, source);
    }
}
