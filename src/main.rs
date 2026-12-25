
use std::env;
use tapo::ApiClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: tapo-armv6 <info|on|off>");
        std::process::exit(2);
    }

    let username = env::var("TAPO_USERNAME")?;
    let password = env::var("TAPO_PASSWORD")?;
    let address = env::var("TAPO_ADDRESS")?;

    let device = ApiClient::new(&username, &password)
        .p110(&address)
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
            eprintln!("Commande inconnue");
            std::process::exit(2);
        }
    }

    Ok(())
}
