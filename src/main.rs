use clap::Parser;
use futures::stream::StreamExt;
use std::str;
use tokio::signal::unix::{SignalKind, signal};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, default_value_t = String::from("localhost"))]
    hostname: String,

    #[arg(short, long, default_value_t = 4222)]
    port: u16,

    #[arg(short, long, default_value_t = String::from("minecraft"))]
    subject: String,
}

#[tokio::main]
async fn main() {
    let mut sigterm = match signal(SignalKind::terminate()) {
        Ok(c) => c,
        Err(_) => {
            println!("/stop");
            return;
        }
    };
    let args = Args::parse();
    let client = match async_nats::connect(format!("{}:{}", args.hostname, args.port)).await {
        Ok(c) => c,
        Err(_) => {
            println!("/stop");
            return;
        }
    };

    let mut subscriber = match client.subscribe(args.subject).await {
        Ok(c) => c,
        Err(_) => {
            println!("/stop");
            return;
        }
    };
    loop {
        tokio::select! {
            _ = sigterm.recv() => {
                break;
            }
            maybe_message = subscriber.next() => {
                match maybe_message {
                    Some(message) => {
                        let maybe_payload = str::from_utf8(&message.payload);
                        match maybe_payload {
                            Ok(payload) => {
                                println!("{}", payload);
                            },
                            Err(_) => {
                                println!("/stop");
                                return;
                            }
                        }
                    },
                    None => {
                        break;
                    }
                }
            }
        }
    }
    println!("/stop");
}
