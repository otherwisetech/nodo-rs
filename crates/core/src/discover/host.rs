//! *Discover services* on a server: what it runs, read with the user's own `ssh` (BatchMode,
//! so it never asks for a password) and read-only commands only: `hostname`,
//! `/etc/os-release`, `ss -ltnp` (listening TCP sockets; the process names need root and are
//! simply missing otherwise), `systemctl list-units --state=running`, `docker ps -a` and
//! `docker service ls`. One connection runs them all, each output followed by a marker line with
//! its exit code (as in [`super::containers`]). Only `ssh` failing is an error: a server without
//! Docker or systemd still lists its ports. The parsers are pure and tested on fixtures; [`fetch`]
//! is the thin runner.
use super::containers::{self as dc, FetchError, Snapshot};
use std::time::Duration;

/// Run by the remote login shell as one `sh -c` script. Constant: nothing from the map goes
/// into it.
pub const REMOTE: &str = "sh -c 'hostname 2>&1; echo \"@@nodo:hostname:$?\"; cat /etc/os-release 2>&1; echo \"@@nodo:os:$?\"; ss -ltnp 2>&1; echo \"@@nodo:ss:$?\"; systemctl list-units --type=service --state=running --no-legend --no-pager --plain 2>&1; echo \"@@nodo:units:$?\"; docker ps -a --no-trunc --format \"{{json .}}\" 2>&1; echo \"@@nodo:ps:$?\"; docker service ls --format \"{{json .}}\" 2>&1; echo \"@@nodo:services:$?\"'"; // i18n-ok: remote command

pub const TIMEOUT: Duration = dc::TIMEOUT;
const CONNECT_TIMEOUT: &str = "ConnectTimeout=10"; // i18n-ok: ssh option

/// A listening TCP socket from `ss -ltn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listener {
    /// As `ss` prints it, without brackets or `%iface`: `0.0.0.0`, `::`, `*`, `127.0.0.1`.
    pub addr: String,
    pub port: u16,
    /// The first process holding it (`sshd`, `docker-proxy`); only known when `ss` runs as root.
    pub process: Option<String>,
}

impl Listener {
    /// Bound to the loopback only: other machines can't reach it.
    pub fn loopback(&self) -> bool {
        let a = self.addr.as_str();
        a == "::1" || a == "localhost" || a.starts_with("127.")
    }
}

/// A running systemd service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// Without `.service`: `docker`, `fail2ban`, `getty@tty1`.
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Inventory {
    pub hostname: Option<String>,
    /// `PRETTY_NAME` of `/etc/os-release`.
    pub os: Option<String>,
    pub listeners: Vec<Listener>,
    /// `ss` ran (it is missing on some minimal images).
    pub ss_ok: bool,
    pub units: Vec<Unit>,
    /// `Err(NoDocker | DockerPermission | DaemonDown | Docker(_))` when it couldn't be read.
    pub docker: Option<Result<Snapshot, FetchError>>,
}

impl Inventory {
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.docker.as_ref().and_then(|r| r.as_ref().ok())
    }

    pub fn docker_error(&self) -> Option<&FetchError> {
        self.docker.as_ref().and_then(|r| r.as_ref().err())
    }
}

/// Parse everything the script printed. `Err` only when `ssh` itself failed.
pub fn parse_output(stdout: &str, stderr: &str) -> Result<Inventory, FetchError> {
    let secs = dc::sections(stdout);
    if secs.is_empty() {
        return Err(dc::classify_ssh(stderr));
    }
    let get = |n: &str| secs.iter().find(|(name, _, _)| name == n).map(|(_, out, code)| (out.as_str(), *code));
    let mut inv = Inventory::default();
    if let Some((out, 0)) = get("hostname") {
        inv.hostname = out.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string);
    }
    if let Some((out, 0)) = get("os") {
        inv.os = parse_os_release(out);
    }
    if let Some((out, 0)) = get("ss") {
        inv.listeners = parse_ss(out);
        inv.ss_ok = true;
    }
    if let Some((out, 0)) = get("units") {
        inv.units = parse_units(out);
    }
    if let Some((ps, code)) = get("ps") {
        inv.docker = Some(if code == 0 {
            let mut snap = Snapshot { containers: dc::parse_ps(ps), ..Default::default() };
            if let Some((svc, 0)) = get("services") {
                snap.services = dc::parse_services(svc);
                snap.swarm = true;
            }
            Ok(snap)
        } else {
            Err(dc::classify_docker(ps, code))
        });
    }
    Ok(inv)
}

/// `PRETTY_NAME="Ubuntu 24.04.5 LTS"` → `Ubuntu 24.04.5 LTS` (else `NAME` + `VERSION_ID`).
pub fn parse_os_release(s: &str) -> Option<String> {
    let get = |k: &str| s.lines().filter_map(|l| l.trim().strip_prefix(k)?.strip_prefix('=')).map(|v| v.trim().trim_matches(['"', '\'']).to_string()).find(|v| !v.is_empty());
    get("PRETTY_NAME").or_else(|| match (get("NAME"), get("VERSION_ID")) {
        (Some(n), Some(v)) => Some(format!("{n} {v}")),
        (n, _) => n,
    })
}

