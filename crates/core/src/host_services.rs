//! *Discover services*: what a server runs (see [`crate::discover::host`] for how it is read)
//! becomes the device's services, marked `discovered`. Each run replaces the discovered ones and
//! keeps everything else (mDNS / SSDP / scan services, and the user's Status checks, which live in
//! their own table). Listening ports are named from the container that publishes them, a table
//! of well-known ports and images, or the process; the notable running systemd services are
//! listed too.
use crate::discover::containers::{Container, Snapshot};
use crate::discover::host::{Inventory, Listener, Unit};
use crate::model::{Device, DeviceKind, Service};

/// On a device: when the last discovery succeeded (unix seconds).
pub const AT_FACT: &str = "services_discovered_at";
/// On a device: "on" once discovery worked; the app then runs it again every [`AUTO_EVERY`].
pub const AUTO_FACT: &str = "services_discovery";
pub const AUTO_EVERY: i64 = 6 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Web {
    No,
    Http,
    Https,
}

/// Well-known TCP ports: (port, name, web).
const PORTS: &[(u16, &str, Web)] = &[
    (21, "FTP", Web::No),
    (22, "SSH", Web::No),
    (25, "SMTP", Web::No),
    (53, "DNS", Web::No),
    (80, "HTTP", Web::Http),
    (110, "POP3", Web::No),
    (143, "IMAP", Web::No),
    (443, "HTTPS", Web::Https),
    (445, "SMB", Web::No),
    (465, "SMTPS", Web::No),
    (587, "SMTP submission", Web::No),
    (631, "IPP", Web::Http),
    (993, "IMAPS", Web::No),
    (995, "POP3S", Web::No),
    (1433, "SQL Server", Web::No),
    (1880, "Node-RED", Web::Http),
    (1883, "MQTT", Web::No),
    (2049, "NFS", Web::No),
    (2375, "Docker API", Web::No),
    (2376, "Docker API (TLS)", Web::No),
    (2377, "Docker Swarm", Web::No),
    (3306, "MySQL", Web::No),
    (3389, "RDP", Web::No),
    (5432, "PostgreSQL", Web::No),
    (5601, "Kibana", Web::Http),
    (5672, "RabbitMQ", Web::No),
    (5900, "VNC", Web::No),
    (6379, "Redis", Web::No),
    (6443, "Kubernetes API", Web::Https),
    (7700, "Meilisearch", Web::Http),
    (7946, "Docker Swarm gossip", Web::No),
    (8006, "Proxmox", Web::Https),
    (8080, "HTTP (alt)", Web::Http),
    (8086, "InfluxDB", Web::Http),
    (8123, "Home Assistant", Web::Http),
    (8443, "HTTPS (alt)", Web::Https),
    (9090, "Prometheus", Web::Http),
    (9100, "Node exporter", Web::Http),
    (9200, "Elasticsearch", Web::Http),
    (9443, "Portainer", Web::Https),
    (11434, "Ollama", Web::Http),
    (15672, "RabbitMQ admin", Web::Http),
    (19999, "Netdata", Web::Http),
    (27017, "MongoDB", Web::No),
    (32400, "Plex", Web::Http),
]; // i18n-ok: product and protocol names

/// Container images: (repository name, without registry / owner / tag; name, web).
const IMAGES: &[(&str, &str, Web)] = &[
    ("traefik", "Traefik", Web::Http),
    ("nginx", "nginx", Web::Http),
    ("caddy", "Caddy", Web::Http),
    ("httpd", "Apache httpd", Web::Http),
    ("postgres", "PostgreSQL", Web::No),
    ("mysql", "MySQL", Web::No),
    ("mariadb", "MariaDB", Web::No),
    ("redis", "Redis", Web::No),
    ("valkey", "Valkey", Web::No),
    ("mongo", "MongoDB", Web::No),
    ("rabbitmq", "RabbitMQ", Web::No),
    ("dokploy", "Dokploy", Web::Http),
    ("portainer", "Portainer", Web::Http),
    ("portainer-ce", "Portainer", Web::Http),
    ("grafana", "Grafana", Web::Http),
    ("prometheus", "Prometheus", Web::Http),
    ("uptime-kuma", "Uptime Kuma", Web::Http),
    ("meilisearch", "Meilisearch", Web::Http),
    ("surrealdb", "SurrealDB", Web::Http),
    ("livekit-server", "LiveKit", Web::No),
    ("inngest", "Inngest", Web::Http),
    ("minio", "MinIO", Web::Http),
    ("n8n", "n8n", Web::Http),
    ("ollama", "Ollama", Web::Http),
    ("gitea", "Gitea", Web::Http),
    ("vaultwarden", "Vaultwarden", Web::Http),
    ("nextcloud", "Nextcloud", Web::Http),
    ("home-assistant", "Home Assistant", Web::Http),
    ("pihole", "Pi-hole", Web::Http),
    ("adguardhome", "AdGuard Home", Web::Http),
    ("jellyfin", "Jellyfin", Web::Http),
    ("plex", "Plex", Web::Http),
    ("pms-docker", "Plex", Web::Http),
    ("elasticsearch", "Elasticsearch", Web::Http),
    ("kibana", "Kibana", Web::Http),
    ("influxdb", "InfluxDB", Web::Http),
    ("node-red", "Node-RED", Web::Http),
    ("clickhouse-server", "ClickHouse", Web::Http),
]; // i18n-ok: product names

