//! A server's Docker containers on the map (opt-in per server, see
//! [`crate::discover::containers`] for how they are read): each container is a device of type
//! `container` with no address, known by server + name across refreshes and placed under a
//! "Containers" hub hanging from its server. Also the pure rules on top: when a container is
//! an incident (restarting or unhealthy for too long, restarting over and over) and which
//! Status checks its published ports and Traefik hosts suggest.
use crate::db::MapData;
use crate::discover::containers::{Container, Health, Snapshot, State};
use crate::model::*;
use crate::services::{CheckKind, ServiceCheck, Spec};
use serde::{Deserialize, Serialize};

/// On a container: the id of the server it runs on.
pub const HOST_FACT: &str = "container_host";
/// On a server: "on" when the user turned Containers on for it.
pub const WATCH_FACT: &str = "containers";
/// On a container: the incident rule's memory ([`Watch`], JSON).
pub const STATE_FACT: &str = "container_watch";
/// Searched with ⌘F and the list filter besides the name.
pub const SEARCHED_FACTS: &[&str] = &["image", "container_name", "compose", "swarm_service"];
/// Restarts seen within this window that make a crash loop.
pub const LOOP_WINDOW: i64 = 3600;
pub const LOOP_RESTARTS: usize = 3;
/// The map setting that holds dismissed suggestions (`<kind>:<target>` per line).
pub const DISMISSED_SETTING: &str = "containers_dismissed";

pub fn network_key(server: DeviceId) -> String {
    format!("containers:{server}")
}

pub fn ident(server: DeviceId, key: &str) -> Ident {
    Ident::new(IdentKind::Container, &format!("{server}/{key}"))
}

pub fn enabled(d: &Device) -> bool {
    d.fact(WATCH_FACT) == Some("on")
}

/// Turn Containers on or off for a server (the toggle in its side panel).
pub fn set_enabled(d: &mut Device, on: bool) {
    d.set_fact(WATCH_FACT, if on { "on" } else { "" });
}

/// A container the server no longer has (`docker ps -a` stopped listing it).
pub fn removed(d: &Device) -> bool {
    d.fact("state") == Some("removed")
}

/// The tailnets' own MagicDNS suffixes (the `magic_dns` network fact), for [`ssh_target`].
pub fn magic_suffixes(map: &MapData) -> Vec<String> {
    map.networks.iter().flat_map(|n| n.facts.iter().filter(|(k, _)| k == "magic_dns").map(|(_, v)| v.clone())).collect()
}

/// The SSH user and host for a server, as its SSH tab would use them.
pub fn ssh_target(map: &MapData, server: &Device) -> Result<(Option<String>, String), crate::discover::containers::FetchError> {
    let host = crate::remote::best_host(server, &magic_suffixes(map)).ok_or(crate::discover::containers::FetchError::NoAddress)?;
    Ok((crate::remote::ssh_user(server), host))
}

/// Servers with Containers turned on.
pub fn servers(map: &MapData) -> Vec<&Device> {
    map.devices.iter().filter(|d| enabled(d) && d.container_host().is_none()).collect()
}

/// What a server's snapshot becomes: its Containers hub and one observation per container.
pub fn discovery(server: &Device, snap: &Snapshot) -> Discovery {
    let key = network_key(server.id);
    let net = NetworkObservation { key: key.clone(), name: i18n::t!("core.net.containers", host = server.name.clone()), layer: Some(Layer::Containers), facts: vec![("host_device".into(), server.id.to_string())], ..Default::default() };
    let devices = snap.containers.iter().map(|c| observation(server.id, c, snap, &key)).collect();
    Discovery { networks: vec![net], devices, notes: Vec::new() }
}

