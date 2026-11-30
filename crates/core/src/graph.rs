//! The map as a tree for drawing: the LAN gateway (or a virtual root) in the centre, networks as
//! hubs (a LAN subnet, the tailnet, each VPC and its subnets, each WireGuard interface) and
//! devices under the hub of their first visible layer. A device on more layers gets overlay
//! edges to its other hubs. A server's containers hang from its own Containers hub, which
//! hangs from the server.
use crate::db::MapData;
use crate::model::{DeviceId, Layer, NetworkId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeRef {
    /// No gateway known (or LAN hidden): the map's own centre.
    Root,
    Network(NetworkId),
    Device(DeviceId),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GNode {
    pub node: NodeRef,
    pub parent: Option<usize>,
    pub layer: Option<Layer>,
    /// Stable sort key; layouts order siblings by it so positions don't depend on load order.
    pub key: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<GNode>,
    /// (device node, hub node, layer) for a device's other layers.
    pub overlay: Vec<(usize, usize, Layer)>,
}

impl Graph {
    pub fn index_of(&self, r: NodeRef) -> Option<usize> {
        self.nodes.iter().position(|n| n.node == r)
    }

    pub fn children(&self, i: usize) -> Vec<usize> {
        let mut c: Vec<usize> = (0..self.nodes.len()).filter(|&j| self.nodes[j].parent == Some(i)).collect();
        c.sort_by(|a, b| self.nodes[*a].key.cmp(&self.nodes[*b].key));
        c
    }
}

#[derive(Debug, Clone)]
pub struct GraphOpts {
    pub layers: Vec<Layer>,
    /// Drawn first among its siblings: next to the gateway, at the top of the LAN ring.
    pub this_computer: Option<DeviceId>,
}

impl Default for GraphOpts {
    fn default() -> Self {
        GraphOpts { layers: Layer::ALL.to_vec(), this_computer: None }
    }
}

fn layer_rank(l: Layer) -> u8 {
    Layer::ALL.iter().position(|x| *x == l).unwrap_or(9) as u8
}

/// The LAN network whose gateway device we know, else the first LAN network.
pub fn primary_lan(map: &MapData) -> Option<(NetworkId, Option<DeviceId>)> {
    // a VM bridge is never the home LAN, whatever order the networks were found in
    let mut lans: Vec<_> = map.networks.iter().filter(|n| n.layer == Layer::Lan).collect();
    lans.sort_by_key(|n| n.fact("bridge").is_some());
    for n in &lans {
        if let Some(gw) = n.gateway
            && let Some(d) = map.devices.iter().find(|d| d.addrs.iter().any(|a| a.ip == gw && a.layer == Layer::Lan))
        {
            return Some((n.id, Some(d.id)));
        }
    }
    lans.first().map(|n| (n.id, None))
}

pub fn build(map: &MapData, opts: &GraphOpts) -> Graph {
    let visible = |l: Layer| opts.layers.contains(&l);
    let mut g = Graph::default();
    let (primary, gw_dev) = match primary_lan(map) {
        Some((n, d)) if visible(Layer::Lan) => (Some(n), d),
        _ => (None, None),
    };
    g.nodes.push(GNode { node: gw_dev.map(NodeRef::Device).unwrap_or(NodeRef::Root), parent: None, layer: gw_dev.map(|_| Layer::Lan), key: String::new() });
    // hubs: parents (VPCs) before children (subnets)
    let mut nets: Vec<_> = map.networks.iter().filter(|n| visible(n.layer) && Some(n.id) != primary).collect();
    nets.sort_by_key(|n| (n.parent.is_some(), layer_rank(n.layer), n.name.to_lowercase(), n.id));
    for n in &nets {
        let parent = n.parent.and_then(|p| g.index_of(NodeRef::Network(p))).unwrap_or(0);
        g.nodes.push(GNode { node: NodeRef::Network(n.id), parent: Some(parent), layer: Some(n.layer), key: format!("0{}{}", layer_rank(n.layer), n.name.to_lowercase()) });
    }
    let hub_for = |g: &Graph, net: Option<NetworkId>| -> usize {
        match net {
            Some(id) if Some(id) != primary => g.index_of(NodeRef::Network(id)).unwrap_or(0),
            _ => 0,
        }
    };
    let is_bridge = |id: Option<NetworkId>| id.and_then(|n| map.network(n)).is_some_and(|n| n.fact("bridge").is_some());
    let mut devices: Vec<_> = map.devices.iter().filter(|d| Some(d.id) != gw_dev).collect();
    devices.sort_by_key(|d| (d.name.to_lowercase(), d.id));
    let mut containers = Vec::new();
    for d in devices {
        if let Some(server) = d.container_host() {
            // gone from the server: kept on the map only when saved
            if visible(Layer::Containers) && (d.saved || !crate::containers::removed(d)) {
                containers.push((d, server));
            }
            continue;
        }
        let mut addrs: Vec<_> = d.addrs.iter().filter(|a| visible(a.layer)).collect();
        if addrs.is_empty() && !(d.addrs.is_empty() && d.saved) {
            continue;
        }
        // a host's own address on its VM bridge doesn't say where the host is
        addrs.sort_by_key(|a| (layer_rank(a.layer), is_bridge(a.network), !a.ip.is_ipv4()));
        let first = addrs.first();
        let parent = hub_for(&g, first.and_then(|a| a.network));
        let me = g.nodes.len();
        g.nodes.push(GNode { node: NodeRef::Device(d.id), parent: Some(parent), layer: first.map(|a| a.layer), key: if Some(d.id) == opts.this_computer { "1".into() } else { format!("1{}{:010}", d.name.to_lowercase(), d.id) } });
        let mut linked = vec![parent];
        let elsewhere = addrs.iter().any(|x| matches!(x.layer, Layer::Tailscale | Layer::Aws | Layer::WireGuard));
        for a in addrs.iter().skip(1) {
            // reachable over a tunnel: no second line out to the internet
            if a.layer == Layer::Internet && elsewhere {
                continue;
            }
            let h = hub_for(&g, a.network);
            // this computer's own VM / container bridge hangs from it, not from the gateway
            if Some(d.id) == opts.this_computer && is_bridge(a.network) && h != 0 && g.nodes[h].parent == Some(0) {
                g.nodes[h].parent = Some(me);
                linked.push(h);
                continue;
            }
            if !linked.contains(&h) {
                linked.push(h);
                g.overlay.push((me, h, a.layer));
            }
        }
    }
    for (d, server) in containers {
        let Some(hub) = map.network_by_key(&crate::containers::network_key(server)).and_then(|n| g.index_of(NodeRef::Network(n.id))) else { continue };
        g.nodes.push(GNode { node: NodeRef::Device(d.id), parent: Some(hub), layer: Some(Layer::Containers), key: format!("1{}{:010}", d.name.to_lowercase(), d.id) });
    }
    // a Containers hub hangs from its server (or the centre when the server isn't drawn); one
    // without a container left to show isn't drawn
    for n in map.networks.iter().filter(|n| n.layer == Layer::Containers) {
        let Some(h) = g.index_of(NodeRef::Network(n.id)) else { continue };
        if let Some(s) = n.fact("host_device").and_then(|v| v.parse().ok()).and_then(|id: DeviceId| g.index_of(NodeRef::Device(id))) {
            g.nodes[h].parent = Some(s);
        }
    }
    let empty: Vec<usize> = (0..g.nodes.len()).filter(|&i| g.nodes[i].layer == Some(Layer::Containers) && matches!(g.nodes[i].node, NodeRef::Network(_)) && !g.nodes.iter().any(|c| c.parent == Some(i))).collect();
    if !empty.is_empty() {
        g = without(g, &empty);
    }
    g
}

/// The graph minus some leaf nodes, parents and overlay re-indexed.
fn without(g: Graph, drop: &[usize]) -> Graph {
    let keep: Vec<usize> = (0..g.nodes.len()).filter(|i| !drop.contains(i)).collect();
    let new_index = |old: usize| keep.iter().position(|&k| k == old);
    let nodes = keep.iter().map(|&i| GNode { parent: g.nodes[i].parent.and_then(new_index), ..g.nodes[i].clone() }).collect();
    let overlay = g.overlay.iter().filter_map(|(d, h, l)| Some((new_index(*d)?, new_index(*h)?, *l))).collect();
    Graph { nodes, overlay }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::*;

    pub fn sample() -> MapData {
        let net = |id, key: &str, layer, cidr: &str, parent| Network { id, name: key.into(), layer, cidr: Some(cidr.into()), gateway: (id == 1).then(|| "192.168.1.1".parse().unwrap()), parent, key: key.into(), facts: vec![] };
        let networks = vec![net(1, "lan", Layer::Lan, "192.168.1.0/24", None), net(2, "tailnet", Layer::Tailscale, "100.64.0.0/10", None), net(3, "vpc", Layer::Aws, "10.0.0.0/16", None), net(4, "subnet-a", Layer::Aws, "10.0.1.0/24", Some(3))];
        let dev = |id, name: &str, addrs: Vec<(&str, Layer, NetworkId)>| Device { id, name: name.into(), addrs: addrs.into_iter().map(|(ip, layer, n)| Addr { ip: ip.parse().unwrap(), layer, network: Some(n), source: Source::Arp, last_seen: 0 }).collect(), ..Default::default() };
        let devices = vec![
            dev(1, "router", vec![("192.168.1.1", Layer::Lan, 1)]),
            dev(2, "laptop", vec![("192.168.1.20", Layer::Lan, 1), ("100.64.0.2", Layer::Tailscale, 2)]),
            dev(3, "phone", vec![("100.64.0.3", Layer::Tailscale, 2)]),
            dev(4, "web-1", vec![("10.0.1.10", Layer::Aws, 4)]),
            Device { id: 5, name: "old nas".into(), saved: true, ..Default::default() },
        ];
        MapData { networks, devices }
    }

    #[test]
    fn internet_hangs_off_the_centre_and_tunnels_win() {
        let net = |id, key: &str, layer, cidr: Option<&str>| Network { id, name: key.into(), layer, cidr: cidr.map(str::to_string), gateway: None, parent: None, key: key.into(), facts: vec![] };
        let addr = |ip: &str, layer, n| Addr { ip: ip.parse().unwrap(), layer, network: Some(n), source: Source::Manual, last_seen: 0 };
        let mut lan = net(1, "lan", Layer::Lan, Some("192.168.1.0/24"));
        lan.gateway = Some("192.168.1.1".parse().unwrap());
        let map = MapData {
            networks: vec![lan, net(2, "tailnet", Layer::Tailscale, Some("100.64.0.0/10")), net(3, "internet", Layer::Internet, None)],
            devices: vec![
                Device { id: 1, name: "router".into(), addrs: vec![addr("192.168.1.1", Layer::Lan, 1)], ..Default::default() },
                Device { id: 2, name: "vps".into(), addrs: vec![addr("2.24.118.14", Layer::Internet, 3)], ..Default::default() },
                Device { id: 3, name: "kvm4".into(), addrs: vec![addr("100.79.32.16", Layer::Tailscale, 2), addr("5.6.7.8", Layer::Internet, 3)], ..Default::default() },
            ],
        };
        let g = build(&map, &GraphOpts::default());
        let hub = g.index_of(NodeRef::Network(3)).unwrap();
        assert_eq!(g.nodes[hub].parent, Some(0), "the internet hub hangs off the gateway");
        assert_eq!(g.nodes[hub].layer, Some(Layer::Internet));
        let vps = g.index_of(NodeRef::Device(2)).unwrap();
        assert_eq!(g.nodes[vps].parent, Some(hub));
        let kvm = g.index_of(NodeRef::Device(3)).unwrap();
        assert_eq!(g.nodes[kvm].parent, g.index_of(NodeRef::Network(2)), "on the tailnet: under the tailnet");
        assert!(!g.overlay.iter().any(|(d, _, _)| *d == kvm), "and no line out to the internet");
    }

    #[test]
    fn this_computer_first_beside_the_gateway() {
        let m = sample();
        let devs = |g: &Graph| g.children(0).into_iter().filter_map(|i| match g.nodes[i].node { NodeRef::Device(d) => Some(d), _ => None }).collect::<Vec<_>>();
        let plain = devs(&build(&m, &GraphOpts::default()));
        let last = *plain.last().unwrap();
        let g = build(&m, &GraphOpts { this_computer: Some(last), ..Default::default() });
        assert_eq!(devs(&g)[0], last, "first on the LAN ring");
        let p = crate::layout::layout(&g, crate::layout::Mode::Radial);
        let me = g.index_of(NodeRef::Device(last)).unwrap();
        let r = |i: usize| (p.pos[i].0.powi(2) + p.pos[i].1.powi(2)).sqrt();
        assert!(g.children(0).iter().all(|&i| r(me) <= r(i) + 0.1), "on the innermost ring");
    }

    #[test]
    fn containers_hang_from_their_server() {
        let mut m = sample();
        let server = Device { id: 6, name: "kvm8".into(), kind: DeviceKind::Server, addrs: vec![Addr { ip: "100.64.0.8".parse().unwrap(), layer: Layer::Tailscale, network: Some(2), source: Source::Tailscale, last_seen: 0 }], ..Default::default() };
        m.devices.push(server.clone());
        let snap = crate::discover::containers::parse_output(&crate::discover::containers::tests::output(), "").unwrap();
        crate::identity::ingest(&mut m, &crate::containers::discovery(&server, &snap), 10);
        let g = build(&m, &GraphOpts::default());
        let hub = g.index_of(NodeRef::Network(m.network_by_key("containers:6").unwrap().id)).unwrap();
        assert_eq!(g.nodes[hub].parent, g.index_of(NodeRef::Device(6)), "the hub hangs from the server");
        assert_eq!(g.children(hub).len(), 5);
        assert!(g.children(hub).iter().all(|&c| g.nodes[c].layer == Some(Layer::Containers)));
        for mode in [crate::layout::Mode::Radial, crate::layout::Mode::BySubnet, crate::layout::Mode::ByNetwork] {
            let p = crate::layout::layout(&g, mode);
            let srv = g.index_of(NodeRef::Device(6)).unwrap();
            assert_ne!(p.pos[srv], (0., 0.), "{mode:?}: the server is placed though it has children");
            let mut seen: Vec<(i32, i32)> = g.children(hub).iter().map(|&c| (p.pos[c].0 as i32, p.pos[c].1 as i32)).collect();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), 5, "{mode:?}: no two containers on the same spot");
        }
        // the layer hidden: neither hub nor containers
        let g = build(&m, &GraphOpts { layers: Layer::ALL.into_iter().filter(|l| *l != Layer::Containers).collect(), ..Default::default() });
        assert!(g.nodes.iter().all(|n| n.layer != Some(Layer::Containers)));
        // a removed, unsaved container is not drawn; when none is left, neither is the hub
        for d in m.devices.iter_mut().filter(|d| d.container_host().is_some()) {
            d.set_fact("state", "removed");
        }
        let g = build(&m, &GraphOpts::default());
        assert!(g.nodes.iter().all(|n| n.layer != Some(Layer::Containers)));
        assert!(g.nodes.iter().all(|n| n.parent.is_none_or(|p| p < g.nodes.len())));
    }

    #[test]
    fn tree_shape() {
        let m = sample();
        let g = build(&m, &GraphOpts::default());
        assert_eq!(g.nodes[0].node, NodeRef::Device(1), "the gateway is the centre");
        let idx = |r| g.index_of(r).unwrap();
        assert_eq!(g.nodes[idx(NodeRef::Device(2))].parent, Some(0));
        assert_eq!(g.nodes[idx(NodeRef::Device(3))].parent, Some(idx(NodeRef::Network(2))));
        assert_eq!(g.nodes[idx(NodeRef::Network(4))].parent, Some(idx(NodeRef::Network(3))));
        assert_eq!(g.nodes[idx(NodeRef::Device(4))].parent, Some(idx(NodeRef::Network(4))));
        assert_eq!(g.nodes[idx(NodeRef::Device(5))].parent, Some(0), "saved device without addresses");
        assert_eq!(g.overlay, vec![(idx(NodeRef::Device(2)), idx(NodeRef::Network(2)), Layer::Tailscale)]);
        assert!(g.index_of(NodeRef::Network(1)).is_none(), "the gateway stands for its LAN");
        // LAN hidden: virtual root, the laptop hangs from the tailnet
        let g = build(&m, &GraphOpts { layers: vec![Layer::Tailscale], ..Default::default() });
        assert_eq!(g.nodes[0].node, NodeRef::Root);
        assert_eq!(g.nodes.iter().filter(|n| matches!(n.node, NodeRef::Device(_))).count(), 3, "laptop, phone, and the saved one");
        assert_eq!(g.nodes[g.index_of(NodeRef::Device(2)).unwrap()].parent, g.index_of(NodeRef::Network(2)));
        assert!(g.overlay.is_empty());
    }
}
