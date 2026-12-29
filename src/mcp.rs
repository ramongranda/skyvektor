//! Stdio transport. Each client owns a dry-run fixture and no write capability.
use rmcp::{RoleServer, ServerHandler, ServiceExt, model::*, service::RequestContext};
use serde_json::{Value, json};
use skyvektor::{Profile, Session};
use std::sync::Mutex;

struct Server(Mutex<Session>);

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("skyvektor", env!("CARGO_PKG_VERSION")))
    }
    async fn list_tools(
        &self,
        params: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        if params.is_some_and(|p| p.cursor.is_some()) {
            return Err(ErrorData::invalid_params("Invalid cursor", None));
        }
        let empty = serde_json::from_str::<JsonObject>(
            r#"{"type":"object","properties":{},"additionalProperties":false}"#,
        )
        .map_err(|_| ErrorData::internal_error("Invalid schema", None))?;
        let act = serde_json::from_str::<JsonObject>(include_str!("../contracts/act.schema.json"))
            .map_err(|_| ErrorData::internal_error("Invalid schema", None))?;
        Ok(ListToolsResult::with_all_items(vec![
            Tool::new(
                "skyvektor_doctor",
                "Report local capabilities",
                empty.clone(),
            ),
            Tool::new(
                "skyvektor_inspect",
                "Inspect the mock checkout and invalidate older references",
                empty.clone(),
            ),
            Tool::new(
                "skyvektor_act",
                "Preview a fixture action. Execution is disabled.",
                act,
            ),
            Tool::new(
                "skyvektor_stop",
                "Stop this client fixture until restart",
                empty,
            ),
        ])
        .with_ttl_ms(0)
        .with_cache_scope(CacheScope::Private))
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        ctx: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let args = request.arguments.unwrap_or_default();
        let mut session = self
            .0
            .lock()
            .map_err(|_| ErrorData::internal_error("Session unavailable", None))?;
        if ctx.ct.is_cancelled() {
            return Err(ErrorData::internal_error("Cancelled", None));
        }
        let result = match request.name.as_ref() {
            "skyvektor_act" => match serde_json::from_value(Value::Object(args)) {
                Ok(req) => json!({"status":session.act(&req)}),
                Err(_) => json!({"status":"invalid_arguments"}),
            },
            "skyvektor_inspect" if args.is_empty() => session.inspect(),
            "skyvektor_stop" if args.is_empty() => json!({"status":session.stop()}),
            "skyvektor_doctor" if args.is_empty() => super::doctor(),
            "skyvektor_inspect" | "skyvektor_stop" | "skyvektor_doctor" => {
                json!({"status":"invalid_arguments"})
            }
            _ => return Err(ErrorData::invalid_params("Unknown tool", None)),
        };
        let ok = matches!(
            result["status"].as_str(),
            Some("ok" | "inspected" | "preview" | "duplicate")
        ) || request.name == "skyvektor_stop" && result["status"] == "stopped";
        Ok(if ok {
            CallToolResult::structured(result)
        } else {
            CallToolResult::structured_error(result)
        }
        .into())
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn serve(allowed: bool) -> Result<(), ()> {
    let server = Server(Mutex::new(Session::new(Profile::DryRun, allowed)));
    server
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|_| ())?
        .waiting()
        .await
        .map_err(|_| ())?;
    Ok(())
}
