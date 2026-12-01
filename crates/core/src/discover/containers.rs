//! Docker containers on a server, read with the user's own `ssh` (BatchMode, so it never asks
//! for a password; Nodo stores no credentials) and read-only commands only: `docker ps -a`,
//! `docker stats --no-stream` and `docker service ls` (Swarm, which Dokploy uses; on a node
//! that isn't a Swarm manager it just fails and is ignored). One connection runs the three,
//! each output followed by a marker line with its exit code. The parsers are pure and tested
//! on fixtures; [`fetch`] is the thin runner.
use crate::remote;
use serde_json::Value;
use std::time::Duration;

/// Run by the remote login shell as one `sh -c` script, so it works whatever that shell is.
/// Constant: nothing from the map (names, labels) ever goes into it.
pub const REMOTE: &str = "sh -c 'docker ps -a --no-trunc --format \"{{json .}}\" 2>&1; echo \"@@nodo:ps:$?\"; docker stats --no-stream --format \"{{json .}}\" 2>&1; echo \"@@nodo:stats:$?\"; docker service ls --format \"{{json .}}\" 2>&1; echo \"@@nodo:services:$?\"'"; // i18n-ok: remote command

pub const TIMEOUT: Duration = Duration::from_secs(45);
const CONNECT_TIMEOUT: &str = "ConnectTimeout=10"; // i18n-ok: ssh option

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Running,
    Restarting,
    Paused,
    Exited,
    Created,
    Dead,
    Removing,
    Unknown,
}

impl State {
    pub fn id(self) -> &'static str {
        match self {
            State::Running => "running",
            State::Restarting => "restarting",
            State::Paused => "paused",
            State::Exited => "exited",
            State::Created => "created",
            State::Dead => "dead",
            State::Removing => "removing",
            State::Unknown => "unknown",
        }
    }

    pub fn from_id(s: &str) -> State {
        [State::Running, State::Restarting, State::Paused, State::Exited, State::Created, State::Dead, State::Removing].into_iter().find(|x| x.id() == s.trim().to_lowercase()).unwrap_or(State::Unknown)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Unhealthy,
    Starting,
}

impl Health {
    pub fn id(self) -> &'static str {
        match self {
            Health::Healthy => "healthy",
            Health::Unhealthy => "unhealthy",
            Health::Starting => "starting",
        }
    }
}

/// A port as `docker ps` shows it: `0.0.0.0:8080->80/tcp` (published) or `80/tcp` (exposed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    pub host_ip: Option<String>,
    pub host_port: Option<u16>,
    pub port: u16,
    pub proto: String,
}

