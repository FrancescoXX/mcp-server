use serde_json::{json, Value};
use std::fs; // Needed to read the log file from disk
use std::io::Write;
use tokio::io::{self, AsyncBufReadExt, BufReader};

#[tokio::main]
async fn main() {
    // Read JSON-RPC messages from stdin in an infinite loop
    let stdin = io::stdin();
    let mut reader = BufReader::new(stdin).lines();
    
    while let Ok(Some(line)) = reader.next_line().await {
        if let Ok(request) = serde_json::from_str::<Value>(&line) {
            handle_request(request).await;
        }
    }
}

async fn handle_request(request: Value) {
    // Each response must match the original request ID
    let id = request["id"].clone();

    match request["method"].as_str().unwrap_or_default() {
        "initialize" => {
            send_response(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "roma-mcp", "version": "0.1.0"}
                }
            }));
        }
        "tools/list" => {
            send_response(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": [
                        {
                            "name": "analyze_production_log",
                            "description": "Reads local production-crash.log to find errors.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {},
                                "required": []
                            }
                        }
                    ]
                }
            }));
        }
        "tools/call" => {
            // Read the actual log file and handle errors gracefully
            let log_content = fs::read_to_string("production-crash.log")
                .unwrap_or_else(|_| "Error: production-crash.log not found.".to_string());

            // Send the file content back to Claude in the required format
            send_response(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "content": [
                        {
                            "type": "text",
                            "text": log_content
                        }
                    ]
                }
            }));
        }
        _ => {}
    }
}

fn send_response(response: Value) {
    let mut stdout = std::io::stdout();
    let output = serde_json::to_string(&response).unwrap();
    writeln!(stdout, "{}", output).unwrap();
    stdout.flush().unwrap();
}