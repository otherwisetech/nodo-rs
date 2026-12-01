# Mensagens do nodo-core (avisos de descoberta, erros do arquivo de mapa, rótulos de exportação).
core.tailscale.not_found = CLI do Tailscale não encontrada. Instale o Tailscale (no macOS o app já a inclui) e tente de novo.
core.tailscale.bad_output = Não foi possível ler o status do Tailscale: {detail}
core.tailscale.failed = O Tailscale não respondeu: {detail}
core.tailscale.timeout = O Tailscale não respondeu em {secs} s.
core.tailscale.not_running = O Tailscale não está conectado (estado: {state}). Abra o Tailscale e conecte-se.
core.aws.not_found = CLI da AWS não encontrada. Instale-a (aws) e configure um perfil com `aws configure sso`.
core.aws.sso_expired = A sessão SSO de "{profile}" expirou. Rode `aws sso login --profile {profile}` num terminal e tente de novo.
core.aws.no_credentials = Sem credenciais para o perfil "{profile}". Configure-o com `aws configure sso --profile {profile}`.
core.aws.denied = Acesso negado (o Nodo só precisa de permissões ec2:Describe*): {detail}
core.aws.failed = Erro da CLI da AWS: {detail}
core.wg.not_found = Ferramentas do WireGuard (wg) não encontradas.
core.wg.needs_root = Ler o WireGuard exige permissões de administrador. Num terminal rode: {command} — e depois importe esse arquivo (Dump do WireGuard…).
core.wg.failed = wg falhou: {detail}
core.arp.failed = Não foi possível ler a tabela de vizinhos: {detail}
core.mdns.failed = A busca mDNS falhou: {detail}
core.ssdp.failed = A busca SSDP falhou: {detail}
core.db.not_database = Este arquivo não é um mapa do Nodo (não é um banco de dados).
core.db.error = Erro no arquivo de mapa: {detail}
core.db.not_nodo = Este banco de dados não é um mapa do Nodo.
core.db.read_only = Não é possível gravar neste mapa: o arquivo ou sua pasta são somente leitura. Nada foi salvo. Verifique as permissões do arquivo, ou se o app de sincronização não o está segurando, e abra-o de novo.
core.db.too_new = Este mapa foi criado por uma versão mais nova do Nodo (formato {version}). Atualize o Nodo para abri-lo.
core.db.corrupt = O arquivo de mapa está danificado: {detail}
core.import.empty = O arquivo está vazio.
core.import.no_columns = Nenhuma coluna de nome, IP ou MAC na linha de cabeçalho.
core.graph.root = Esta rede
core.layer.lan = LAN
core.layer.tailscale = Tailscale
core.layer.aws = AWS
core.layer.wireguard = WireGuard
core.layer.internet = Internet
core.net.internet = Internet / remoto
core.net.vm_bridge = Máquinas virtuais {cidr}
core.vm.guest = VM do {runtime}
core.vm.guest_engine = VM do {runtime} ({engine})
core.svc.status = HTTP {status}
core.svc.keyword_missing = “{keyword}” não encontrado na página
core.svc.resolve = Não foi possível resolver: {detail}
core.svc.no_address = Sem endereço
core.svc.not_http = Não é uma resposta HTTP
core.svc.bad_url = URL inválida
core.svc.bad_target = Esperado host:porta
core.svc.cert_expired = O certificado expirou há {days} dias
core.svc.open = Porta {port} aberta
core.svc.dns_mismatch = Resolve para {got}
core.svc.no_reply = Sem resposta

# Otherwise Hub: Today view and shared registry
core.sync.error = Registro compartilhado: {detail}
core.today.device_down = {name} está fora do ar
core.today.service_down = {name} está fora do ar
core.today.service_slow = {name} está lento ({ms} ms)
core.today.cert_expired = O certificado de {host} expirou
core.today.cert_expiring.one = O certificado de {host} expira amanhã
core.today.cert_expiring.other = O certificado de {host} expira em {n} dias
core.today.cert_item = SSL {host}
core.today.track_in_vigia = Acompanhar no Vigía

# map file location
core.file.same = Esse é o arquivo em que o mapa já está.
core.file.no_folder = A pasta {path} não existe.
core.file.locked = O mapa está aberto no Nodo em {host}. Feche-o lá primeiro (ou use --force).
core.file.io = Não foi possível gravar o arquivo do mapa: {detail}
core.file.cloud_other = uma pasta sincronizada na nuvem

# Containers (Docker over SSH)
core.layer.containers = Contêineres
core.net.containers = Contêineres · {host}
core.containers.no_ssh = ssh não encontrado. Instale o OpenSSH para ler os contêineres.
core.containers.no_address = Este servidor não tem um endereço para conectar.
core.containers.bad_target = “{value}” não pode ser usado como usuário ou servidor SSH.
core.containers.timeout = O servidor não respondeu em {secs} s.
core.containers.auth = O SSH precisa de uma chave que este servidor aceite: o Nodo nunca pede senhas. Verifique se `ssh` para ele funciona num terminal sem senha (uma chave SSH ou o seu agente).
core.containers.host_key = O SSH ainda não conhece a chave deste servidor (ou ela mudou). Conecte-se uma vez por SSH num terminal e aceite-a; depois atualize.
core.containers.unreachable = Não foi possível alcançar o servidor: {detail}
core.containers.no_docker = O Docker não está instalado neste servidor (ou não está no PATH do usuário SSH).
core.containers.permission = O usuário SSH não pode usar o Docker (permissão negada no socket do Docker). Adicione-o ao grupo docker no servidor: {command} — depois saia e entre de novo.
core.containers.daemon_down = O Docker não está em execução neste servidor.
core.containers.ssh_failed = O SSH falhou: {detail}
core.containers.docker_failed = docker ps falhou: {detail}
core.containers.inc_restarting = Reiniciando há {minutes} min
core.containers.inc_unhealthy = Não saudável há {minutes} min
core.containers.inc_loop = Reiniciou {n} vezes em uma hora

# Descobrir serviços
core.hostsvc.auth_no_user = O SSH recusou a chave e {device} não tem usuário SSH, então o ssh usou o seu próprio usuário. Adicione um campo “ssh user” em Editar (por exemplo root ou ubuntu); o Nodo nunca pede senhas.
core.hostsvc.auth_user = O SSH recusou a chave para {user}. Verifique se `ssh {user}@…` funciona num terminal sem senha (uma chave SSH ou seu agente), ou mude o campo “ssh user” em Editar.