impl Port {
    /// Published on an address other machines can reach (not only the server's loopback).
    pub fn reachable(&self) -> bool {
        self.host_port.is_some() && !matches!(self.host_ip.as_deref(), Some("127.0.0.1" | "::1" | "[::1]"))
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Container {
    pub id: String,
    /// As Docker names it (`app-web-1`, `app.1.x7k2…` for a Swarm task).
    pub name: String,
    pub image: String,
    pub state: Option<State>,
    /// Docker's own line: `Up 2 hours (healthy)`, `Exited (137) 3 days ago`.
    pub status: String,
    pub health: Option<Health>,
    /// Seconds since it started (as precise as Docker's wording: "2 hours").
    pub uptime_s: Option<i64>,
    pub exit_code: Option<i32>,
    pub ports: Vec<Port>,
    pub ports_raw: String,
    pub labels: Vec<(String, String)>,
    pub cpu: Option<String>,
    pub mem: Option<String>,
    pub mem_pct: Option<String>,
}

impl Container {
    pub fn state(&self) -> State {
        self.state.unwrap_or(State::Unknown)
    }

    pub fn label_value(&self, k: &str) -> Option<&str> {
        self.labels.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }

    /// What names it across re-creations: the Compose name as is; a Swarm task by service and
    /// slot (`app.1`), since each deploy makes a new task id.
    pub fn key(&self) -> String {
        if let Some(svc) = self.label_value("com.docker.swarm.service.name")
            && let Some(rest) = self.name.strip_prefix(&format!("{svc}."))
            && let Some(slot) = rest.split('.').next().filter(|s| !s.is_empty())
        {
            return format!("{svc}.{slot}");
        }
        self.name.clone()
    }

    pub fn running(&self) -> bool {
        self.state() == State::Running
    }
}

/// A Swarm service from `docker service ls`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SwarmService {
    pub name: String,
    pub mode: String,
    pub image: String,
    pub running: u32,
    pub desired: u32,
    pub ports: Vec<Port>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub containers: Vec<Container>,
    /// Empty when the node isn't a Swarm manager.
    pub services: Vec<SwarmService>,
    pub swarm: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// `ssh` isn't installed.
    NoSsh,
    NoAddress,
    BadTarget(String),
    Timeout,
    /// The key isn't accepted and BatchMode doesn't ask for a password.
    Auth,
    /// Unknown or changed host key: the user must connect once from a terminal.
    HostKey,
    Unreachable(String),
    NoDocker,
    /// The SSH user can't use the Docker socket.
    DockerPermission,
    DaemonDown,
    Ssh(String),
    Docker(String),
}

/// What went wrong, in plain words with what to do about it.
pub fn message(e: &FetchError, user: Option<&str>) -> String {
    let user = user.filter(|u| !u.is_empty()).unwrap_or("$USER"); // i18n-ok: shell variable
    match e {
        FetchError::NoSsh => i18n::t!("core.containers.no_ssh"),
        FetchError::NoAddress => i18n::t!("core.containers.no_address"),
        FetchError::BadTarget(v) => i18n::t!("core.containers.bad_target", value = v.clone()),
        FetchError::Timeout => i18n::t!("core.containers.timeout", secs = TIMEOUT.as_secs()),
        FetchError::Auth => i18n::t!("core.containers.auth"),
        FetchError::HostKey => i18n::t!("core.containers.host_key"),
        FetchError::Unreachable(d) => i18n::t!("core.containers.unreachable", detail = d.clone()),
        FetchError::NoDocker => i18n::t!("core.containers.no_docker"),
        FetchError::DockerPermission => i18n::t!("core.containers.permission", command = format!("sudo usermod -aG docker {user}")),
        FetchError::DaemonDown => i18n::t!("core.containers.daemon_down"),
        FetchError::Ssh(d) => i18n::t!("core.containers.ssh_failed", detail = d.clone()),
        FetchError::Docker(d) => i18n::t!("core.containers.docker_failed", detail = d.clone()),
    }
}

/// `ssh` failed before the remote script ran (no marker in its output).
pub fn classify_ssh(stderr: &str) -> FetchError {
    let e = stderr.to_lowercase();
    let last = stderr.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or_default().to_string();
    if e.contains("host key verification failed") || e.contains("remote host identification has changed") || e.contains("no matching host key") {
        FetchError::HostKey
    } else if e.contains("permission denied (") || e.contains("too many authentication failures") || e.contains("no supported authentication methods") {
        FetchError::Auth
    } else if ["could not resolve hostname", "connection timed out", "connection refused", "no route to host", "network is unreachable", "operation timed out", "connection closed by", "name or service not known"].iter().any(|k| e.contains(k)) {
        FetchError::Unreachable(last)
    } else {
        FetchError::Ssh(last)
    }
}

/// `docker ps` ran but failed (its output, `2>&1`, holds the reason).
pub fn classify_docker(out: &str, code: i32) -> FetchError {
    let e = out.to_lowercase();
    if code == 127 || e.contains("command not found") || e.contains("docker: not found") {
        FetchError::NoDocker
    } else if e.contains("permission denied") && e.contains("docker") {
        FetchError::DockerPermission
    } else if e.contains("cannot connect to the docker daemon") || e.contains("is the docker daemon running") {
        FetchError::DaemonDown
    } else {
        FetchError::Docker(out.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or_default().to_string())
    }
}

/// The remote script's output split at its markers: (name, output, exit code).
pub fn sections(stdout: &str) -> Vec<(String, String, i32)> {
    let mut out = Vec::new();
    let mut buf = String::new();
    for l in stdout.lines() {
        if let Some(m) = l.trim().strip_prefix("@@nodo:")
            && let Some((name, code)) = m.rsplit_once(':')
        {
            out.push((name.to_string(), std::mem::take(&mut buf), code.trim().parse().unwrap_or(-1)));
            continue;
        }
        buf.push_str(l);
        buf.push('\n');
    }
    out
}

/// Parse everything the script printed. `Err` when `docker ps` itself failed (or never ran).
pub fn parse_output(stdout: &str, stderr: &str) -> Result<Snapshot, FetchError> {
    let secs = sections(stdout);
    let get = |n: &str| secs.iter().find(|(name, _, _)| name == n);
    let Some((_, ps, code)) = get("ps") else { return Err(classify_ssh(stderr)) };
    if *code != 0 {
        return Err(classify_docker(ps, *code));
    }
    let mut snap = Snapshot { containers: parse_ps(ps), ..Default::default() };
    if let Some((_, stats, 0)) = get("stats") {
        apply_stats(&mut snap.containers, stats);
    }
    if let Some((_, svc, 0)) = get("services") {
        snap.services = parse_services(svc);
        snap.swarm = true;
    }
    Ok(snap)
}

fn json_lines(s: &str) -> impl Iterator<Item = serde_json::Map<String, Value>> + '_ {
    s.lines().map(str::trim).filter(|l| l.starts_with('{')).filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter_map(|v| v.as_object().cloned())
}

