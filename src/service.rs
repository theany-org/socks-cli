use anyhow::{Context, Result};
use std::process::Command;

use crate::app::ServiceStatus;

pub fn get_status() -> Result<(ServiceStatus, String)> {
    let output = Command::new("systemctl")
        .args(["status", "danted", "--no-pager", "-l"])
        .output()
        .context("Failed to run systemctl")?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let combined = if stderr.is_empty() { stdout.clone() } else { format!("{}\n{}", stdout, stderr) };

    // systemctl status exits 0=active, 3=inactive/failed
    let status = if stdout.contains("Active: active (running)") {
        ServiceStatus::Running
    } else if stdout.contains("Active: failed") {
        ServiceStatus::Failed
    } else if stdout.contains("Active: inactive") {
        ServiceStatus::Stopped
    } else if stdout.contains("could not be found") || stderr.contains("could not be found") {
        ServiceStatus::Unknown
    } else {
        ServiceStatus::Stopped
    };

    Ok((status, combined))
}

pub fn start() -> Result<String> {
    run_systemctl("start")
}

pub fn stop() -> Result<String> {
    run_systemctl("stop")
}

pub fn restart() -> Result<String> {
    run_systemctl("restart")
}

#[allow(dead_code)]
pub fn reload() -> Result<String> {
    run_systemctl("reload")
}

fn run_systemctl(action: &str) -> Result<String> {
    let output = Command::new("systemctl")
        .args([action, "danted"])
        .output()
        .context(format!("Failed to run systemctl {}", action))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if !output.status.success() {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(anyhow::anyhow!("{} failed: {}", action, msg.trim()));
    }

    Ok(format!("systemctl {} danted: OK", action))
}
