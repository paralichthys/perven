use rmcp::{
    ErrorData as McpError, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_router,
    transport::stdio,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ParseJavaStackTraceArguments {
    /// Raw Java stack trace text.
    stack_trace: String,
}

#[derive(Clone)]
struct PervenMcpServer;

#[tool_router(server_handler)]
impl PervenMcpServer {
    #[tool(
        description = "Parse a Java stack trace and return structured exception and frame evidence. This tool reports trace data; it does not infer a root cause."
    )]
    async fn parse_java_stack_trace(
        &self,
        Parameters(arguments): Parameters<ParseJavaStackTraceArguments>,
    ) -> Result<CallToolResult, McpError> {
        let trace = match perven::parser::parse(&arguments.stack_trace) {
            Ok(trace) => trace,
            Err(error) => {
                return Ok(CallToolResult::error(vec![ContentBlock::text(
                    error.to_string(),
                )]));
            }
        };

        let structured_content = serde_json::to_value(&trace).map_err(|error| {
            McpError::internal_error(
                format!("failed to serialize parsed stack trace: {error}"),
                None,
            )
        })?;
        let text_content = serde_json::to_string_pretty(&structured_content).map_err(|error| {
            McpError::internal_error(
                format!("failed to format parsed stack trace: {error}"),
                None,
            )
        })?;

        let mut result = CallToolResult::success(vec![ContentBlock::text(text_content)]);
        result.structured_content = Some(structured_content);
        Ok(result)
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = PervenMcpServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
