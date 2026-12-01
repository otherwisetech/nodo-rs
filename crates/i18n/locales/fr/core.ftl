# Messages de nodo-core (notes de découverte, erreurs du fichier de carte, libellés d'export).
core.tailscale.not_found = CLI Tailscale introuvable. Installez Tailscale (sur macOS l'app l'inclut) puis réessayez.
core.tailscale.bad_output = Impossible de lire l'état de Tailscale : {detail}
core.tailscale.failed = Tailscale n'a pas répondu : {detail}
core.tailscale.timeout = Tailscale n'a pas répondu en {secs} s.
core.tailscale.not_running = Tailscale n'est pas connecté (état : {state}). Ouvrez Tailscale et connectez-vous.
core.aws.not_found = CLI AWS introuvable. Installez-la (aws) et configurez un profil avec `aws configure sso`.
core.aws.sso_expired = La session SSO de « {profile} » a expiré. Lancez `aws sso login --profile {profile}` dans un terminal, puis réessayez.
core.aws.no_credentials = Aucun identifiant pour le profil « {profile} ». Configurez-le avec `aws configure sso --profile {profile}`.
core.aws.denied = Accès refusé (Nodo n'a besoin que des droits ec2:Describe*) : {detail}
core.aws.failed = Erreur de la CLI AWS : {detail}
core.wg.not_found = Outils WireGuard (wg) introuvables.
core.wg.needs_root = Lire WireGuard demande les droits administrateur. Dans un terminal, lancez : {command} — puis importez ce fichier (Dump WireGuard…).
core.wg.failed = wg a échoué : {detail}
core.arp.failed = Impossible de lire la table des voisins : {detail}
core.mdns.failed = La recherche mDNS a échoué : {detail}
core.ssdp.failed = La recherche SSDP a échoué : {detail}
core.db.not_database = Ce fichier n'est pas une carte Nodo (ce n'est pas une base de données).
core.db.error = Erreur du fichier de carte : {detail}
core.db.not_nodo = Cette base de données n'est pas une carte Nodo.
core.db.read_only = Impossible d’écrire dans cette carte : le fichier ou son dossier est en lecture seule. Rien n’a été enregistré. Vérifiez les autorisations du fichier, ou que l’app de synchronisation ne le retient pas, puis rouvrez-la.
core.db.too_new = Cette carte vient d'une version plus récente de Nodo (format {version}). Mettez Nodo à jour pour l'ouvrir.
core.db.corrupt = Le fichier de carte est endommagé : {detail}
core.import.empty = Le fichier est vide.
core.import.no_columns = Aucune colonne nom, IP ou MAC dans la ligne d'en-tête.
core.graph.root = Ce réseau
core.layer.lan = LAN
core.layer.tailscale = Tailscale
core.layer.aws = AWS
core.layer.wireguard = WireGuard
core.layer.internet = Internet
core.net.internet = Internet / distant
core.net.vm_bridge = Machines virtuelles {cidr}
core.vm.guest = VM {runtime}
core.vm.guest_engine = VM {runtime} ({engine})
core.svc.status = HTTP {status}
core.svc.keyword_missing = « {keyword} » absent de la page
core.svc.resolve = Résolution impossible : {detail}
core.svc.no_address = Aucune adresse
core.svc.not_http = Pas une réponse HTTP
core.svc.bad_url = URL non valide
core.svc.bad_target = host:port attendu
core.svc.cert_expired = Le certificat a expiré il y a {days} jours
core.svc.open = Port {port} ouvert
core.svc.dns_mismatch = Résout en {got}
core.svc.no_reply = Pas de réponse

# Otherwise Hub: Today view and shared registry
core.sync.error = Registre partagé : {detail}
core.today.device_down = {name} est hors ligne
core.today.service_down = {name} est hors service
core.today.service_slow = {name} est lent ({ms} ms)
core.today.cert_expired = Le certificat de {host} a expiré
core.today.cert_expiring.one = Le certificat de {host} expire demain
core.today.cert_expiring.other = Le certificat de {host} expire dans {n} jours
core.today.cert_item = SSL {host}
core.today.track_in_vigia = Le suivre dans Vigía

# map file location
core.file.same = C’est déjà le fichier de la carte.
core.file.no_folder = Le dossier {path} n’existe pas.
core.file.locked = La carte est ouverte dans Nodo sur {host}. Fermez-la d’abord là-bas (ou utilisez --force).
core.file.io = Impossible d’écrire le fichier de la carte : {detail}
core.file.cloud_other = un dossier synchronisé dans le cloud

# Containers (Docker over SSH)
core.layer.containers = Conteneurs
core.net.containers = Conteneurs · {host}
core.containers.no_ssh = ssh introuvable. Installez OpenSSH pour lire les conteneurs.
core.containers.no_address = Ce serveur n’a pas d’adresse à laquelle se connecter.
core.containers.bad_target = « {value} » ne peut pas servir d’utilisateur ou d’hôte SSH.
core.containers.timeout = Le serveur n’a pas répondu en {secs} s.
core.containers.auth = SSH a besoin d’une clé acceptée par ce serveur : Nodo ne demande jamais de mot de passe. Vérifiez que `ssh` vers lui fonctionne dans un terminal sans mot de passe (une clé SSH ou votre agent).
core.containers.host_key = SSH ne connaît pas encore la clé de ce serveur (ou elle a changé). Connectez-vous une fois en SSH depuis un terminal et acceptez-la, puis actualisez.
core.containers.unreachable = Serveur injoignable : {detail}
core.containers.no_docker = Docker n’est pas installé sur ce serveur (ou pas dans le PATH de l’utilisateur SSH).
core.containers.permission = L’utilisateur SSH ne peut pas utiliser Docker (permission refusée sur le socket Docker). Ajoutez-le au groupe docker sur le serveur : {command} — puis déconnectez-vous et reconnectez-vous.
core.containers.daemon_down = Docker ne tourne pas sur ce serveur.
core.containers.ssh_failed = Échec de SSH : {detail}
core.containers.docker_failed = Échec de docker ps : {detail}
core.containers.inc_restarting = Redémarre depuis {minutes} min
core.containers.inc_unhealthy = En mauvaise santé depuis {minutes} min
core.containers.inc_loop = A redémarré {n} fois en une heure

# Découvrir les services
core.hostsvc.auth_no_user = SSH a refusé la clé et {device} n’a pas d’utilisateur SSH : ssh a donc pris votre propre nom d’utilisateur. Ajoutez un champ « ssh user » dans Modifier (par exemple root ou ubuntu) ; Nodo ne demande jamais de mot de passe.
core.hostsvc.auth_user = SSH a refusé la clé pour {user}. Vérifiez que `ssh {user}@…` fonctionne depuis un terminal sans mot de passe (une clé SSH ou votre agent), ou changez le champ « ssh user » dans Modifier.
