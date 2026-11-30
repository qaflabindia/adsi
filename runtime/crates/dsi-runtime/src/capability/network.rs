use reqwest::redirect::Policy;
use reqwest::{Client, Url};
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const MAX_FETCH_BYTES: usize = 512 * 1024;
const MAX_REDIRECTS: usize = 3;

#[derive(Debug, Clone)]
pub struct NetPolicy {
    pub allowed_domains: Vec<String>,
    pub allow_loopback_hosts: Vec<String>,
}

impl Default for NetPolicy {
    fn default() -> Self {
        Self {
            allowed_domains: Vec::new(),
            allow_loopback_hosts: Vec::new(),
        }
    }
}

pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_v4(v4),
        IpAddr::V6(v6) => is_forbidden_v6(v6),
    }
}

fn is_forbidden_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_broadcast()
        // CGNAT 100.64.0.0/10
        || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
}

fn is_forbidden_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_forbidden_v4(v4);
    }
    let seg0 = ip.segments()[0];
    ip.is_loopback()
        || ip.is_multicast()
        || ip.is_unspecified()
        // Unique local fc00::/7 or link-local fe80::/10
        || (seg0 & 0xfe00) == 0xfc00
        || (seg0 & 0xffc0) == 0xfe80
}

pub async fn validate_url_against_policy(url: &Url, policy: &NetPolicy) -> Result<(), String> {
    let scheme = url.scheme();
    if scheme != "http" && scheme != "https" {
        return Err(format!("unsupported URL scheme: {scheme}"));
    }
    let host = url
        .host_str()
        .ok_or_else(|| "URL missing host".to_string())?
        .to_ascii_lowercase();

    let domain_allowed = policy.allowed_domains.iter().any(|allowed| {
        let a = allowed.to_ascii_lowercase();
        host == a || host.ends_with(&format!(".{a}"))
    });
    if !domain_allowed {
        return Err(format!("domain '{host}' is not in net.fetch allowlist"));
    }

    if policy.allow_loopback_hosts.iter().any(|h| h.eq_ignore_ascii_case(&host)) {
        return Ok(());
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_forbidden_ip(ip) {
            return Err(format!("SSRF blocked: private/reserved IP {ip}"));
        }
        return Ok(());
    }

    let port = url.port_or_known_default().unwrap_or(443);
    let addrs = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|e| format!("DNS resolution failed for {host}: {e}"))?;
    let mut resolved_any = false;
    for addr in addrs {
        resolved_any = true;
        if is_forbidden_ip(addr.ip()) {
            return Err(format!(
                "SSRF blocked: host {host} resolved to forbidden IP {}",
                addr.ip()
            ));
        }
    }
    if !resolved_any {
        return Err(format!("host {host} resolved to no addresses"));
    }
    Ok(())
}

pub async fn net_fetch(url_str: &str, policy: &NetPolicy) -> Result<Value, String> {
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let mut current = Url::parse(url_str).map_err(|e| format!("invalid URL: {e}"))?;
    for hop in 0..=MAX_REDIRECTS {
        validate_url_against_policy(&current, policy).await?;
        let resp = client
            .get(current.clone())
            .send()
            .await
            .map_err(|e| format!("fetch error: {e}"))?;

        if resp.status().is_redirection() {
            if hop == MAX_REDIRECTS {
                return Err("too many redirects".into());
            }
            let loc = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| "redirect missing Location header".to_string())?;
            current = current
                .join(loc)
                .map_err(|e| format!("invalid redirect URL: {e}"))?;
            continue;
        }

        let status = resp.status().as_u16();
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("body read error: {e}"))?;
        if bytes.len() > MAX_FETCH_BYTES {
            return Err(format!("response exceeds {MAX_FETCH_BYTES}-byte limit"));
        }
        let body = String::from_utf8_lossy(&bytes).to_string();
        return Ok(json!({
            "url": current.to_string(),
            "status": status,
            "bytes": bytes.len(),
            "body": body
        }));
    }

    Err("redirect loop aborted".into())
}
