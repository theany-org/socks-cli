use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub uid: u32,
    pub shell: String,
    pub locked: bool,
}

/// Read /etc/passwd and return users in the proxy-relevant range (uid >= 1000, not nobody/root).
/// Dante with PAM auth uses regular system users, so we list all non-system humans + service accounts
/// that have been specifically created for proxy use.
/// We filter to uid 1000-60000 to skip system accounts.
pub fn list_proxy_users() -> Result<Vec<User>> {
    let output = std::fs::read_to_string("/etc/passwd")
        .context("Failed to read /etc/passwd")?;

    let shadow_locked = read_locked_users();

    let mut users = Vec::new();
    for line in output.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 7 {
            continue;
        }
        let name = fields[0];
        let uid: u32 = fields[2].parse().unwrap_or(0);
        let shell = fields[6];

        // Include uid 1000-60000 (regular users) + common proxy user range
        if uid < 1000 || uid > 60000 {
            continue;
        }

        let locked = shadow_locked.contains(&name.to_string());

        users.push(User {
            name: name.to_string(),
            uid,
            shell: shell.to_string(),
            locked,
        });
    }

    users.sort_by_key(|u| u.name.clone());
    Ok(users)
}

fn read_locked_users() -> Vec<String> {
    let Ok(shadow) = std::fs::read_to_string("/etc/shadow") else {
        return vec![];
    };
    shadow
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, ':');
            let name = parts.next()?;
            let hash = parts.next()?;
            if hash.starts_with('!') || hash.starts_with('*') {
                Some(name.to_string())
            } else {
                None
            }
        })
        .collect()
}

/// Add a new system user without a home directory and with /sbin/nologin shell.
/// This is the typical setup for Dante proxy-only users.
pub fn add_user(username: &str, password: &str) -> Result<()> {
    validate_username(username)?;

    let status = Command::new("useradd")
        .args([
            "--no-create-home",
            "--shell", "/usr/sbin/nologin",
            "--comment", "Dante SOCKS5 proxy user",
            username,
        ])
        .status()
        .context("Failed to run useradd")?;

    if !status.success() {
        let code = status.code().unwrap_or(-1);
        return Err(anyhow::anyhow!(
            "useradd failed (exit {}). User may already exist.",
            code
        ));
    }

    set_password(username, password)?;
    Ok(())
}

/// Delete a system user.
pub fn delete_user(username: &str) -> Result<()> {
    let status = Command::new("userdel")
        .arg(username)
        .status()
        .context("Failed to run userdel")?;

    if !status.success() {
        return Err(anyhow::anyhow!(
            "userdel failed (exit {})",
            status.code().unwrap_or(-1)
        ));
    }
    Ok(())
}

/// Change a user's password using chpasswd (stdin: "user:pass\n").
pub fn set_password(username: &str, password: &str) -> Result<()> {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new("chpasswd")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to run chpasswd")?;

    let stdin = child.stdin.as_mut().context("Failed to open chpasswd stdin")?;
    write!(stdin, "{}:{}\n", username, password).context("Failed to write to chpasswd")?;

    let output = child.wait_with_output().context("chpasswd wait failed")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow::anyhow!("chpasswd failed: {}", err.trim()));
    }
    Ok(())
}

fn validate_username(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(anyhow::anyhow!("Username cannot be empty"));
    }
    if name.len() > 32 {
        return Err(anyhow::anyhow!("Username too long (max 32 chars)"));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') {
        return Err(anyhow::anyhow!(
            "Username may only contain letters, digits, _, -, ."
        ));
    }
    if name.starts_with('-') {
        return Err(anyhow::anyhow!("Username cannot start with -"));
    }
    Ok(())
}
