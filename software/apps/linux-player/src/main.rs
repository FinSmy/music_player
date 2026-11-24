use anyhow::Result;
use tokio::signal;

mod platform;

use platform::linux::snapcast_process::SnapcastProcess;

#[tokio::main]
async fn main() -> Result<()> {
    let mut snapcast = SnapcastProcess::start("/etc/snapserver.conf")?;

    println!("Music player running");

    // Wait for Ctrl+C.
    signal::ctrl_c().await?;

    println!("Application shutting down");

    snapcast.shutdown().await?;

    Ok(())
}
