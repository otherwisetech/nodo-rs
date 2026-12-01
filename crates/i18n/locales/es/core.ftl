# Mensajes de nodo-core (avisos de descubrimiento, errores del archivo de mapa, etiquetas de exportación).
core.tailscale.not_found = No se encontró la CLI de Tailscale. Instala Tailscale (en macOS la app la incluye) y vuelve a intentarlo.
core.tailscale.bad_output = No se pudo leer el estado de Tailscale: {detail}
core.tailscale.failed = Tailscale no respondió: {detail}
core.tailscale.timeout = Tailscale no respondió en {secs} s.
core.tailscale.not_running = Tailscale no está conectado (estado: {state}). Abre Tailscale y conéctate.
core.aws.not_found = No se encontró la CLI de AWS. Instálala (aws) y configura un perfil con `aws configure sso`.
core.aws.sso_expired = La sesión SSO de "{profile}" expiró. Ejecuta `aws sso login --profile {profile}` en una terminal y vuelve a intentarlo.
core.aws.no_credentials = No hay credenciales para el perfil "{profile}". Configúralo con `aws configure sso --profile {profile}`.
core.aws.denied = Acceso denegado (Nodo solo necesita permisos ec2:Describe*): {detail}
core.aws.failed = Error de la CLI de AWS: {detail}
core.wg.not_found = No se encontraron las herramientas de WireGuard (wg).
core.wg.needs_root = Leer WireGuard requiere permisos de administrador. En una terminal ejecuta: {command} — y luego importa ese archivo (Volcado de WireGuard…).
core.wg.failed = wg falló: {detail}
core.arp.failed = No se pudo leer la tabla de vecinos: {detail}
core.mdns.failed = Falló la búsqueda mDNS: {detail}
core.ssdp.failed = Falló la búsqueda SSDP: {detail}
core.db.not_database = Este archivo no es un mapa de Nodo (no es una base de datos).
core.db.error = Error del archivo de mapa: {detail}
core.db.not_nodo = Esta base de datos no es un mapa de Nodo.
core.db.read_only = No se puede escribir en este mapa: el archivo o su carpeta son de solo lectura. No se guardó nada. Revisa los permisos del archivo, o que la app de sincronización no lo esté reteniendo, y ábrelo de nuevo.
core.db.too_new = Este mapa lo creó una versión más nueva de Nodo (formato {version}). Actualiza Nodo para abrirlo.
core.db.corrupt = El archivo de mapa está dañado: {detail}
core.import.empty = El archivo está vacío.
core.import.no_columns = No hay columna de nombre, IP o MAC en la fila de encabezado.
core.graph.root = Esta red
core.layer.lan = LAN
core.layer.tailscale = Tailscale
core.layer.aws = AWS
core.layer.wireguard = WireGuard
core.layer.internet = Internet
core.net.internet = Internet / remoto
core.net.vm_bridge = Máquinas virtuales {cidr}
core.vm.guest = VM de {runtime}
core.vm.guest_engine = VM de {runtime} ({engine})
core.svc.status = HTTP {status}
core.svc.keyword_missing = No aparece «{keyword}» en la página
core.svc.resolve = No se puede resolver: {detail}
core.svc.no_address = Sin dirección
core.svc.not_http = No es una respuesta HTTP
core.svc.bad_url = URL no válida
core.svc.bad_target = Se esperaba host:puerto
core.svc.cert_expired = El certificado caducó hace {days} días
core.svc.open = Puerto {port} abierto
core.svc.dns_mismatch = Resuelve a {got}
core.svc.no_reply = Sin respuesta

# Otherwise Hub: Today view and shared registry
core.sync.error = Registro compartido: {detail}
core.today.device_down = {name} está caído
core.today.service_down = {name} está caído
core.today.service_slow = {name} está lento ({ms} ms)
core.today.cert_expired = El certificado de {host} venció
core.today.cert_expiring.one = El certificado de {host} vence mañana
core.today.cert_expiring.other = El certificado de {host} vence en {n} días
core.today.cert_item = SSL {host}
core.today.track_in_vigia = Seguirlo en Vigía

# map file location
core.file.same = Ese es el archivo en el que ya está el mapa.
core.file.no_folder = La carpeta {path} no existe.
core.file.locked = El mapa está abierto en Nodo en {host}. Ciérralo allí primero (o usa --force).
core.file.io = No se pudo escribir el archivo del mapa: {detail}
core.file.cloud_other = una carpeta sincronizada en la nube

# Containers (Docker over SSH)
core.layer.containers = Contenedores
core.net.containers = Contenedores · {host}
core.containers.no_ssh = No se encontró ssh. Instala OpenSSH para leer los contenedores.
core.containers.no_address = Este servidor no tiene una dirección a la que conectarse.
core.containers.bad_target = “{value}” no sirve como usuario o servidor SSH.
core.containers.timeout = El servidor no respondió en {secs} s.
core.containers.auth = SSH necesita una llave que este servidor acepte: Nodo nunca pide contraseñas. Comprueba que `ssh` a él funcione desde una terminal sin contraseña (una llave SSH o tu agente).
core.containers.host_key = SSH aún no conoce la llave de este servidor (o cambió). Conéctate una vez por SSH desde una terminal y acéptala; luego actualiza.
core.containers.unreachable = No se pudo llegar al servidor: {detail}
core.containers.no_docker = Docker no está instalado en este servidor (o no está en el PATH del usuario SSH).
core.containers.permission = El usuario SSH no puede usar Docker (permiso denegado en el socket de Docker). Agrégalo al grupo docker en el servidor: {command} — luego cierra sesión y vuelve a entrar.
core.containers.daemon_down = Docker no está corriendo en este servidor.
core.containers.ssh_failed = SSH falló: {detail}
core.containers.docker_failed = docker ps falló: {detail}
core.containers.inc_restarting = Reiniciándose desde hace {minutes} min
core.containers.inc_unhealthy = No saludable desde hace {minutes} min
core.containers.inc_loop = Se reinició {n} veces en una hora

# Descubrir servicios
core.hostsvc.auth_no_user = SSH rechazó la llave y {device} no tiene usuario SSH, así que ssh usó tu propio usuario. Agrega un campo “ssh user” en Editar (por ejemplo root o ubuntu); Nodo nunca pide contraseñas.
core.hostsvc.auth_user = SSH rechazó la llave para {user}. Comprueba que `ssh {user}@…` funcione desde una terminal sin contraseña (una llave SSH o tu agente), o cambia el campo “ssh user” en Editar.
