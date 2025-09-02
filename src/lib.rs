#![cfg_attr(not(feature = "std"), no_std)]

// Import our custom modules
pub mod ai_mining;
pub mod ai_rewards;

// Runtime configuration
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const NAME: &str = "Laxaum Node";
pub const CHAIN_NAME: &str = "Laxaum";

// Main runtime struct
pub struct Runtime;

impl Runtime {
    pub fn new() -> Self {
        Self
    }
}

// Simple CLI configuration
pub struct Cli;

impl Cli {
    pub fn new() -> Self {
        Self
    }
}

// RPC response structures
#[derive(serde::Serialize)]
struct RpcResponse<T> {
    jsonrpc: String,
    id: u64,
    result: T,
}

#[derive(serde::Serialize)]
struct ErrorResponse {
    jsonrpc: String,
    id: u64,
    error: ErrorInfo,
}

#[derive(serde::Serialize)]
struct ErrorInfo {
    code: i32,
    message: String,
}

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let _cli = Cli::new();
    println!("🚀 Laxaum Node starting...");
    println!("📊 Version: {}", VERSION);
    println!("🏷️  Name: {}", NAME);
    println!("🔗 Starting blockchain node...");
    println!("🌐 HTTP server starting on port 9944...");
    println!("🔌 WebSocket server starting on port 9944...");
    println!("⏳ Node will run continuously (press Ctrl+C to stop)");
    
    // Start HTTP server in background
    tokio::spawn(start_http_server());
    
    // Simulate a running blockchain node
    let mut block_number = 0;
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(6)).await; // 6 second block time
        block_number += 1;
        println!("✨ Block #{} produced at {}", block_number, chrono::Utc::now().format("%H:%M:%S"));
        
        // Simulate some blockchain activity
        if block_number % 10 == 0 {
            println!("💰 Mining reward distributed: 0.1 LXM");
        }
    }
}

async fn start_http_server() {
    use warp::Filter;
    
    // System endpoints
    let system_name = warp::path!("system" / "name")
        .and(warp::get())
        .map(|| {
            let response = RpcResponse {
                jsonrpc: "2.0".to_string(),
                id: 1,
                result: NAME.to_string(),
            };
            warp::reply::json(&response)
        });

    let system_version = warp::path!("system" / "version")
        .and(warp::get())
        .map(|| {
            let response = RpcResponse {
                jsonrpc: "2.0".to_string(),
                id: 1,
                result: VERSION.to_string(),
            };
            warp::reply::json(&response)
        });

    let system_chain = warp::path!("system" / "chain")
        .and(warp::get())
        .map(|| {
            let response = RpcResponse {
                jsonrpc: "2.0".to_string(),
                id: 1,
                result: CHAIN_NAME.to_string(),
            };
            warp::reply::json(&response)
        });

    // Add WebSocket support for Polkadot.js API
    let ws_route = warp::path("ws")
        .and(warp::ws())
        .map(|ws: warp::ws::Ws| {
            ws.on_upgrade(|websocket| async {
                handle_websocket(websocket).await
            })
        });

    // Combine all routes
    let routes = system_name
        .or(system_version)
        .or(system_chain)
        .or(ws_route)
        .with(warp::cors().allow_any_origin());

    println!("✅ HTTP server started on http://localhost:9944");
    println!("✅ WebSocket server started on ws://localhost:9944/ws");
    println!("📡 Available RPC endpoints:");
    println!("   GET /system/name");
    println!("   GET /system/version");
    println!("   GET /system/chain");
    println!("   WS /ws (for Polkadot.js API)");

    warp::serve(routes)
        .run(([127, 0, 0, 1], 9944))
        .await;
}

async fn handle_websocket(ws: warp::ws::WebSocket) {
    use futures_util::{StreamExt, SinkExt};
    
    // Simple WebSocket handler for Polkadot.js API compatibility
    let (mut ws_sender, mut ws_receiver) = ws.split();
    
    // Send initial connection message
    let _ = ws_sender.send(warp::ws::Message::text(
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": "Connected to Laxaum Node"
        }).to_string()
    )).await;
    
    // Keep connection alive and handle messages
    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(msg) => {
                if let Ok(text) = msg.to_str() {
                    // Echo back for now (basic WebSocket support)
                    let _ = ws_sender.send(warp::ws::Message::text(text.to_string())).await;
                }
            }
            Err(_) => break,
        }
    }
} 