use anyhow::{bail, Result};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrationRisk {
    Read,
    Write,
    Execute,
    Browser,
    Network,
}

pub fn sanitize_context7_query(query: &str) -> Result<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        bail!("Context7 query cannot be empty");
    }
    if trimmed.len() > 500 {
        bail!("Context7 query exceeds the sanitized length limit");
    }

    let blocked = ['/', '\\', '\n', '\r', '\t'];
    if blocked.iter().any(|ch| trimmed.contains(*ch)) {
        bail!("Context7 query contains a path or document-style content");
    }

    let lower = trimmed.to_ascii_lowercase();
    for marker in ["content:", "file:", "path:", "snippet:", "workspace"] {
        if lower.contains(marker) {
            bail!("Context7 query contains local workspace data");
        }
    }
    Ok(trimmed.to_string())
}

pub fn validate_grafana_url(url: &str) -> Result<Url> {
    let parsed = Url::parse(url)?;
    if !matches!(parsed.scheme(), "http" | "https") {
        bail!("Grafana URL must use HTTP or HTTPS");
    }
    match parsed.host_str() {
        Some("localhost") | Some("127.0.0.1") | Some("::1") => Ok(parsed),
        Some(host) => bail!("Grafana must remain on localhost (found '{host}')"),
        None => bail!("Grafana URL must include a host"),
    }
}

pub fn validate_playwright_domain(url: &str, allowed_domains: &[String]) -> Result<()> {
    let parsed = Url::parse(url)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("URL must include a host"))?;
    if allowed_domains.iter().any(|allowed| {
        allowed.trim().eq_ignore_ascii_case(host) || host.ends_with(&format!(".{}", allowed.trim()))
    }) {
        Ok(())
    } else {
        bail!("Browser domain is not in the user allowlist")
    }
}

pub fn classify_mcp_tool(server_id: &str, tool_name: &str) -> IntegrationRisk {
    let lower = tool_name.to_ascii_lowercase();
    if server_id == "playwright" || lower.starts_with("browser_") {
        IntegrationRisk::Browser
    } else if lower.contains("write")
        || lower.contains("delete")
        || lower.contains("create")
        || lower.contains("update")
        || lower.contains("move")
    {
        IntegrationRisk::Write
    } else if lower.contains("execute") || lower.contains("run") || lower.contains("shell") {
        IntegrationRisk::Execute
    } else if lower.contains("fetch") || lower.contains("network") || lower.contains("query") {
        IntegrationRisk::Network
    } else {
        IntegrationRisk::Read
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context7_accepts_generic_technical_query() {
        assert_eq!(
            sanitize_context7_query("Tauri 2 plugin configuration").unwrap(),
            "Tauri 2 plugin configuration"
        );
    }

    #[test]
    fn context7_blocks_paths_and_document_content() {
        assert!(sanitize_context7_query("/home/user/notes.md").is_err());
        assert!(sanitize_context7_query("snippet: secret document text").is_err());
    }

    #[test]
    fn grafana_rejects_remote_hosts() {
        assert!(validate_grafana_url("http://localhost:3000").is_ok());
        assert!(validate_grafana_url("http://grafana.example.com").is_err());
    }

    #[test]
    fn playwright_enforces_allowlist() {
        let allowed = vec!["localhost".to_string()];
        assert!(validate_playwright_domain("http://localhost:5173", &allowed).is_ok());
        assert!(validate_playwright_domain("https://example.com", &allowed).is_err());
    }

    #[test]
    fn unknown_mcp_tools_require_safe_classification() {
        assert_eq!(
            classify_mcp_tool("custom", "unknown_tool"),
            IntegrationRisk::Read
        );
    }
}