fn text(o: &serde_json::Map<String, Value>, k: &str) -> String {
    o.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

/// `docker ps -a --format '{{json .}}'`, one object per line.
pub fn parse_ps(s: &str) -> Vec<Container> {
    json_lines(s)
        .filter_map(|o| {
            let name = text(&o, "Names").split(',').next().unwrap_or_default().trim_start_matches('/').to_string();
            if name.is_empty() {
                return None;
            }
            let status = text(&o, "Status");
            let st = parse_status(&status);
            // older Docker has no State field: it's the first word of Status
            let state = match text(&o, "State") {
                s if !s.is_empty() => Some(State::from_id(&s)),
                _ => st.state,
            };
            let ports_raw = text(&o, "Ports");
            Some(Container { id: text(&o, "ID"), name, image: text(&o, "Image"), state, health: st.health, uptime_s: if state == Some(State::Running) || state == Some(State::Paused) { st.uptime_s } else { None }, exit_code: st.exit_code, ports: parse_ports(&ports_raw), ports_raw, labels: parse_labels(&text(&o, "Labels")), status, ..Default::default() })
        })
        .collect()
}

#[derive(Debug, Default, PartialEq)]
pub struct StatusLine {
    pub state: Option<State>,
    pub health: Option<Health>,
    pub uptime_s: Option<i64>,
    pub exit_code: Option<i32>,
}

/// `Up 2 hours (healthy)`, `Up 5 seconds (health: starting)`, `Exited (137) 3 days ago`,
/// `Restarting (1) 10 seconds ago`, `Up 3 minutes (Paused)`, `Created`.
pub fn parse_status(s: &str) -> StatusLine {
    let mut r = StatusLine::default();
    let lower = s.to_lowercase();
    r.health = if lower.contains("(unhealthy)") {
        Some(Health::Unhealthy)
    } else if lower.contains("(healthy)") {
        Some(Health::Healthy)
    } else if lower.contains("health: starting") {
        Some(Health::Starting)
    } else {
        None
    };
    let code = || s.split_once('(').and_then(|(_, r)| r.split_once(')')).and_then(|(c, _)| c.trim().parse().ok());
    if let Some(rest) = lower.strip_prefix("up ") {
        r.state = Some(if lower.contains("(paused)") { State::Paused } else { State::Running });
        r.uptime_s = duration(rest.split('(').next().unwrap_or_default());
    } else if lower.starts_with("exited") {
        r.state = Some(State::Exited);
        r.exit_code = code();
    } else if lower.starts_with("restarting") {
        r.state = Some(State::Restarting);
        r.exit_code = code();
    } else if lower.starts_with("created") {
        r.state = Some(State::Created);
    } else if lower.starts_with("dead") {
        r.state = Some(State::Dead);
    } else if lower.starts_with("removal") {
        r.state = Some(State::Removing);
    }
    r
}

/// Docker's human durations (`units.HumanDuration`) in seconds.
pub fn duration(s: &str) -> Option<i64> {
    let s = s.trim().trim_end_matches(" ago").trim().to_lowercase();
    match s.as_str() {
        "less than a second" => return Some(0),
        "about a minute" => return Some(60),
        "about an hour" => return Some(3600),
        _ => {}
    }
    let (n, unit) = s.split_once(' ')?;
    let n: i64 = n.parse().ok()?;
    let mult = match unit.trim_end_matches('s') {
        "second" => 1,
        "minute" => 60,
        "hour" => 3600,
        "day" => 86_400,
        "week" => 7 * 86_400,
        "month" => 30 * 86_400,
        "year" => 365 * 86_400,
        _ => return None,
    };
    Some(n * mult)
}

/// `0.0.0.0:8080->80/tcp, :::8080->80/tcp, 127.0.0.1:5432->5432/tcp, 9000/tcp`; ranges
/// (`8000-8002->8000-8002/tcp`) are expanded (up to 16 ports). IPv4 and IPv6 bindings of the same
/// port count once.
pub fn parse_ports(s: &str) -> Vec<Port> {
    let mut out: Vec<Port> = Vec::new();
    for p in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (host, inner) = match p.split_once("->") {
            Some((h, i)) => (Some(h), i),
            None => (None, p),
        };
        let (inner, proto) = inner.split_once('/').unwrap_or((inner, "tcp"));
        let Some(inner) = range(inner) else { continue };
        let (host_ip, hosts) = match host.and_then(|h| h.rsplit_once(':')) {
            Some((ip, ports)) => (Some(ip.trim_matches(['[', ']']).to_string()).filter(|ip| !ip.is_empty() && ip != "0.0.0.0" && ip != "::"), range(ports)),
            None => (None, None),
        };
        for (k, port) in inner.iter().enumerate() {
            let host_port = hosts.as_ref().and_then(|h| h.get(k).or(h.first()).copied());
            let x = Port { host_ip: host_ip.clone(), host_port, port: *port, proto: proto.to_string() };
            if !out.iter().any(|o| o.host_port == x.host_port && o.port == x.port && o.proto == x.proto && (o.host_ip.is_none() || o.host_ip == x.host_ip)) {
                out.push(x);
            }
        }
    }
    out
}