fn observation(server: DeviceId, c: &Container, snap: &Snapshot, net: &str) -> Observation {
    let mut o = Observation::new(Layer::Containers, Source::Containers);
    let id = ident(server, &c.key());
    o.idents.push(id);
    o.name = Some(c.key());
    o.kind = Some(DeviceKind::Container);
    o.network = Some(net.to_string());
    o.online = Some(c.running());
    let svc = c.label_value("com.docker.swarm.service.name");
    let replicas = svc.and_then(|s| snap.services.iter().find(|x| x.name == s)).map(|x| format!("{}/{}", x.running, x.desired));
    let compose = match (c.label_value("com.docker.compose.project"), c.label_value("com.docker.compose.service")) {
        (Some(p), Some(s)) => format!("{p}/{s}"),
        (Some(p), None) => p.to_string(),
        _ => String::new(),
    };
    let published: Vec<String> = c.ports.iter().filter(|p| p.reachable()).filter_map(|p| Some(format!("{}/{}", p.host_port?, p.proto))).collect();
    let hosts: Vec<String> = crate::discover::containers::traefik_hosts(&c.labels).into_iter().map(|(h, tls)| format!("{}://{h}", if tls { "https" } else { "http" })).collect();
    // every key on every refresh, empty included, so a value that went away is cleared
    for (k, v) in [
        (HOST_FACT, server.to_string()),
        ("container_id", c.id.chars().take(12).collect()),
        ("container_name", c.name.clone()),
        ("image", c.image.clone()),
        ("state", c.state().id().to_string()),
        ("health", c.health.map(|h| h.id().to_string()).unwrap_or_default()),
        ("status", c.status.clone()),
        ("uptime_s", c.uptime_s.map(|u| u.to_string()).unwrap_or_default()),
        ("exit_code", c.exit_code.map(|x| x.to_string()).unwrap_or_default()),
        ("ports", c.ports_raw.clone()),
        ("published", published.join(",")),
        ("traefik_hosts", hosts.join(",")),
        ("compose", compose),
        ("swarm_service", svc.unwrap_or_default().to_string()),
        ("replicas", replicas.unwrap_or_default()),
        ("cpu", c.cpu.clone().unwrap_or_default()),
        ("memory", match (&c.mem, &c.mem_pct) {
            (Some(m), Some(p)) => format!("{m} ({p})"),
            (Some(m), None) => m.clone(),
            _ => String::new(),
        }),
    ] {
        o.facts.push((k.to_string(), v));
    }
    o
}

/// The incident rule's memory for one container, kept on it between refreshes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Watch {
    /// When the current problem (restarting, unhealthy) was first seen.
    #[serde(default)]
    pub since: Option<i64>,
    /// Restarts Nodo saw within the last [`LOOP_WINDOW`].
    #[serde(default)]
    pub restarts: Vec<i64>,
    /// Restarts seen since Containers was turned on for the server.
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub seen: Option<i64>,
    #[serde(default)]
    pub running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Restarting { minutes: i64 },
    Unhealthy { minutes: i64 },
    CrashLoop { restarts: usize },
}

impl Problem {
    pub fn cause(self) -> String {
        match self {
            Problem::Restarting { minutes } => i18n::t!("core.containers.inc_restarting", minutes = minutes),
            Problem::Unhealthy { minutes } => i18n::t!("core.containers.inc_unhealthy", minutes = minutes),
            Problem::CrashLoop { restarts } => i18n::t!("core.containers.inc_loop", n = restarts),
        }
    }
}

/// One refresh of the rule. Restarts are counted when Docker shows the container restarting
/// or when it was running at the last look and has been up for less time than has passed
/// since (it started again in between). An incident is a container restarting or unhealthy for
/// `after` seconds or more, or restarting [`LOOP_RESTARTS`] times within [`LOOP_WINDOW`].
pub fn step(prev: &Watch, c: &Container, now: i64, after: i64) -> (Watch, Option<Problem>) {
    let mut w = Watch { since: None, restarts: prev.restarts.iter().copied().filter(|t| now - t < LOOP_WINDOW).collect(), total: prev.total, seen: Some(now), running: c.running() };
    let restarted = match (c.state(), prev.seen, c.uptime_s) {
        (State::Restarting, _, _) => true,
        (State::Running, Some(seen), Some(up)) => prev.running && up < now - seen,
        _ => false,
    };
    if restarted {
        w.restarts.push(now);
        w.total += 1;
    }
    let bad = c.state() == State::Restarting || (c.running() && c.health == Some(Health::Unhealthy));
    if bad {
        w.since = Some(prev.since.unwrap_or(now));
    }
    let problem = if w.restarts.len() >= LOOP_RESTARTS {
        Some(Problem::CrashLoop { restarts: w.restarts.len() })
    } else {
        match w.since {
            Some(s) if now - s >= after => {
                let minutes = (now - s) / 60;
                Some(if c.state() == State::Restarting { Problem::Restarting { minutes } } else { Problem::Unhealthy { minutes } })
            }
            _ => None,
        }
    };
    (w, problem)
}

pub fn watch_of(d: &Device) -> Watch {
    d.fact(STATE_FACT).and_then(|v| serde_json::from_str(v).ok()).unwrap_or_default()
}

/// A Status check a container suggests; nothing is added until the user says so.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub device: DeviceId,
    pub name: String,
    pub spec: Spec,
}

impl Suggestion {
    /// What a dismissal remembers.
    pub fn key(&self) -> String {
        dismiss_key(self.spec.kind, &self.spec.target)
    }
}

pub fn dismiss_key(kind: CheckKind, target: &str) -> String {
    format!("{}:{}", kind.id(), target.trim().to_lowercase())
}

