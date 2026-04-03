use anyhow::Result;
use std::process::Command;

/// Fetch the last `lines` log entries from journalctl for danted.
pub fn fetch_logs(lines: usize) -> Result<Vec<String>> {
    let output = Command::new("journalctl")
        .args([
            "-u", "danted",
            "--no-pager",
            "-n", &lines.to_string(),
            "--output=short-iso",
        ])
        .output()
        .map_err(|e| anyhow::anyhow!("Failed to run journalctl: {}", e))?;

    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    Ok(lines)
}