/// `ss -ltnp` (with or without its header, with or without `-p`'s `users:(…)`).
pub fn parse_ss(s: &str) -> Vec<Listener> {
    let mut out: Vec<Listener> = Vec::new();
    for l in s.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        // State Recv-Q Send-Q Local Peer [Process]
        if f.len() < 5 || f[0] != "LISTEN" {
            continue;
        }
        let Some((addr, port)) = f[3].rsplit_once(':') else { continue };
        let Ok(port) = port.parse::<u16>() else { continue };
        let addr = addr.trim_matches(['[', ']']);
        let addr = addr.split('%').next().unwrap_or(addr).to_string();
        let process = f[5..].iter().find_map(|p| p.split_once("((\"")).and_then(|(_, r)| r.split('"').next()).filter(|p| !p.is_empty()).map(str::to_string);
        let x = Listener { addr, port, process };
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// `systemctl list-units --type=service --state=running --no-legend --plain`:
/// `docker.service loaded active running Docker Application Container Engine`.
pub fn parse_units(s: &str) -> Vec<Unit> {
    s.lines()
        .filter_map(|l| {
            let l = l.trim().trim_start_matches(['●', '*']).trim();
            let mut it = l.split_whitespace();
            let unit = it.next()?.strip_suffix(".service")?;
            let state: Vec<&str> = it.by_ref().take(3).collect();
            if state.len() < 3 || state[2] != "running" {
                return None;
            }
            Some(Unit { name: unit.to_string(), description: it.collect::<Vec<_>>().join(" ") })
        })
        .collect()
}

/// `ssh` and its arguments: no prompts, a connect timeout, the constant read-only script.
pub fn ssh_args(user: Option<&str>, host: &str) -> Result<Vec<String>, FetchError> {
    let (_, dest) = crate::remote::ssh_argv(user, host).map_err(|e| match e {
        crate::remote::SshError::NoAddress => FetchError::NoAddress,
        crate::remote::SshError::BadUser(v) | crate::remote::SshError::BadHost(v) => FetchError::BadTarget(v),
    })?;
    let mut a: Vec<String> = ["-o", "BatchMode=yes", "-o", CONNECT_TIMEOUT].iter().map(|s| s.to_string()).collect(); // i18n-ok: ssh options
    a.extend(dest);
    a.push(REMOTE.to_string());
    Ok(a)
}

/// Read what a server runs. Blocking (up to [`TIMEOUT`]).
pub fn fetch(user: Option<&str>, host: &str) -> Result<Inventory, FetchError> {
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// `ss -ltnp` as root on a small Docker host (synthetic addresses and pids).
    pub const SS: &str = r#"State  Recv-Q Send-Q Local Address:Port  Peer Address:PortProcess
LISTEN 0      4096   127.0.0.53%lo:53         0.0.0.0:*    users:(("systemd-resolve",pid=500,fd=15))
LISTEN 0      4096         0.0.0.0:443        0.0.0.0:*    users:(("docker-proxy",pid=900,fd=8))
LISTEN 0      4096         0.0.0.0:22         0.0.0.0:*    users:(("sshd",pid=700,fd=3),("systemd",pid=1,fd=198))
LISTEN 0      4096         0.0.0.0:80         0.0.0.0:*    users:(("docker-proxy",pid=901,fd=8))
LISTEN 0      4096         0.0.0.0:3000       0.0.0.0:*    users:(("docker-proxy",pid=902,fd=8))
LISTEN 0      4096       127.0.0.1:9229       0.0.0.0:*    users:(("docker-proxy",pid=903,fd=8))
LISTEN 0      4096         0.0.0.0:5433       0.0.0.0:*    users:(("docker-proxy",pid=904,fd=8))
LISTEN 0      511          0.0.0.0:9100       0.0.0.0:*    users:(("node_exporter",pid=905,fd=3))
LISTEN 0      4096            [::]:443           [::]:*    users:(("docker-proxy",pid=906,fd=8))
LISTEN 0      4096            [::]:22            [::]:*    users:(("sshd",pid=700,fd=4))
LISTEN 0      4096               *:2377             *:*    users:(("dockerd",pid=800,fd=30))
LISTEN 0      128      [fe80::1%eth0]:7000         [::]:*
"#;

    pub const UNITS: &str = "containerd.service          loaded active running containerd container runtime\ncron.service                loaded active running Regular background program processing daemon\ndocker.service              loaded active running Docker Application Container Engine\nfail2ban.service            loaded active running Fail2Ban Service\ngetty@tty1.service          loaded active running Getty on tty1\nssh.service                 loaded active running OpenBSD Secure Shell server\nsystemd-journald.service    loaded active running Journal Service\nuser@0.service              loaded active running User Manager for UID 0\n";

    pub const OS: &str = "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nID=ubuntu\n";

    /// The whole script's output, with `docker ps` from the Containers fixtures.
    pub fn output() -> String {
        format!("web-1\n@@nodo:hostname:0\n{OS}@@nodo:os:0\n{SS}@@nodo:ss:0\n{UNITS}@@nodo:units:0\n{}@@nodo:ps:0\n{}@@nodo:services:0\n", dc::tests::PS, dc::tests::SERVICES)
    }

    #[test]
    fn ss_listeners() {
        let l = parse_ss(SS);
        assert_eq!(l.len(), 12, "the header is skipped");
        assert_eq!(l[0], Listener { addr: "127.0.0.53".into(), port: 53, process: Some("systemd-resolve".into()) });
        assert!(l[0].loopback());
        let ssh = l.iter().find(|x| x.port == 22).unwrap();
        assert_eq!((ssh.addr.as_str(), ssh.process.as_deref()), ("0.0.0.0", Some("sshd")));
        assert!(!ssh.loopback());
        assert_eq!(l.iter().find(|x| x.port == 2377).unwrap().addr, "*");
        assert_eq!(l.iter().find(|x| x.port == 443 && x.addr == "::").unwrap().process.as_deref(), Some("docker-proxy"));
        let ll = l.iter().find(|x| x.port == 7000).unwrap();
        assert_eq!((ll.addr.as_str(), ll.process.as_deref()), ("fe80::1", None), "zone id dropped; no process without -p / root");
        assert!(l.iter().find(|x| x.port == 9229).unwrap().loopback());
    }

    #[test]
    fn ss_without_header_or_processes() {
        let l = parse_ss("LISTEN 0 4096 0.0.0.0:22 0.0.0.0:*\nLISTEN 0 4096 [::]:80 [::]:*\nESTAB 0 0 10.0.0.2:22 10.0.0.9:50000\n");
        assert_eq!(l, vec![Listener { addr: "0.0.0.0".into(), port: 22, process: None }, Listener { addr: "::".into(), port: 80, process: None }]);
    }

    #[test]
    fn units_and_os() {
        let u = parse_units(UNITS);
        assert_eq!(u.len(), 8);
        assert_eq!(u[2], Unit { name: "docker".into(), description: "Docker Application Container Engine".into() });
        assert_eq!(parse_units("● nginx.service loaded failed failed A web server\n"), vec![], "only running units");
        assert_eq!(parse_os_release(OS).as_deref(), Some("Ubuntu 24.04.1 LTS"));
        assert_eq!(parse_os_release("NAME=Alpine\nVERSION_ID=3.20\n").as_deref(), Some("Alpine 3.20"));
        assert_eq!(parse_os_release(""), None);
    }

    #[test]
    fn whole_output() {
        let inv = parse_output(&output(), "").unwrap();
        assert_eq!(inv.hostname.as_deref(), Some("web-1"));
        assert_eq!(inv.os.as_deref(), Some("Ubuntu 24.04.1 LTS"));
        assert!(inv.ss_ok);
        assert_eq!(inv.units.len(), 8);
        let snap = inv.snapshot().unwrap();
        assert_eq!(snap.containers.len(), 5);
        assert!(snap.swarm);
    }

    #[test]
    fn docker_problems_are_not_fatal() {
        let no_docker = "h\n@@nodo:hostname:0\n@@nodo:os:1\nLISTEN 0 4096 0.0.0.0:22 0.0.0.0:*\n@@nodo:ss:0\nsh: systemctl: not found\n@@nodo:units:127\nsh: docker: not found\n@@nodo:ps:127\nsh: docker: not found\n@@nodo:services:127\n";
        let inv = parse_output(no_docker, "").unwrap();
        assert_eq!(inv.docker_error(), Some(&FetchError::NoDocker));
        assert_eq!((inv.listeners.len(), inv.units.len(), inv.os.clone()), (1, 0, None));
        let perm = "h\n@@nodo:hostname:0\npermission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock\n@@nodo:ps:1\n";
        assert_eq!(parse_output(perm, "").unwrap().docker_error(), Some(&FetchError::DockerPermission));
        let no_ss = "h\n@@nodo:hostname:0\nsh: ss: not found\n@@nodo:ss:127\n";
        assert!(!parse_output(no_ss, "").unwrap().ss_ok);
    }

    #[test]
    fn ssh_failures() {
        assert_eq!(parse_output("", "root@203.0.113.5: Permission denied (publickey).\n"), Err(FetchError::Auth));
        assert_eq!(parse_output("", "Host key verification failed.\n"), Err(FetchError::HostKey));
        assert!(matches!(parse_output("", "ssh: connect to host 203.0.113.5 port 22: Connection timed out\n"), Err(FetchError::Unreachable(_))));
    }

    #[test]
    fn args_are_safe() {
        let a = ssh_args(Some("root"), "203.0.113.5").unwrap();
        assert_eq!(&a[..5], &["-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "root@203.0.113.5"]);
        assert_eq!(a.last().unwrap(), REMOTE);
        assert!(matches!(ssh_args(Some("-oProxyCommand=x"), "h"), Err(FetchError::BadTarget(_))));
        assert!(matches!(ssh_args(None, "-x"), Err(FetchError::BadTarget(_))));
        for bad in ["rm ", "stop", "restart", "kill", "exec", "sudo", " > "] {
            assert!(!REMOTE.contains(bad), "the script stays read-only: {bad}");
        }
    }
}
