# A linha de comando nodo.
cli.usage = nodo — os mapas de rede do Nodo no terminal (somente leitura, salvo --save)\n\nUso:\n  nodo list [--map ARQUIVO] [--json]          dispositivos de um mapa\n  nodo show <dispositivo> [--map ARQUIVO] [--json] um dispositivo (id, nome, IP, MAC ou nome de host) com seu histórico\n  nodo scan [--passive] [--tailscale] [--wireguard] [--aws PERFIL [--region R]…] [--json] [--save] [--map ARQUIVO]\n                                              descobrir agora (passivo por padrão: tabela de vizinhos, mDNS, SSDP); --save grava no mapa\n  nodo export <svg|pdf|mermaid|csv|json> [--layout radial|subnet|network] [-o ARQUIVO] [--map ARQUIVO]\n  nodo today [--map ARQUIVO] [--json]      o que precisa de atenção (dispositivos e serviços fora do ar, certificados expirando)\n  nodo sync [--map ARQUIVO]                publica dispositivos salvos e locais no registro compartilhado (se ativo no Otherwise Hub)\n  nodo mcp [--map ARQUIVO] [--allow-writes | --propose PASTA]  servidor MCP via stdin/stdout (somente leitura; --propose deixa as mudanças como propostas para o app)\n                                              exporta o grafo ou o inventário\n  nodo maps                                   mapas abertos recentemente\n  nodo map move <ORIGEM> <DESTINO> [--force] move um mapa com segurança (copia, verifica e só então apaga o original)\n  nodo services [list] [--json]           serviços monitorados com disponibilidade (24 h / 7 d / 30 d)\n  nodo services add <http|tcp|dns|icmp> <alvo> [--name N] [--device D] [--interval S] [--keyword K] [--expect CÓDIGO] [--slow MS] [--cert-days N]\n  nodo services check [id | nome] [--json] verifica agora (sai com 1 se algum falhar)\n  nodo containers [dispositivo] [--json] [--save]   os contêineres Docker de um servidor via SSH, somente leitura (todos com Contêineres ativado se nenhum for indicado)\n  nodo discover-services <dispositivo> [--user U] [--dry-run] [--json]   entra por SSH (somente leitura) e guarda o que o dispositivo roda como seus serviços: portas, contêineres, serviços do sistema; --user também salva seu usuário SSH\n\nSem --map, usa o último mapa aberto.
cli.err.needs_value = {flag} precisa de um valor
cli.err.no_map = Nenhum mapa indicado e nenhum recente. Use --map ARQUIVO ou abra um antes no app Nodo.
cli.err.no_device = Nenhum dispositivo corresponde a "{query}".
cli.err.ambiguous = "{query}" corresponde a {n} dispositivos; use o id, IP ou MAC.
cli.err.show_needs = Qual dispositivo? nodo show <id | nome | IP | MAC>
cli.err.unknown = Comando desconhecido "{command}". Rode nodo --help.
cli.list.header = {map} — {n} dispositivos
cli.col.name = NOME
cli.col.type = TIPO
cli.col.seen = VISTO
cli.col.vendor = fabricante
cli.col.hostname = nome de host
cli.col.os = SO
cli.col.model = modelo
cli.col.owner = responsável
cli.col.location = local
cli.col.tags = etiquetas
cli.col.service = serviço
cli.col.notes = notas
cli.scan.passive = Escutando por alguns segundos (tabela de vizinhos, mDNS, SSDP)…
cli.scan.saved = Gravado em {map}: {new} novos, {updated} atualizados.
cli.err.format = Formato de exportação desconhecido "{format}": use svg, pdf, mermaid, csv ou json.
cli.col.kind = TIPO
cli.col.target = ALVO
cli.col.uptime = DISPONIBILIDADE 24h / 7d / 30d
cli.svc.add_needs = Uso: nodo services add <http|tcp|dns|icmp> <alvo>
cli.svc.added = Serviço {id} adicionado: {name}
cli.svc.none = Esse serviço não existe.
cli.svc.cert = (certificado: {days} d)

# Otherwise Hub: Today view, shared registry, MCP
cli.today.none = Nada precisa de atenção.
cli.sync.off = O registro compartilhado está desativado. Ative-o no Otherwise Hub.
cli.sync.done = Registro compartilhado: {pushed} enviados, {unlinked} desvinculados.
cli.map.needs = Uso: nodo map move <origem> <destino> [--force]
cli.map.moved = Movido {from} → {to}

# trabalho em segundo plano (Otherwise Helper)
cli.bg.monitor_label = Monitor de dispositivos e serviços
cli.bg.unknown_job = Trabalho em segundo plano desconhecido
cli.bg.failed = não foi possível ler o mapa: {error}
cli.bg.device_down = {device} está fora do ar
cli.bg.device_up = {device} voltou ao ar
cli.bg.service_down = {service} está falhando
cli.bg.service_up = {service} voltou a funcionar
cli.bg.down_status.one = {n} fora do ar
cli.bg.down_status.other = {n} fora do ar
cli.bg.up_status.one = {n} no ar
cli.bg.up_status.other = todos os {n} no ar

# containers
cli.containers.none = Nenhum servidor tem Contêineres ativado. Indique um: nodo containers <dispositivo>, ou ative no app (painel lateral → Contêineres).
cli.containers.header.one = {server} — {n} contêiner
cli.containers.header.other = {server} — {n} contêineres
cli.containers.col_state = ESTADO
cli.containers.col_health = SAÚDE
cli.containers.col_memory = MEMÓRIA
cli.containers.col_image = IMAGEM

# Descobrir serviços (SSH, somente leitura)
cli.hostsvc.needs = Qual dispositivo? nodo discover-services <id | nome | IP> [--user U]
cli.hostsvc.header = {name} ({host}) {os}
cli.hostsvc.units = Serviços do sistema: {list}
cli.hostsvc.containers.one = Docker: {n} contêiner ({running} rodando), na camada Contêineres
cli.hostsvc.containers.other = Docker: {n} contêineres ({running} rodando), na camada Contêineres
cli.hostsvc.saved = Salvo em {map}: {new} novos, {gone} sumiram.
cli.hostsvc.kind_set = O tipo era Desconhecido: agora é Servidor.
cli.hostsvc.dry_run = Não salvo (--dry-run).
