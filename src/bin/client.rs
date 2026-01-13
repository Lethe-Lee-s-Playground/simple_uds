use reqwest::Client;
use std::{error::Error, path::Path};

// The path where the Unix domain socket file is located.
const SOCKET_PATH: &str = "/tmp/hyperlocal.sock";
// A placeholder URL that must match the server route, but the hostname is ignored.
const PLACEHOLDER_URL: &str = "http://localhost/";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Rust UDS Client connecting to: {}", SOCKET_PATH);

    // 1. Check if the socket file exists before attempting to connect
    if !Path::new(SOCKET_PATH).exists() {
        eprintln!(
            "Error: Unix socket file not found at {}. Is the server running?",
            SOCKET_PATH
        );
        return Err("Socket file missing".into());
    }

    // 2. Configure the reqwest Client to use the Unix socket
    // The .unix_socket() method tells the client to bypass the network stack
    // and use the provided file path for connectivity.
    let client = Client::builder().unix_socket(SOCKET_PATH).build()?;

    // 3. Make the GET request
    // We still use a full URL, but reqwest uses the configured socket path instead
    // of resolving 'localhost'. The '/' route must match the daemon's route setup.
    let response = client.get(PLACEHOLDER_URL).send().await?;

    // 4. Check status and print the response body
    if response.status().is_success() {
        let body = response.text().await?;
        println!("\n--- Server Response ---");
        println!("{}", body.trim());
        println!("-----------------------\n");
    } else {
        eprintln!("Server responded with error status: {}", response.status());
        // Print the error body for debugging
        let body = response.text().await?;
        eprintln!("Response Body: {}", body);
    }

    Ok(())
}
