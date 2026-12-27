mod args;
mod launch;
mod mcp;

use args::{Cli, Op};
use clap::Parser;
use overlay_core::*;
use overlay_ipc::Client;
use serde_json::{Value, json};
use std::process::ExitCode;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let as_json = cli.json;
    if let Op::Mcp { autostart } = cli.op {
        return match mcp::run(autostart).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("overlaykit mcp: {e}");
                ExitCode::FAILURE
            }
        };
    }
    match run(cli.op).await {
        Ok(value) => {
            if as_json {
                println!("{value}");
            } else {
                print_human(&value);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if as_json {
                println!("{}", json!({ "error": e }));
            } else {
                eprintln!("error: {e}");
            }
            ExitCode::from(match e.code {
                ErrorCode::Unavailable => 3,
                ErrorCode::Timeout => 4,
                _ => 1,
            })
        }
    }
}

fn print_human(value: &Value) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                match v {
                    Value::String(s) => println!("{k}: {s}"),
                    Value::Array(items) if items.is_empty() => println!("{k}: none"),
                    Value::Array(items) => {
                        println!("{k}:");
                        for i in items {
                            println!("  {i}");
                        }
                    }
                    _ => println!("{k}: {v}"),
                }
            }
        }
        Value::String(s) => println!("{s}"),
        v => println!("{v}"),
    }
}

pub async fn connect(name: &str) -> Result<Client> {
    Client::connect(name).await.map_err(|e| {
        OverlayError::new(
            ErrorCode::Unavailable,
            format!("the OverlayKit desktop app is not reachable ({e}), run: overlaykit start"),
        )
    })
}

async fn run(op: Op) -> Result<Value> {
    match op {
        Op::Start => launch::start().await,
        Op::Token => {
            let path = overlay_ipc::data_dir().join("token");
            let token = std::fs::read_to_string(path).map_err(|_| OverlayError::new(ErrorCode::NotFound, "no token yet, run: overlaykit start"))?;
            Ok(Value::String(token.trim().into()))
        }
        Op::Bench { count } => bench(count.clamp(1, 1000)).await,
        op => {
            let command = op.into_command()?;
            connect("cli").await?.request(command).await
        }
    }
}

async fn bench(count: u32) -> Result<Value> {
    let mut client = connect("bench").await?;
    let mut times = vec![];
    let mut missed = 0;
    let started = Instant::now();
    for i in 0..count {
        if started.elapsed() > Duration::from_secs(50) {
            break;
        }
        let annotation = json!({ "type": "circle", "position": { "x": 100 + (i % 20) * 20, "y": 100 }, "radius": 20, "duration_ms": 200 });
        let sent = Instant::now();
        let reply = client
            .request(Command::Create {
                annotation,
                options: WriteOptions {
                    wait_render: true,
                    topology_revision: None,
                },
            })
            .await?;
        if reply["rendered"] == true {
            times.push(sent.elapsed().as_secs_f64() * 1000.0);
        } else {
            missed += 1;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    client.request(Command::EndSession { session_id: "bench".into() }).await?;
    if times.is_empty() {
        return Err(OverlayError::new(ErrorCode::Timeout, "no render acknowledgement was received"));
    }
    times.sort_by(f64::total_cmp);
    let at = |q: f64| (times[((times.len() - 1) as f64 * q).round() as usize] * 100.0).round() / 100.0;
    Ok(json!({ "samples": times.len(), "missed": missed, "p50_ms": at(0.5), "p95_ms": at(0.95), "max_ms": at(1.0) }))
}
