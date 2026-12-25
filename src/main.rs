
use std::env;
use tapo::{ApiClient, ApiError};

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("ERROR: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: tapo-armv6 <info|on|off>");
        std::process::exit(2);
    }

    let user = env::var("TAPO_USERNAME")?;
    let password = env::var("TAPO_PASSWORD")?;
    let ip = env::var("TAPO_ADDRESS")?;

    let device = ApiClient::new(&user, &password)
        .p110(&ip)
        .await?;

    match args[1].as_str() {
        "on" => {
            device.on().await?;
            println!("ON");
        }
        "off" => {
            device.off().await?;
            println!("OFF");
        }
        "info" => {
            let info = device.get_device_info().await?;
            println!("{:#?}", info);
        }
        _ => {
            eprintln!("Unknown command");
            std::process::exit(2);
        }
    }

    Ok(())
}