fn range(s: &str) -> Option<Vec<u16>> {
    match s.split_once('-') {
        Some((a, b)) => {
            let (a, b): (u16, u16) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
            (a <= b).then(|| (a..=b).take(16).collect())
        }
        None => Some(vec![s.trim().parse().ok()?]),
    }
}

/// `k=v,k=v`: a value may hold commas (`Host(\`a.com\`,\`b.com\`)`), so a piece that doesn't
/// start a new `key=` belongs to the value before it.
pub fn parse_labels(s: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for piece in s.split(',') {
        let starts_key = piece.split_once('=').is_some_and(|(k, _)| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c)));
        match (starts_key, out.last_mut()) {
            (false, Some(last)) => {
                last.1.push(',');
                last.1.push_str(piece);
            }
            (true, _) => {
                let (k, v) = piece.split_once('=').unwrap_or((piece, ""));
                out.push((k.to_string(), v.to_string()));
            }
            (false, None) => {}
        }
    }
    out
}

/// Hosts a container answers on through Traefik (`traefik.http.routers.<r>.rule=Host(…)`), with
/// whether that router serves TLS.
pub fn traefik_hosts(labels: &[(String, String)]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for (k, v) in labels {
        let Some(router) = k.strip_prefix("traefik.http.routers.").and_then(|r| r.strip_suffix(".rule")) else { continue };
        let get = |suffix: &str| labels.iter().find(|(a, _)| *a == format!("traefik.http.routers.{router}.{suffix}")).map(|(_, b)| b.as_str());
        let tls = get("tls") == Some("true") || get("tls.certresolver").is_some() || get("entrypoints").is_some_and(|e| e.split(',').any(|x| matches!(x.trim(), "websecure" | "https")));
        for h in rule_hosts(v) {
            match out.iter_mut().find(|(x, _)| *x == h) {
                Some(e) => e.1 |= tls,
                None => out.push((h, tls)),
            }
        }
    }
    out
}

/// The names inside every `Host(…)` of a Traefik rule.
pub fn rule_hosts(rule: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = rule;
    while let Some(i) = rest.find("Host(") {
        // not HostRegexp( / HostSNI( / HostHeader(: those match "Host" then another letter
        let after = &rest[i + 5..];
        let Some(end) = after.find(')') else { break };
        for h in after[..end].split(',').map(|h| h.trim().trim_matches(['`', '"', '\'']).to_lowercase()) {
            if h.contains('.') && remote::valid_host(&h) && !out.contains(&h) {
                out.push(h);
            }
        }
        rest = &after[end..];
    }
    out
}

/// `docker stats --no-stream --format '{{json .}}'` into the containers it names.
pub fn apply_stats(cs: &mut [Container], s: &str) {
    for o in json_lines(s) {
        let (name, id) = (text(&o, "Name"), text(&o, "ID"));
        let Some(c) = cs.iter_mut().find(|c| (!name.is_empty() && c.name == name) || (!id.is_empty() && c.id.starts_with(&id))) else { continue };
        let keep = |v: String| Some(v).filter(|v| !v.is_empty() && v != "--");
        c.cpu = keep(text(&o, "CPUPerc"));
        c.mem = keep(text(&o, "MemUsage"));
        c.mem_pct = keep(text(&o, "MemPerc"));
    }
}

