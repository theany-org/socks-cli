use anyhow::Result;

const CONFIG_PATH: &str = "/etc/danted.conf";

pub fn read_config() -> Result<String> {
    let text = std::fs::read_to_string(CONFIG_PATH)
        .map_err(|e| anyhow::anyhow!("Cannot read {}: {}", CONFIG_PATH, e))?;
    Ok(text)
}