/// Published ports (a TCP check on the server's address, the one SSH uses) and Traefik hosts
/// (an HTTP(S) check) of running containers, minus what is already a service or was dismissed.
pub fn suggestions(map: &MapData, existing: &[ServiceCheck], dismissed: &[String], suffixes: &[String]) -> Vec<Suggestion> {
    let taken = |kind: CheckKind, target: &str| {
        let k = dismiss_key(kind, target);
        existing.iter().any(|s| dismiss_key(s.spec.kind, &s.spec.target) == k || (kind == CheckKind::Http && dismiss_key(s.spec.kind, s.spec.target.trim_end_matches('/')) == k)) || dismissed.contains(&k)
    };
    let mut out: Vec<Suggestion> = Vec::new();
    let mut containers: Vec<&Device> = map.devices.iter().filter(|d| d.container_host().is_some() && d.fact("state") == Some("running")).collect();
    containers.sort_by_key(|d| (d.container_host(), d.name.to_lowercase()));
    for d in containers {
        let Some(server) = d.container_host().and_then(|s| map.device(s)) else { continue };
        for url in d.fact("traefik_hosts").unwrap_or_default().split(',').filter(|u| !u.is_empty()) {
            let mut spec = Spec::new(CheckKind::Http, url);
            spec.slow_ms = Some(2000);
            if !taken(spec.kind, &spec.target) && !out.iter().any(|s| s.key() == dismiss_key(spec.kind, url)) {
                out.push(Suggestion { device: d.id, name: url.split("://").nth(1).unwrap_or(url).to_string(), spec });
            }
        }
        let Some(host) = crate::remote::best_host(server, suffixes) else { continue };
        let host = if host.parse::<std::net::Ipv6Addr>().is_ok() { format!("[{host}]") } else { host };
        for p in d.fact("published").unwrap_or_default().split(',').filter_map(|p| p.strip_suffix("/tcp")) {
            let target = format!("{host}:{p}");
            if !taken(CheckKind::Tcp, &target) && !out.iter().any(|s| s.key() == dismiss_key(CheckKind::Tcp, &target)) {
                out.push(Suggestion { device: d.id, name: format!("{} :{p}", d.name), spec: Spec::new(CheckKind::Tcp, &target) });
            }
        }
    }
    out
}

