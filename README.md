# NetherBoost — site oficial

Site do projeto NetherBoost, com backend em Rust (Axum), feed de Releases do GitHub atualizado automaticamente e uma seção de dicas para administração de servidores Minecraft.

## O que está em Rust

- Servidor HTTP e roteamento com Axum.
- API JSON para releases, versões e dicas.
- Consulta periódica à API oficial de Releases do GitHub (intervalo de 60 segundos).
- Cache em memória do feed para que a página continue respondendo entre consultas.
- Configuração por variáveis de ambiente e logs estruturados.

O HTML, CSS e um pequeno JavaScript são usados para apresentação e interações no navegador. O JavaScript não acessa o GitHub diretamente: ele consulta a API do próprio servidor Rust.

## Requisitos

- Rust estável (1.85 ou mais recente; recomendado instalar a versão stable atual pelo rustup).
- Cargo.

## Rodar localmente

```bash
# Linux / macOS
cp .env.example .env
set -a && . ./.env && set +a
cargo run
```

No Windows PowerShell, defina as variáveis manualmente:

```powershell
$env:BIND_ADDR = "127.0.0.1:3000"
$env:GITHUB_REPOSITORY = "seu-usuario/seu-repositorio"
cargo run
```

Abra `http://127.0.0.1:3000`.

## Ativar atualizações automáticas

Defina `GITHUB_REPOSITORY` com o formato `owner/repository`:

```bash
GITHUB_REPOSITORY=seu-usuario/NetherBoost
```

O servidor consulta `https://api.github.com/repos/owner/repository/releases?per_page=10` a cada 60 segundos. Quando uma nova GitHub Release pública for criada, ela aparece no painel de atualizações do site após a próxima consulta.

`GITHUB_TOKEN` é opcional. Para um repositório público, o site funciona sem token; para um repositório privado, use um token com apenas as permissões necessárias e mantenha-o como secret do serviço de hospedagem. **Nunca coloque o token no código, no `.env` enviado ao GitHub ou no frontend.**

Sem `GITHUB_REPOSITORY`, o site informa que o feed está em modo local e não inventa atualizações.

## Endpoints

| Endpoint | Função |
|---|---|
| `/` | Página principal |
| `/api/updates` | Últimas Releases e assets públicos do GitHub |
| `/api/versions` | Versões conhecidas do projeto e seus estados declarados |
| `/api/tips` | Dicas para administração do servidor |
| `/api/status` | Estado do site e conexão do feed |

## Docker

```bash
docker compose up --build -d
```

Edite `docker-compose.yml` para definir `GITHUB_REPOSITORY`. Não adicione tokens diretamente ao arquivo versionado.

## Publicar no GitHub

1. Crie um repositório vazio no GitHub.
2. Extraia estes arquivos e faça o primeiro commit.
3. Configure `GITHUB_REPOSITORY` no serviço onde o site será executado.
4. Use o `Dockerfile` para publicar em uma hospedagem que execute containers ou rode `cargo run --release` em uma máquina com Rust.

GitHub Pages hospeda arquivos estáticos, mas não executa este backend Rust. Para manter o feed conectado ao GitHub, hospede o backend em um serviço que execute o binário/container; o repositório GitHub continua sendo o local do código-fonte.

## Personalização

- Conteúdo das dicas e versões: `src/content.rs`.
- Integração com Releases: `src/github.rs`.
- Rotas, cache e servidor: `src/main.rs`.
- Estrutura da página: `static/index.html`.
- Identidade visual: `static/styles.css`.
- Interações do navegador: `static/app.js`.

## Transparência sobre as versões

A seção de versões apresenta os números registrados no histórico do projeto, mas os pacotes anteriores foram identificados como prévias técnicas e não como builds validados em servidores reais. A página evita declarar compatibilidade testada ou ganhos garantidos sem medições correspondentes.

## Licença

MIT. Consulte `LICENSE`.
