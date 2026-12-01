# Messages from nodo-core (discovery notes, map file errors, export labels).
core.tailscale.not_found = Tailscale CLI not found. Install Tailscale (on macOS the app includes it) and try again.
core.tailscale.bad_output = Could not read Tailscale's status: {detail}
core.tailscale.failed = Tailscale did not answer: {detail}
core.tailscale.timeout = Tailscale did not answer within {secs} s.
core.tailscale.not_running = Tailscale is not connected (state: {state}). Open Tailscale and connect.
core.aws.not_found = AWS CLI not found. Install it (aws) and set up a profile with `aws configure sso`.
core.aws.sso_expired = The SSO session for "{profile}" has expired. Run `aws sso login --profile {profile}` in a terminal, then try again.
core.aws.no_credentials = No credentials for profile "{profile}". Set it up with `aws configure sso --profile {profile}`.
core.aws.denied = Access denied (Nodo only needs ec2:Describe* permissions): {detail}
core.aws.failed = AWS CLI error: {detail}
core.wg.not_found = WireGuard tools (wg) not found.
core.wg.needs_root = Reading WireGuard needs administrator rights. In a terminal run: {command} — then import that file (WireGuard dump…).
core.wg.failed = wg failed: {detail}
core.arp.failed = Could not read the neighbour table: {detail}
core.mdns.failed = mDNS browse failed: {detail}
core.ssdp.failed = SSDP search failed: {detail}
core.db.not_database = This file is not a Nodo map (not a database).
core.db.error = Map file error: {detail}
core.db.not_nodo = This database is not a Nodo map.
core.db.read_only = This map can't be written: the file or its folder is read-only. Nothing was saved. Check the file's permissions, or that the sync app isn't holding it, and open it again.
core.db.too_new = This map was made by a newer version of Nodo (format {version}). Update Nodo to open it.
core.db.corrupt = The map file is damaged: {detail}
core.import.empty = The file is empty.
core.import.no_columns = No name, IP or MAC column found in the header row.
core.graph.root = This network
core.layer.lan = LAN
core.layer.tailscale = Tailscale
core.layer.aws = AWS
core.layer.wireguard = WireGuard
core.layer.internet = Internet
core.net.internet = Internet / remote
core.net.vm_bridge = Virtual machines {cidr}
core.vm.guest = {runtime} VM
core.vm.guest_engine = {runtime} VM ({engine})
core.svc.status = HTTP {status}
core.svc.keyword_missing = “{keyword}” not found in the page
core.svc.resolve = Can't resolve: {detail}
core.svc.no_address = No address
core.svc.not_http = Not an HTTP answer
core.svc.bad_url = Not a valid URL
core.svc.bad_target = Expected host:port
core.svc.cert_expired = Certificate expired {days} days ago
core.svc.open = Port {port} open
core.svc.dns_mismatch = Resolved to {got}
core.svc.no_reply = No reply

# Otherwise Hub: Today view and shared registry
core.sync.error = Shared registry: {detail}
core.today.device_down = {name} is down
core.today.service_down = {name} is down
core.today.service_slow = {name} is slow ({ms} ms)
core.today.cert_expired = The certificate of {host} has expired
core.today.cert_expiring.one = The certificate of {host} expires tomorrow
core.today.cert_expiring.other = The certificate of {host} expires in {n} days
core.today.cert_item = SSL {host}
core.today.track_in_vigia = Track it in Vigía

# map file location
core.file.same = That is the file the map is already in.
core.file.no_folder = The folder {path} does not exist.
core.file.locked = The map is open in Nodo on {host}. Close it there first (or pass --force).
core.file.io = Could not write the map file: {detail}
core.file.cloud_other = a cloud-synced folder

# Containers (Docker over SSH)
core.layer.containers = Containers
core.net.containers = Containers · {host}
core.containers.no_ssh = ssh not found. Install OpenSSH to read containers.
core.containers.no_address = This server has no address to connect to.
core.containers.bad_target = “{value}” can’t be used as an SSH user or host.
core.containers.timeout = The server did not answer within {secs} s.
core.containers.auth = SSH needs a key this server accepts: Nodo never asks for passwords. Check that `ssh` to it works from a terminal without a password (an SSH key or your agent).
core.containers.host_key = SSH doesn’t know this server’s key yet (or it changed). Connect once from a terminal with SSH and accept it, then refresh.
core.containers.unreachable = Can’t reach the server: {detail}
core.containers.no_docker = Docker is not installed on this server (or not on the SSH user’s PATH).
core.containers.permission = The SSH user can’t use Docker (permission denied on the Docker socket). Add it to the docker group on the server: {command} — then log out and back in.
core.containers.daemon_down = Docker is not running on this server.
core.containers.ssh_failed = SSH failed: {detail}
core.containers.docker_failed = docker ps failed: {detail}
core.containers.inc_restarting = Restarting for {minutes} min
core.containers.inc_unhealthy = Unhealthy for {minutes} min
core.containers.inc_loop = Restarted {n} times within an hour

# Discover services
core.hostsvc.auth_no_user = SSH refused the key, and {device} has no SSH user set, so ssh used your own user name. Add an “ssh user” field in Edit (for example root or ubuntu); Nodo never asks for passwords.
core.hostsvc.auth_user = SSH refused the key for {user}. Check that `ssh {user}@…` works from a terminal without a password (an SSH key or your agent), or change the “ssh user” field in Edit.