/// Running systemd services every Linux box has: not worth listing.
const PLUMBING: &[&str] = &[
    "systemd-", "getty@", "serial-getty@", "user@", "dbus", "polkit", "cron", "crond", "rsyslog", "unattended-upgrades", "networkd-dispatcher", "snapd", "multipathd", "irqbalance", "accounts-daemon", "udisks2", "ModemManager", "packagekit", "atd", "chrony", "chronyd", "ntp", "ntpd", "wpa_supplicant", "NetworkManager", "lvm2-", "qemu-guest-agent", "open-vm-tools", "vgauth", "containerd", "upower", "rtkit-daemon", "ssh", "sshd", "auditd", "firewalld", "tuned", "gssproxy", "rpcbind", "lxcfs", "blk-availability", "kmod-", "plymouth", "console-", "setvtrgb", "apport", "thermald", "smartmontools", "fwupd", "colord", "cups-browsed", "avahi-daemon", "bluetooth", "power-profiles-daemon", "switcheroo-control", "kerneloops", "whoopsie", "acpid", "getty", "dm-event", "mdmonitor", "rngd", "haveged", "nscd",
]; // i18n-ok: unit names

pub fn well_known(port: u16) -> Option<(&'static str, Web)> {
    PORTS.iter().find(|(p, _, _)| *p == port).map(|(_, n, w)| (*n, *w))
}

/// `ghcr.io/acme/postgres:16` → `postgres`; an image id (`97ec88159e6d`) gives nothing.
pub fn image_name(image: &str) -> Option<(&'static str, Web)> {
    let repo = image.split('@').next().unwrap_or(image);
    let last = repo.rsplit('/').next().unwrap_or(repo);
    let base = last.split(':').next().unwrap_or(last).to_lowercase();
    IMAGES.iter().find(|(k, _, _)| *k == base).map(|(_, n, w)| (*n, *w))
}

/// Whether a discovered service is a web page, and how to open it.
pub fn web(s: &Service) -> Web {
    if s.port.is_none() {
        return Web::No;
    }
    PORTS.iter().map(|(_, n, w)| (n, w)).chain(IMAGES.iter().map(|(_, n, w)| (n, w))).find(|(n, _)| **n == s.name).map(|(_, w)| *w).unwrap_or(Web::No)
}

/// `http://host:port/` for a web service (no port for the scheme's default).
pub fn web_url(s: &Service, host: &str) -> Option<String> {
    let port = s.port?;
    let host = if host.contains(':') && !host.starts_with('[') { format!("[{host}]") } else { host.to_string() };
    match web(s) {
        Web::No => None,
        Web::Http if port == 80 => Some(format!("http://{host}/")),
        Web::Https if port == 443 => Some(format!("https://{host}/")),
        Web::Http => Some(format!("http://{host}:{port}/")),
        Web::Https => Some(format!("https://{host}:{port}/")),
    }
}

fn plumbing(u: &Unit) -> bool {
    PLUMBING.iter().any(|p| if p.ends_with(['-', '@']) { u.name.starts_with(p) } else { u.name == *p })
}

/// The container that publishes `port` on the host, with its own port inside.
fn publisher(snap: Option<&Snapshot>, port: u16) -> Option<(&Container, u16)> {
    snap?.containers.iter().filter(|c| c.running()).find_map(|c| c.ports.iter().find(|p| p.proto == "tcp" && p.host_port == Some(port) && p.reachable()).map(|p| (c, p.port)))
}

