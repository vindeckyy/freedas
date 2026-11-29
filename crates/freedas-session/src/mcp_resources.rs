//! Built-in MCP resource tools: `list_mcp_resources`,
//! `list_mcp_resource_templates`, and `read_mcp_resource`. Exposed only when
//! at least one MCP server is connected for the run.

use freedas_provider::ToolSchema;

pub(crate) const LIST_RESOURCES: &str = "list_mcp_resources";
pub(crate) const LIST_TEMPLATES: &str = "list_mcp_resource_templates";
pub(crate) const READ_RESOURCE: &str = "read_mcp_resource";

pub(crate) fn is_resource_tool(name: &str) -> bool {
    matches!(name, LIST_RESOURCES | LIST_TEMPLATES | READ_RESOURCE)
}

/// Tool schemas advertised to the model; `servers` names the connected
/// servers so the model can pick one.
pub(crate) fn resource_tool_schemas(servers: &[&str]) -> Vec<ToolSchema> {
    let names = servers.join(", ");
    let server_prop = serde_json::json!({
        "type": "string",
        "description": format!("MCP server name (one of: {names})"),
    });
    vec![
        ToolSchema {
            name: LIST_RESOURCES.into(),
            description: format!(
                "List resources exposed by connected MCP servers ({names}). Omit `server` to list every server."
            ),
            schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "server": server_prop,
                    "cursor": {"type": "string", "description": "Pagination cursor from a previous call (requires `server`)"}
                },
                "additionalProperties": false
            }),
        },
        ToolSchema {
            name: LIST_TEMPLATES.into(),
            description: format!(
                "List URI resource templates advertised by connected MCP servers ({names})."
            ),
            schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "server": server_prop,
                    "cursor": {"type": "string", "description": "Pagination cursor from a previous call (requires `server`)"}
                },
                "additionalProperties": false
            }),
        },
        ToolSchema {
            name: READ_RESOURCE.into(),
            description: format!("Read one MCP resource by URI from a connected server ({names})."),
            schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "server": server_prop,
                    "uri": {"type": "string", "description": "Resource URI as returned by list_mcp_resources"}
                },
                "required": ["server", "uri"],
                "additionalProperties": false
            }),
        },
    ]
}

/// Permission resource for a resource-tool call: `<server>` for listings
/// (`*` for all servers), `<server>:<uri>` for reads.
pub(crate) fn permission_resource(args: &serde_json::Value) -> String {
    let server = args.get("server").and_then(|v| v.as_str()).unwrap_or("*");
    match args.get("uri").and_then(|v| v.as_str()) {
        Some(uri) => format!("{server}:{uri}"),
        None => server.to_string(),
    }
}

/// Run one resource tool against the connected servers. Returns the server
/// that produced the output (for provenance) and pretty JSON text.
pub(crate) async fn call_resource_tool(
    name: &str,
    args: &serde_json::Value,
    servers: &[(String, freedas_mcp::McpServer)],
) -> Result<(String, String), String> {
    let wanted = args
        .get("server")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let cursor = args
        .get("cursor")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.is_empty());
    let find = |server: &str| {
        servers.iter().find(|(n, _)| n == server).ok_or_else(|| {
            let known: Vec<&str> = servers.iter().map(|(n, _)| n.as_str()).collect();
            format!(
                "unknown MCP server `{server}` (connected: {})",
                known.join(", ")
            )
        })
    };
    let pretty =
        |v: serde_json::Value| serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string());
    match name {
        READ_RESOURCE => {
            let server = wanted.ok_or("`server` is required")?;
            let uri = args
                .get("uri")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or("`uri` is required")?;
            let (sname, s) = find(server)?;
            let result = freedas_mcp::read_resource(s, uri).await?;
            let value = serde_json::to_value(&result).map_err(|e| e.to_string())?;
            Ok((sname.clone(), pretty(value)))
        }
        LIST_RESOURCES | LIST_TEMPLATES => {
            let targets: Vec<&(String, freedas_mcp::McpServer)> = match wanted {
                Some(server) => vec![find(server)?],
                None => servers.iter().collect(),
            };
            let mut out = Vec::new();
            for (sname, s) in targets {
                // A cursor belongs to one server's listing.
                let cur = if wanted.is_some() {
                    cursor.clone()
                } else {
                    None
                };
                let listed = if name == LIST_RESOURCES {
                    freedas_mcp::list_resources_with_cursor(s, cur)
                        .await
                        .and_then(|r| serde_json::to_value(&r).map_err(|e| e.to_string()))
                } else {
                    freedas_mcp::list_resource_templates_with_cursor(s, cur)
                        .await
                        .and_then(|r| serde_json::to_value(&r).map_err(|e| e.to_string()))
                };
                out.push(match listed {
                    Ok(v) => serde_json::json!({"server": sname, "result": v}),
                    Err(e) => serde_json::json!({"server": sname, "error": e}),
                });
            }
            let label = wanted.map(str::to_string).unwrap_or_else(|| "*".into());
            Ok((label, pretty(serde_json::Value::Array(out))))
        }
        other => Err(format!("unknown MCP resource tool: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemas_name_the_servers_and_require_read_args() {
        let schemas = resource_tool_schemas(&["docs", "db"]);
        let names: Vec<&str> = schemas.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec![LIST_RESOURCES, LIST_TEMPLATES, READ_RESOURCE]);
        assert!(schemas[0].description.contains("docs, db"));
        assert_eq!(schemas[2].schema["required"][1], "uri");
        assert!(names.iter().all(|n| is_resource_tool(n)));
        assert!(!is_resource_tool("read"));
    }

    #[test]
    fn permission_resources_scope_reads_to_server_and_uri() {
        assert_eq!(permission_resource(&serde_json::json!({})), "*");
        assert_eq!(
            permission_resource(&serde_json::json!({"server": "docs"})),
            "docs"
        );
        assert_eq!(
            permission_resource(&serde_json::json!({"server": "docs", "uri": "file:///a"})),
            "docs:file:///a"
        );
    }

    #[tokio::test]
    async fn unknown_servers_and_missing_args_are_reported() {
        let err = call_resource_tool(READ_RESOURCE, &serde_json::json!({"uri": "x"}), &[])
            .await
            .unwrap_err();
        assert!(err.contains("server"), "{err}");
        let err = call_resource_tool(
            READ_RESOURCE,
            &serde_json::json!({"server": "nope", "uri": "x"}),
            &[],
        )
        .await
        .unwrap_err();
        assert!(err.contains("unknown MCP server"), "{err}");
        let (_, listed) = call_resource_tool(LIST_RESOURCES, &serde_json::json!({}), &[])
            .await
            .unwrap();
        assert_eq!(listed.trim(), "[]");
    }
}
