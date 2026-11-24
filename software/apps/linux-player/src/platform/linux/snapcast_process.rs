use anyhow::{Context, Result};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use std::process::ExitStatus;
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::time::timeout;

pub struct SnapcastProcess {
    child: Child,
}

impl SnapcastProcess {
    pub fn start(config_path: &str) -> Result<Self> {
        let child = Command::new("snapserver")
            .arg("-c")
            .arg(config_path)
            .spawn()
            .context("Failed to start Snapcast server")?;

        println!("Started Snapcast server: PID {:?}", child.id());

        Ok(Self { child })
    }

    pub async fn wait(&mut self) -> Result<ExitStatus> {
        self.child
            .wait()
            .await
            .context("Failed waiting for Snapcast")
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        let Some(pid) = self.child.id() else {
            return Ok(());
        };

        println!("Stopping Snapcast server...");

        // Ask Snapcast to shut down gracefully.
        let _ = kill(Pid::from_raw(pid as i32), Signal::SIGTERM);

        // Give it five seconds to exit.
        match timeout(Duration::from_secs(5), self.child.wait()).await {
            Ok(status) => {
                println!("Snapcast exited: {:?}", status?);
            }

            Err(_) => {
                println!("Snapcast did not exit; forcing termination");

                self.child.kill().await?;
                self.child.wait().await?;
            }
        }

        Ok(())
    }
}