/// What one reachable port is: a standard port keeps its protocol name (HTTPS on 443 even
/// when Traefik serves it); otherwise the publishing container's image, then its inner port,
/// then the well-known table, then the process.
fn port_service(port: u16, process: Option<&str>, snap: Option<&Snapshot>) -> Service {
    let known = well_known(port);
    let by_container = publisher(snap, port);
    let name = match (known, by_container) {
        (Some((n, _)), _) if port < 1024 => n.to_string(),
        (_, Some((c, inner))) => image_name(&c.image).or_else(|| well_known(inner)).map(|(n, _)| n.to_string()).or(known.map(|(n, _)| n.to_string())).unwrap_or_else(|| format!("tcp/{port}")),
        (Some((n, _)), None) => n.to_string(),
        (None, None) => process.filter(|p| *p != "docker-proxy").map(str::to_string).unwrap_or_else(|| format!("tcp/{port}")), // i18n-ok: service id
    };
    let label = match by_container {
        Some((c, _)) => Some(c.key()),
        None => process.filter(|p| *p != "docker-proxy" && *p != name).map(str::to_string),
    };
    Service { name, port: Some(port), label, discovered: true }
}

/// The device's discovered services from one inventory: reachable TCP ports (one per port,
/// IPv4 and IPv6 together; ports bound to the loopback only are left out), then the notable
/// running systemd services.
pub fn services(inv: &Inventory) -> Vec<Service> {
    let snap = inv.snapshot();
    let mut ports: Vec<(u16, Option<&str>)> = Vec::new();
    let reachable: Vec<&Listener> = inv.listeners.iter().filter(|l| !l.loopback()).collect();
    for l in &reachable {
        match ports.iter_mut().find(|(p, _)| *p == l.port) {
            Some(x) if x.1.is_none() => x.1 = l.process.as_deref(),
            Some(_) => {}
            None => ports.push((l.port, l.process.as_deref())),
        }
    }
    // `ss` missing: at least the ports Docker publishes
    if !inv.ss_ok
        && let Some(s) = snap
    {
        for c in s.containers.iter().filter(|c| c.running()) {
            for p in c.ports.iter().filter(|p| p.proto == "tcp" && p.reachable()) {
                if let Some(hp) = p.host_port
                    && !ports.iter().any(|(x, _)| *x == hp)
                {
                    ports.push((hp, None));
                }
            }
        }
    }
    ports.sort();
    let mut out: Vec<Service> = ports.into_iter().map(|(p, proc_)| port_service(p, proc_, snap)).collect();
    out.extend(inv.units.iter().filter(|u| !plumbing(u)).map(|u| Service { name: u.name.clone(), port: None, label: Some(u.description.clone()).filter(|d| !d.is_empty()), discovered: true }));
    out
}

/// What changed on the device: services that are new and gone since the last run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Change {
    pub total: usize,
    pub new: Vec<String>,
    pub gone: Vec<String>,
    /// The type was Unknown and is now Server.
    pub kind_set: bool,
}

fn key(s: &Service) -> (String, Option<u16>) {
    (s.name.clone(), s.port)
}

/// Fold an inventory into the device: discovered services replaced (others kept), host name
/// and OS filled in, Unknown becomes Server, and the facts that turn the periodic refresh on.
pub fn apply(d: &mut Device, inv: &Inventory, now: i64) -> Change {
    let fresh = services(inv);
    let old: Vec<Service> = d.services.iter().filter(|s| s.discovered).cloned().collect();
    let label = |s: &Service| match s.port {
        Some(p) => format!("{} :{p}", s.name), // i18n-ok: service line
        None => s.name.clone(),
    };
    let mut c = Change { total: fresh.len(), ..Default::default() };
    c.new = fresh.iter().filter(|s| !old.iter().any(|o| key(o) == key(s))).map(label).collect();
    c.gone = old.iter().filter(|o| !fresh.iter().any(|s| key(o) == key(s))).map(label).collect();
    d.services.retain(|s| !s.discovered);
    d.services.extend(fresh);
    d.services.sort();
    if d.hostname.as_deref().is_none_or(str::is_empty)
        && let Some(h) = &inv.hostname
    {
        d.hostname = Some(h.clone());
    }
    if let Some(os) = &inv.os {
        d.os = Some(os.clone());
    }
    if d.kind == DeviceKind::Unknown {
        d.kind = DeviceKind::Server;
        c.kind_set = true;
    }
    d.set_fact(AT_FACT, &now.to_string());
    d.set_fact(AUTO_FACT, "on");
    c
}