/// `docker service ls --format '{{json .}}'`.
pub fn parse_services(s: &str) -> Vec<SwarmService> {
    json_lines(s)
        .map(|o| {
            let replicas = text(&o, "Replicas");
            let (running, desired) = replicas.split_whitespace().next().and_then(|r| r.split_once('/')).map(|(a, b)| (a.parse().unwrap_or(0), b.parse().unwrap_or(0))).unwrap_or((0, 0));
            let ports = text(&o, "Ports").split(',').map(|p| p.trim().trim_start_matches('*')).collect::<Vec<_>>().join(",");
            SwarmService { name: text(&o, "Name"), mode: text(&o, "Mode"), image: text(&o, "Image"), running, desired, ports: parse_ports(&ports) }
        })
        .filter(|s| !s.name.is_empty())
        .collect()
}

/// `ssh` and its arguments: no prompts, a connect timeout, the constant read-only script.
pub fn ssh_args(user: Option<&str>, host: &str) -> Result<Vec<String>, FetchError> {
    let (_, dest) = remote::ssh_argv(user, host).map_err(|e| match e {
        remote::SshError::NoAddress => FetchError::NoAddress,
        remote::SshError::BadUser(v) | remote::SshError::BadHost(v) => FetchError::BadTarget(v),
    })?;
    let mut a: Vec<String> = ["-o", "BatchMode=yes", "-o", CONNECT_TIMEOUT].iter().map(|s| s.to_string()).collect(); // i18n-ok: ssh options
    a.extend(dest);
    a.push(REMOTE.to_string());
    Ok(a)
}

/// Read a server's containers. Blocking (up to [`TIMEOUT`]).
pub fn fetch(user: Option<&str>, host: &str) -> Result<Snapshot, FetchError> {
    let args = ssh_args(user, host)?;
    let ssh = crate::cmd::find("ssh", &["/usr/bin/ssh", "C:\\Windows\\System32\\OpenSSH\\ssh.exe"]).ok_or(FetchError::NoSsh)?;
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    match crate::cmd::run(&ssh, &argv, TIMEOUT) {
        Ok(o) => parse_output(&o.stdout, &o.stderr),
        Err(crate::cmd::CmdError::Timeout) => Err(FetchError::Timeout),
        Err(crate::cmd::CmdError::NotFound) => Err(FetchError::NoSsh),
        Err(crate::cmd::CmdError::Failed(e)) => Err(FetchError::Ssh(e)),
    }
}

/// The terminal command for *View logs*: `ssh -t user@host docker logs -f --tail 200 <name>`.
/// The name goes to the remote shell, so only Docker's own name characters pass.
pub fn logs_argv(user: Option<&str>, host: &str, name: &str) -> Result<(String, Vec<String>), FetchError> {
    if !valid_name(name) {
        return Err(FetchError::BadTarget(name.to_string()));
    }
    let (program, dest) = remote::ssh_argv(user, host).map_err(|e| match e {
        remote::SshError::NoAddress => FetchError::NoAddress,
        remote::SshError::BadUser(v) | remote::SshError::BadHost(v) => FetchError::BadTarget(v),
    })?;
    let mut args = vec!["-t".to_string()];
    args.extend(dest);
    args.extend(["docker", "logs", "-f", "--tail", "200"].iter().map(|s| s.to_string())); // i18n-ok: remote command
    args.push(name.to_string());
    Ok((program, args))
}