/// How many containers each server has on the map (removed ones aside).
pub fn count(map: &MapData, server: DeviceId) -> usize {
    map.devices.iter().filter(|d| d.container_host() == Some(server) && !removed(d)).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::containers::{parse_output, tests::output};

    fn server() -> Device {
        Device { id: 7, name: "kvm8".into(), kind: DeviceKind::Server, hostname: Some("kvm8.tail1234.ts.net".into()), addrs: vec![Addr { ip: "100.79.32.16".parse().unwrap(), layer: Layer::Tailscale, network: None, source: Source::Tailscale, last_seen: 0 }], ..Default::default() }
    }

    fn running(uptime: i64, health: Option<Health>) -> Container {
        Container { name: "web".into(), state: Some(State::Running), uptime_s: Some(uptime), health, ..Default::default() }
    }

    #[test]
    fn observations_from_a_snapshot() {
        let snap = parse_output(&output(), "").unwrap();
        let d = discovery(&server(), &snap);
        assert_eq!(d.networks[0].key, "containers:7");
        assert_eq!(d.networks[0].layer, Some(Layer::Containers));
        assert_eq!(d.devices.len(), 5);
        let task = d.devices.iter().find(|o| o.name.as_deref() == Some("blog-app.1")).unwrap();
        assert_eq!(task.idents, vec![Ident::new(IdentKind::Container, "7/blog-app.1")]);
        assert!(task.ips.is_empty());
        let fact = |o: &Observation, k: &str| o.facts.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()).unwrap();
        assert_eq!(fact(task, "replicas"), "1/1");
        assert_eq!(fact(task, "health"), "unhealthy");
        let web = d.devices.iter().find(|o| o.name.as_deref() == Some("shop-web-1")).unwrap();
        assert_eq!(fact(web, "published"), "3000/tcp", "the loopback-only port is left out");
        assert_eq!(fact(web, "traefik_hosts"), "https://shop.example.com,https://www.example.com,https://api.example.com");
        assert_eq!(fact(web, "compose"), "shop/web");
        assert_eq!(fact(web, "memory"), "120.5MiB / 1.922GiB (6.10%)");
        let bk = d.devices.iter().find(|o| o.name.as_deref() == Some("nightly-backup")).unwrap();
        assert_eq!((bk.online, fact(bk, "exit_code"), fact(bk, "health")), (Some(false), "137".to_string(), String::new()), "empty values are sent too, to clear old ones");
    }

    #[test]
    fn unhealthy_for_long_enough() {
        let after = 5 * 60;
        let (w, p) = step(&Watch::default(), &running(3600, Some(Health::Unhealthy)), 1000, after);
        assert_eq!((w.since, p), (Some(1000), None), "the first sighting starts the clock");
        let (w, p) = step(&w, &running(3900, Some(Health::Unhealthy)), 1240, after);
        assert_eq!(p, None, "4 minutes");
        let (w, p) = step(&w, &running(4000, Some(Health::Unhealthy)), 1300, after);
        assert_eq!(p, Some(Problem::Unhealthy { minutes: 5 }));
        let (w, p) = step(&w, &running(4300, Some(Health::Healthy)), 1600, after);
        assert_eq!((w.since, p), (None, None), "healthy again closes it");
        assert_eq!(w.total, 0, "no restart in all that");
        // starting is not unhealthy
        assert_eq!(step(&Watch::default(), &running(5, Some(Health::Starting)), 1, 0).1, None);
    }

    #[test]
    fn restarting_and_crash_loops() {
        let after = 5 * 60;
        let restarting = Container { name: "db".into(), state: Some(State::Restarting), ..Default::default() };
        let (w, p) = step(&Watch::default(), &restarting, 0, after);
        assert_eq!((w.restarts.len(), p), (1, None));
        let (w, p) = step(&w, &restarting, 300, after);
        assert_eq!(p, Some(Problem::Restarting { minutes: 5 }));
        assert_eq!(w.restarts.len(), 2);
        // a container that comes back up between looks, over and over: 3 restarts within an hour
        let mut w = Watch::default();
        let mut last = None;
        for (k, now) in [0i64, 300, 600, 900].into_iter().enumerate() {
            let (nw, p) = step(&w, &running(60, None), now, after);
            w = nw;
            last = p;
            assert_eq!(w.restarts.len(), k, "up 1 minute but last seen 5 minutes ago: it restarted");
        }
        assert_eq!(last, Some(Problem::CrashLoop { restarts: 3 }));
        assert_eq!(w.total, 3);
        // an hour later with no more restarts, the loop is over
        let (w, p) = step(&w, &running(7200, None), 900 + LOOP_WINDOW, after);
        assert_eq!((w.restarts.len(), p), (0, None));
        // up longer than the gap: no restart; a stopped container started again is not counted
        assert!(step(&Watch { seen: Some(0), running: true, ..Default::default() }, &running(7200, None), 300, after).0.restarts.is_empty());
        assert!(step(&Watch { seen: Some(0), running: false, ..Default::default() }, &running(10, None), 300, after).0.restarts.is_empty());
        // the memory survives as a fact
        let mut d = Device::default();
        d.set_fact(STATE_FACT, &serde_json::to_string(&w).unwrap());
        assert_eq!(watch_of(&d), w);
        assert_eq!(watch_of(&Device::default()), Watch::default());
    }

    #[test]
    fn suggested_checks() {
        let mut map = MapData { devices: vec![server()], ..Default::default() };
        let snap = parse_output(&output(), "").unwrap();
        let d = discovery(&map.devices[0], &snap);
        crate::identity::ingest(&mut map, &d, 100);
        let s = suggestions(&map, &[], &[], &[]);
        let targets: Vec<(CheckKind, &str)> = s.iter().map(|x| (x.spec.kind, x.spec.target.as_str())).collect();
        assert_eq!(
            targets,
            vec![
                (CheckKind::Tcp, "kvm8.tail1234.ts.net:80"),
                (CheckKind::Tcp, "kvm8.tail1234.ts.net:443"),
                (CheckKind::Http, "https://shop.example.com"),
                (CheckKind::Http, "https://www.example.com"),
                (CheckKind::Http, "https://api.example.com"),
                (CheckKind::Tcp, "kvm8.tail1234.ts.net:3000"),
            ],
            "running containers only (the restarting db and the exited backup suggest nothing), the server's MagicDNS name"
        );
        assert!(s.iter().all(|x| x.spec.kind != CheckKind::Http || x.spec.cert_days == Some(14)));
        // one already watched, one dismissed
        let have = ServiceCheck { id: 1, name: "Shop".into(), device: None, spec: Spec::new(CheckKind::Http, "https://shop.example.com/"), enabled: true };
        let s = suggestions(&map, &[have], &[dismiss_key(CheckKind::Tcp, "kvm8.tail1234.ts.net:80")], &[]);
        assert_eq!(s.len(), 4);
        assert!(!s.iter().any(|x| x.spec.target == "https://shop.example.com" || x.spec.target.ends_with(":80")));
        assert_eq!(count(&map, 7), 5);
    }
}