/// What went wrong, in plain words: SSH refusing the key names the SSH user to set, the rest
/// reads as for Containers.
pub fn message(e: &crate::discover::containers::FetchError, user: Option<&str>, device: &str) -> String {
    use crate::discover::containers::FetchError;
    match (e, user.filter(|u| !u.is_empty())) {
        (FetchError::Auth, None) => i18n::t!("core.hostsvc.auth_no_user", device = device),
        (FetchError::Auth, Some(u)) => i18n::t!("core.hostsvc.auth_user", user = u),
        _ => crate::discover::containers::message(e, user),
    }
}

pub fn last_run(d: &Device) -> Option<i64> {
    d.fact(AT_FACT)?.parse().ok()
}

/// Devices whose discovery is due again (on, and older than [`AUTO_EVERY`]).
pub fn due(map: &crate::db::MapData, now: i64) -> Vec<crate::model::DeviceId> {
    map.devices.iter().filter(|d| d.fact(AUTO_FACT) == Some("on") && d.container_host().is_none() && last_run(d).is_none_or(|t| now - t >= AUTO_EVERY)).map(|d| d.id).collect()
}

/// Stop refreshing a device on its own (the user can still run it by hand).
pub fn set_auto(d: &mut Device, on: bool) {
    d.set_fact(AUTO_FACT, if on { "on" } else { "off" });
}

