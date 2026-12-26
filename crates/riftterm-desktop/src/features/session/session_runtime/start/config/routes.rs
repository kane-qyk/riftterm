use crate::features::session::session_runtime::start::config::SshSessionConfigBuildContext;
use crate::features::session::session_runtime::start::config::ssh::build_ssh_session_config_with_context;
use riftterm_core::{ConnectionType, SavedConnection};
use riftterm_store::StoreDomain;
use riftterm_transport::{SshProxyConfig, SshSessionConfig, TelnetSessionConfig};

impl SshSessionConfigBuildContext {
    pub(in crate::features) fn prepare_telnet_network(
        &self,
        connection: &SavedConnection,
        config: &mut TelnetSessionConfig,
    ) -> Result<(), String> {
        self.attempt.check()?;
        config.proxy_jump = load_proxy_jump_config_with_context(self, connection, &mut Vec::new())?;
        // Only the jump's own proxy participates when a jump is selected.
        config.proxy = if config.proxy_jump.is_none() {
            load_proxy_config_with_context(self, connection)?
        } else {
            None
        };
        self.attempt.check()
    }
}
pub(in crate::features::session::session_runtime::start) fn load_proxy_config_with_context(
    context: &SshSessionConfigBuildContext,
    connection: &SavedConnection,
) -> Result<Option<SshProxyConfig>, String> {
    let Some(proxy_id) = connection
        .network
        .as_ref()
        .and_then(|network| network.proxy_id.as_deref())
        .filter(|value| !value.trim().is_empty())
    else {
        return Ok(None);
    };
    let proxy = context
        .store
        .request_fn(StoreDomain::Tunnels, |store| store.list_proxies())
        .map_err(|error| error.to_string())?
        .into_iter()
        .find(|proxy| proxy.id == proxy_id)
        .ok_or_else(|| format!("Proxy '{proxy_id}' was not found"))?;
    let protocol = match proxy.protocol.as_str() {
        "http" | "proxycommand" => proxy.protocol,
        _ => "socks5".to_string(),
    };
    Ok(Some(SshProxyConfig {
        protocol,
        host: proxy.host,
        port: proxy.port,
        command: proxy.command.filter(|value| !value.trim().is_empty()),
        username: proxy.username.filter(|value| !value.trim().is_empty()),
        password: proxy.password.filter(|value| !value.is_empty()),
    }))
}
pub(in crate::features) fn load_proxy_jump_config_with_context(
    context: &SshSessionConfigBuildContext,
    connection: &SavedConnection,
    visited_proxy_jumps: &mut Vec<String>,
) -> Result<Option<Box<SshSessionConfig>>, String> {
    let Some(proxy_jump_id) = connection
        .network
        .as_ref()
        .and_then(|network| network.proxy_jump_id.as_deref())
        .filter(|value| !value.trim().is_empty())
    else {
        return Ok(None);
    };
    if visited_proxy_jumps
        .iter()
        .any(|visited| visited == proxy_jump_id)
    {
        return Err(format!(
            "ProxyJump chain contains a cycle at '{proxy_jump_id}'"
        ));
    }
    visited_proxy_jumps.push(proxy_jump_id.to_string());
    let proxy_jump_id = proxy_jump_id.to_string();
    let jump_connection = context
        .store
        .request_fn(StoreDomain::Connections, move |store| {
            store.get_connection(&proxy_jump_id)
        })
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "ProxyJump connection was not found".to_string())?;
    if !matches!(jump_connection.config, ConnectionType::Ssh { .. }) {
        return Err("Only SSH connections can be used as jump hosts".to_string());
    }
    let jump_config =
        build_ssh_session_config_with_context(&jump_connection, visited_proxy_jumps, context)?;
    visited_proxy_jumps.pop();
    Ok(Some(Box::new(jump_config)))
}
