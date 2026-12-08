pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct McpToolCallClientEvent {
    pub mcp_tool_call: McpToolCallClientEventMcpToolCall,
}

impl McpToolCallClientEvent {
    pub fn builder() -> McpToolCallClientEventBuilder {
        <McpToolCallClientEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct McpToolCallClientEventBuilder {
    mcp_tool_call: Option<McpToolCallClientEventMcpToolCall>,
}

impl McpToolCallClientEventBuilder {
    pub fn mcp_tool_call(mut self, value: McpToolCallClientEventMcpToolCall) -> Self {
        self.mcp_tool_call = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`McpToolCallClientEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mcp_tool_call`](McpToolCallClientEventBuilder::mcp_tool_call)
    pub fn build(self) -> Result<McpToolCallClientEvent, BuildError> {
        Ok(McpToolCallClientEvent {
            mcp_tool_call: self
                .mcp_tool_call
                .ok_or_else(|| BuildError::missing_field("mcp_tool_call"))?,
        })
    }
}