pub fn auto(d: &Device) -> bool {
    d.fact(AUTO_FACT) == Some("on")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::host;

    fn inv() -> Inventory {
        host::parse_output(&host::tests::output(), "").unwrap()
    }

    fn find(s: &[Service], port: u16) -> &Service {
        s.iter().find(|x| x.port == Some(port)).unwrap()
    }

    #[test]
    fn port_names() {
        assert_eq!(well_known(22), Some(("SSH", Web::No)));
        assert_eq!(well_known(4000), None);
        assert_eq!(image_name("ghcr.io/acme/postgres:16"), Some(("PostgreSQL", Web::No)));
        assert_eq!(image_name("louislam/uptime-kuma:2.1.0"), Some(("Uptime Kuma", Web::Http)));
        assert_eq!(image_name("redis@sha256:abc"), Some(("Redis", Web::No)));
        assert_eq!(image_name("97ec88159e6d"), None);
    }

    #[test]
    fn services_from_an_inventory() {
        let s = services(&inv());
        let ports: Vec<u16> = s.iter().filter_map(|x| x.port).collect();
        assert_eq!(ports, vec![22, 80, 443, 2377, 3000, 5433, 7000, 9100], "loopback-only 53 / 9229 left out, IPv4 + IPv6 once");
        assert!(s.iter().all(|x| x.discovered));
        let ssh = find(&s, 22);
        assert_eq!((ssh.name.as_str(), ssh.label.as_deref()), ("SSH", Some("sshd")));
        let https = find(&s, 443);
        assert_eq!((https.name.as_str(), https.label.as_deref()), ("HTTPS", Some("dokploy-traefik")), "a standard port keeps its name, labelled by its container");
        let web = find(&s, 3000);
        assert_eq!((web.name.as_str(), web.label.as_deref()), ("tcp/3000", Some("shop-web-1")), "an unknown image on an unknown port");
        assert_eq!(find(&s, 9100).name, "Node exporter");
        assert_eq!(find(&s, 2377).label.as_deref(), Some("dockerd"));
        assert_eq!(find(&s, 7000).name, "tcp/7000");
        let units: Vec<&str> = s.iter().filter(|x| x.port.is_none()).map(|x| x.name.as_str()).collect();
        assert_eq!(units, vec!["docker", "fail2ban"], "plumbing units are left out");
    }

    #[test]
    fn container_ports_name_by_image_then_inner_port() {
        let mut i = inv();
        // a Postgres container published on 5433, one Redis built from an image id
        let snap = i.docker.as_mut().unwrap().as_mut().unwrap();
        let mut pg = snap.containers.iter().find(|c| c.name == "shop-db-1").unwrap().clone();
        pg.state = Some(crate::discover::containers::State::Running);
        pg.ports = crate::discover::containers::parse_ports("0.0.0.0:5433->5432/tcp");
        snap.containers.push(pg);
        let mut r = pg_like(snap, "r1", "97ec88159e6d", "0.0.0.0:6380->6379/tcp");
        r.name = "cache-1".into();
        snap.containers.push(r);
        i.listeners.push(Listener { addr: "0.0.0.0".into(), port: 6380, process: None });
        let s = services(&i);
        assert_eq!((find(&s, 5433).name.as_str(), find(&s, 5433).label.as_deref()), ("PostgreSQL", Some("shop-db-1")));
        assert_eq!(find(&s, 6380).name, "Redis");
    }

    fn pg_like(snap: &Snapshot, id: &str, image: &str, ports: &str) -> Container {
        let mut c = snap.containers[0].clone();
        c.id = id.into();
        c.image = image.into();
        c.labels.clear();
        c.ports = crate::discover::containers::parse_ports(ports);
        c
    }

    #[test]
    fn without_ss_docker_ports_still_count() {
        let mut i = inv();
        i.listeners.clear();
        i.ss_ok = false;
        let ports: Vec<u16> = services(&i).iter().filter_map(|x| x.port).collect();
        assert_eq!(ports, vec![80, 443, 3000], "published on reachable addresses by running containers");
    }

    #[test]
    fn web_links() {
        let s = services(&inv());
        assert_eq!(web_url(find(&s, 443), "203.0.113.5").as_deref(), Some("https://203.0.113.5/"));
        assert_eq!(web_url(find(&s, 80), "2001:db8::1").as_deref(), Some("http://[2001:db8::1]/"));
        assert_eq!(web_url(find(&s, 9100), "h").as_deref(), Some("http://h:9100/"));
        assert_eq!(web_url(find(&s, 22), "h"), None);
        assert_eq!(web_url(s.iter().find(|x| x.name == "docker").unwrap(), "h"), None);
    }

    #[test]
    fn apply_replaces_only_discovered() {
        let mut d = Device { id: 7, name: "vps".into(), ..Default::default() };
        let mdns = Service { name: "_ssh._tcp".into(), port: Some(22), label: None, discovered: false };
        let stale = Service { name: "MySQL".into(), port: Some(3306), label: None, discovered: true };
        d.services = vec![mdns.clone(), stale];
        let c = apply(&mut d, &inv(), 1000);
        assert!(c.kind_set);
        assert_eq!(d.kind, DeviceKind::Server);
        assert_eq!(d.hostname.as_deref(), Some("web-1"));
        assert_eq!(d.os.as_deref(), Some("Ubuntu 24.04.1 LTS"));
        assert!(d.services.contains(&mdns), "other sources' services stay");
        assert!(!d.services.iter().any(|s| s.name == "MySQL"), "stale discovered ones go");
        assert_eq!(c.gone, vec!["MySQL :3306".to_string()]);
        assert_eq!(c.new.len(), c.total);
        assert_eq!(last_run(&d), Some(1000));
        assert!(auto(&d));
        // again: nothing new, nothing gone, a manual type stays
        d.kind = DeviceKind::Nas;
        let c2 = apply(&mut d, &inv(), 2000);
        assert!(c2.new.is_empty() && c2.gone.is_empty() && !c2.kind_set);
        assert_eq!(d.kind, DeviceKind::Nas);
        assert_eq!(d.services.iter().filter(|s| s.discovered).count(), c2.total);
    }

    #[test]
    fn auth_message_names_the_user() {
        use crate::discover::containers::FetchError;
        i18n::set_locale("en");
        assert!(message(&FetchError::Auth, None, "KVM").contains("ssh user"));
        assert!(message(&FetchError::Auth, Some("root"), "KVM").contains("root"));
        assert_eq!(message(&FetchError::HostKey, None, "KVM"), crate::discover::containers::message(&FetchError::HostKey, None));
    }

    #[test]
    fn due_every_six_hours() {
        let mut m = crate::db::MapData::default();
        let mut a = Device { id: 1, ..Default::default() };
        apply(&mut a, &Inventory::default(), 1000);
        let mut b = a.clone();
        b.id = 2;
        set_auto(&mut b, false);
        let c = Device { id: 3, ..Default::default() };
        m.devices = vec![a, b, c];
        assert!(due(&m, 1000 + 60).is_empty());
        assert_eq!(due(&m, 1000 + AUTO_EVERY), vec![1]);
    }
}
