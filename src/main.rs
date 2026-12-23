#[tokio::main]
async fn main() {
    if let Err(error) = presence::run().await {
        eprintln!("Presence failed to start: {error}");
        std::process::exit(1);
    }
}