/// Docker's container name rule: `[a-zA-Z0-9][a-zA-Z0-9_.-]*`.
pub fn valid_name(n: &str) -> bool {
    n.len() <= 255 && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) && n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// `docker ps -a --no-trunc --format '{{json .}}'` from a Dokploy server: a Compose app with
    /// Traefik labels, a Swarm task, one restarting, one unhealthy, one exited, plus a warning.
    pub const PS: &str = r#"WARNING: Error loading config file: /home/deploy/.docker/config.json: permission denied
{"Command":"\"/entrypoint.sh traefik\"","CreatedAt":"2026-11-01 10:00:00 +0000 UTC","ID":"aaa111aaa111aaa111aaa111aaa111aaa111aaa111aaa111aaa111aaa111aaaa","Image":"traefik:v3.1","Labels":"com.docker.compose.project=dokploy,com.docker.compose.service=traefik","LocalVolumes":"0","Mounts":"/etc/dokploy/traefik","Names":"dokploy-traefik","Networks":"dokploy-network","Ports":"0.0.0.0:80->80/tcp, :::80->80/tcp, 0.0.0.0:443->443/tcp, :::443->443/tcp","RunningFor":"4 weeks ago","Size":"0B","State":"running","Status":"Up 2 weeks"}
{"Command":"\"docker-entrypoint.sh node server.js\"","CreatedAt":"2026-11-29 09:00:00 +0000 UTC","ID":"bbb222bbb222bbb222bbb222bbb222bbb222bbb222bbb222bbb222bbb222bbbb","Image":"ghcr.io/acme/shop:1.4","Labels":"com.docker.compose.project=shop,com.docker.compose.service=web,traefik.enable=true,traefik.http.routers.shop.rule=Host(`shop.example.com`) || Host(`www.example.com`,`api.example.com`),traefik.http.routers.shop.entrypoints=websecure,traefik.http.routers.shop.tls.certresolver=letsencrypt,traefik.http.routers.shop-plain.rule=Host(`shop.example.com`),traefik.http.routers.shop-plain.entrypoints=web","LocalVolumes":"1","Mounts":"shop_data","Names":"shop-web-1","Networks":"dokploy-network","Ports":"127.0.0.1:9229->9229/tcp, 0.0.0.0:3000->3000/tcp, :::3000->3000/tcp","RunningFor":"25 hours ago","Size":"0B","State":"running","Status":"Up 3 minutes (healthy)"}
{"Command":"\"docker-entrypoint.sh postgres\"","CreatedAt":"2026-11-29 09:00:00 +0000 UTC","ID":"ccc333ccc333ccc333ccc333ccc333ccc333ccc333ccc333ccc333ccc333cccc","Image":"postgres:16","Labels":"com.docker.compose.project=shop,com.docker.compose.service=db","LocalVolumes":"1","Mounts":"shop_pg","Names":"shop-db-1","Networks":"dokploy-network","Ports":"5432/tcp","RunningFor":"25 hours ago","Size":"0B","State":"restarting","Status":"Restarting (1) 12 seconds ago"}
{"Command":"\"/app/worker\"","CreatedAt":"2026-11-29 09:00:00 +0000 UTC","ID":"ddd444ddd444ddd444ddd444ddd444ddd444ddd444ddd444ddd444ddd444dddd","Image":"acme/worker:latest","Labels":"com.docker.swarm.node.id=n0de,com.docker.swarm.service.id=s3rv,com.docker.swarm.service.name=blog-app,com.docker.swarm.task=,com.docker.swarm.task.id=x7k2q9,com.docker.swarm.task.name=blog-app.1.x7k2q9","LocalVolumes":"0","Mounts":"","Names":"blog-app.1.x7k2q9","Networks":"dokploy-network,ingress","Ports":"","RunningFor":"2 days ago","Size":"0B","State":"running","Status":"Up 2 days (unhealthy)"}
{"Command":"\"/bin/sh -c 'backup.sh'\"","CreatedAt":"2026-11-20 03:00:00 +0000 UTC","ID":"eee555eee555eee555eee555eee555eee555eee555eee555eee555eee555eeee","Image":"alpine:3.20","Labels":"","LocalVolumes":"0","Mounts":"","Names":"nightly-backup","Networks":"bridge","Ports":"","RunningFor":"10 days ago","Size":"0B","State":"exited","Status":"Exited (137) 3 days ago"}
"#;

    pub const STATS: &str = r#"{"BlockIO":"0B / 0B","CPUPerc":"0.35%","Container":"bbb222bbb222","ID":"bbb222bbb222","MemPerc":"6.10%","MemUsage":"120.5MiB / 1.922GiB","Name":"shop-web-1","NetIO":"1.2MB / 3.4MB","PIDs":"11"}
{"BlockIO":"--","CPUPerc":"--","Container":"ccc333ccc333","ID":"ccc333ccc333","MemPerc":"--","MemUsage":"-- / --","Name":"shop-db-1","NetIO":"--","PIDs":"0"}
{"BlockIO":"0B / 0B","CPUPerc":"12.04%","Container":"ddd444ddd444","ID":"ddd444ddd444","MemPerc":"2.00%","MemUsage":"40MiB / 1.922GiB","Name":"blog-app.1.x7k2q9","NetIO":"0B / 0B","PIDs":"3"}
"#;

    pub const SERVICES: &str = r#"{"ID":"s3rv","Image":"acme/worker:latest","Mode":"replicated","Name":"blog-app","Ports":"*:8080->80/tcp","Replicas":"1/1"}
{"ID":"s4rv","Image":"acme/api:2","Mode":"replicated","Name":"api","Ports":"","Replicas":"0/2 (max 1 per node)"}
"#;

    pub fn output() -> String {
        format!("{PS}@@nodo:ps:0\n{STATS}@@nodo:stats:0\n{SERVICES}@@nodo:services:0\n")
    }

    #[test]
    fn ps_states_health_ports() {
        let cs = parse_ps(PS);
        assert_eq!(cs.len(), 5, "the warning line is skipped");
        let by = |n: &str| cs.iter().find(|c| c.name == n).unwrap();
        let t = by("dokploy-traefik");
        assert_eq!((t.state(), t.health, t.uptime_s), (State::Running, None, Some(14 * 86_400)));
        assert_eq!(t.ports.iter().map(|p| p.host_port.unwrap()).collect::<Vec<_>>(), vec![80, 443], "IPv4 and IPv6 bindings count once");
        let web = by("shop-web-1");
        assert_eq!((web.health, web.uptime_s), (Some(Health::Healthy), Some(180)));
        assert!(!web.ports[0].reachable(), "the debugger is on the server's loopback only");
        assert!(web.ports[1].reachable() && web.ports[1].host_port == Some(3000));
        assert_eq!(web.label_value("com.docker.compose.project"), Some("shop"));
        let db = by("shop-db-1");
        assert_eq!((db.state(), db.exit_code, db.uptime_s), (State::Restarting, Some(1), None));
        assert_eq!(db.ports, vec![Port { host_ip: None, host_port: None, port: 5432, proto: "tcp".into() }]);
        let task = by("blog-app.1.x7k2q9");
        assert_eq!((task.health, task.key()), (Some(Health::Unhealthy), "blog-app.1".to_string()), "a Swarm task is known by service and slot");
        let bk = by("nightly-backup");
        assert_eq!((bk.state(), bk.exit_code, bk.uptime_s, bk.key()), (State::Exited, Some(137), None, "nightly-backup".to_string()));
    }

    #[test]
    fn status_lines() {
        assert_eq!(parse_status("Up 5 seconds (health: starting)"), StatusLine { state: Some(State::Running), health: Some(Health::Starting), uptime_s: Some(5), exit_code: None });
        assert_eq!(parse_status("Up About an hour (Paused)").state, Some(State::Paused));
        assert_eq!(parse_status("Up Less than a second").uptime_s, Some(0));
        assert_eq!(parse_status("Up About a minute").uptime_s, Some(60));
        assert_eq!(parse_status("Up 1 second").uptime_s, Some(1));
        assert_eq!(parse_status("Created").state, Some(State::Created));
        assert_eq!(parse_status("Dead").state, Some(State::Dead));
        assert_eq!(duration("3 months"), Some(90 * 86_400));
        assert_eq!(duration("soon"), None);
        // no State field (old Docker): taken from the status line
        let old = parse_ps(r#"{"ID":"f","Image":"x","Names":"old","Ports":"","Labels":"","Status":"Exited (0) 2 hours ago"}"#);
        assert_eq!(old[0].state(), State::Exited);
    }

    #[test]
    fn labels_and_traefik() {
        let cs = parse_ps(PS);
        let web = cs.iter().find(|c| c.name == "shop-web-1").unwrap();
        let rule = web.label_value("traefik.http.routers.shop.rule").unwrap();
        assert_eq!(rule, "Host(`shop.example.com`) || Host(`www.example.com`,`api.example.com`)", "commas inside a value stay in it");
        assert_eq!(traefik_hosts(&web.labels), vec![("shop.example.com".to_string(), true), ("www.example.com".to_string(), true), ("api.example.com".to_string(), true)]);
        assert_eq!(rule_hosts("HostRegexp(`{sub:.+}.x.com`) && PathPrefix(`/a`)"), Vec::<String>::new());
        assert_eq!(rule_hosts("Host(\"a.b.c\") || Host(`$(reboot).x`)"), vec!["a.b.c".to_string()], "only valid host names");
        let plain = parse_labels("traefik.http.routers.r.rule=Host(`plain.example.org`)");
        assert_eq!(traefik_hosts(&plain), vec![("plain.example.org".to_string(), false)]);
        assert_eq!(parse_labels(""), vec![]);
        assert_eq!(parse_labels("a=1,b="), vec![("a".to_string(), "1".to_string()), ("b".to_string(), String::new())]);
    }

    #[test]
    fn ranges_and_odd_ports() {
        let p = parse_ports("0.0.0.0:8000-8002->8000-8002/tcp, [::1]:7000->7000/udp, garbage");
        assert_eq!(p.iter().map(|x| x.host_port.unwrap()).collect::<Vec<_>>(), vec![8000, 8001, 8002, 7000]);
        assert!(!p[3].reachable() && p[3].proto == "udp");
    }

    #[test]
    fn whole_output_stats_and_swarm() {
        let s = parse_output(&output(), "").unwrap();
        assert!(s.swarm);
        assert_eq!(s.services.len(), 2);
        assert_eq!((s.services[0].running, s.services[0].desired, s.services[0].ports[0].host_port), (1, 1, Some(8080)));
        assert_eq!((s.services[1].running, s.services[1].desired), (0, 2));
        let web = s.containers.iter().find(|c| c.name == "shop-web-1").unwrap();
        assert_eq!((web.cpu.as_deref(), web.mem.as_deref(), web.mem_pct.as_deref()), (Some("0.35%"), Some("120.5MiB / 1.922GiB"), Some("6.10%")));
        let db = s.containers.iter().find(|c| c.name == "shop-db-1").unwrap();
        assert_eq!(db.cpu, None, "`--` is no reading");
        // not a Swarm manager: services fail, everything else stands
        let no_swarm = format!("{PS}@@nodo:ps:0\n{STATS}@@nodo:stats:0\nError response from daemon: This node is not a swarm manager.\n@@nodo:services:1\n");
        let s = parse_output(&no_swarm, "").unwrap();
        assert!(!s.swarm && s.services.is_empty() && s.containers.len() == 5);
        // no containers at all
        assert_eq!(parse_output("@@nodo:ps:0\n@@nodo:stats:0\n@@nodo:services:1\n", "").unwrap().containers, vec![]);
    }

    #[test]
    fn failures_explained() {
        let denied = "permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock: Get \"http://%2Fvar%2Frun%2Fdocker.sock/v1.47/containers/json\": dial unix /var/run/docker.sock: connect: permission denied\n@@nodo:ps:1\n";
        assert_eq!(parse_output(denied, ""), Err(FetchError::DockerPermission));
        assert!(message(&FetchError::DockerPermission, Some("deploy")).contains("sudo usermod -aG docker deploy"));
        assert_eq!(parse_output("sh: 1: docker: not found\n@@nodo:ps:127\n", ""), Err(FetchError::NoDocker));
        assert_eq!(parse_output("Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?\n@@nodo:ps:1\n", ""), Err(FetchError::DaemonDown));
        assert_eq!(parse_output("", "deploy@kvm8: Permission denied (publickey,password).\n"), Err(FetchError::Auth));
        assert_eq!(parse_output("", "Host key verification failed.\n"), Err(FetchError::HostKey));
        assert!(matches!(parse_output("", "ssh: Could not resolve hostname kvm9: nodename nor servname provided\n"), Err(FetchError::Unreachable(_))));
        assert!(matches!(parse_output("", "kex_exchange_identification: read: Connection reset by peer\n"), Err(FetchError::Ssh(_))));
    }

    #[test]
    fn argv_is_constant_and_checked() {
        let a = ssh_args(Some("deploy"), "kvm8.tail1234.ts.net").unwrap();
        assert_eq!(a[..5], ["-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "deploy@kvm8.tail1234.ts.net"]);
        assert_eq!(a[5], REMOTE);
        assert_eq!(a.len(), 6);
        assert!(!REMOTE.contains("rm ") && !REMOTE.contains("restart") && !REMOTE.contains("stop") && !REMOTE.contains("exec"), "read-only commands only");
        assert_eq!(ssh_args(Some("-oProxyCommand=x"), "h"), Err(FetchError::BadTarget("-oProxyCommand=x".into())));
        assert_eq!(ssh_args(None, "$(id)"), Err(FetchError::BadTarget("$(id)".into())));
        let (p, l) = logs_argv(Some("deploy"), "10.0.0.5", "shop-web-1").unwrap();
        assert_eq!(p, "ssh");
        assert_eq!(l, ["-t", "deploy@10.0.0.5", "docker", "logs", "-f", "--tail", "200", "shop-web-1"]);
        assert_eq!(logs_argv(None, "h", "x; reboot"), Err(FetchError::BadTarget("x; reboot".into())));
        assert_eq!(logs_argv(None, "h", "-f"), Err(FetchError::BadTarget("-f".into())));
        assert!(valid_name("blog-app.1.x7k2q9") && !valid_name("") && !valid_name("a b") && !valid_name("$(x)"));
    }
}
