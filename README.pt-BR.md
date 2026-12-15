<h1 align="center">Laravel para Rust + Vue Starter Kit</h1>

<p align="center">
<a href="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml"><img src="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml/badge.svg" alt="Status do CI"></a>
<a href="https://laravel.com/rust/docs"><img src="https://img.shields.io/badge/Laravel%20for%20Rust-0.3-F9322C" alt="Laravel para Rust 0.3"></a>
<a href="https://vuejs.org"><img src="https://img.shields.io/badge/Vue-3-42B883" alt="Vue 3"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Licença MIT"></a>
</p>

<p align="center">
<a href="README.md">🇺🇸 English</a> ·
<strong>🇧🇷 Português</strong> ·
<a href="README.es.md">🇪🇸 Español</a> ·
<a href="README.ru.md">🇷🇺 Русский</a> ·
<a href="README.zh-CN.md">🇨🇳 简体中文</a>
</p>

| Login | Dashboard | Usuários |
| --- | --- | --- |
| ![A página de login](.github/screenshots/login.png) | ![O dashboard](.github/screenshots/dashboard.png) | ![A lista de usuários](.github/screenshots/users.png) |

## Introdução

Este starter kit é um ponto de partida moderno para criar aplicações [Laravel para Rust](https://laravel.com/rust) com frontend em Vue usando o [Inertia](https://inertiajs.com). Ele traz a página de login, um dashboard e um CRUD completo de usuários, para o seu primeiro commit já ser sobre a sua aplicação.

Com o Inertia você cria uma aplicação Vue de página única usando rotas e handlers clássicos no servidor. Você escreve as rotas, a validação e as consultas em Rust, e cada handler renderiza uma página Vue com as props de que ela precisa. Não há uma API separada para manter.

O kit usa Vue 3 com a Composition API, TypeScript, Tailwind CSS e a biblioteca de componentes [shadcn-vue](https://www.shadcn-vue.com). Os layouts, os componentes e o tema vêm do [starter kit Vue](https://github.com/laravel/vue-starter-kit) oficial do Laravel para PHP, adaptados à aplicação que o `laravel new --rust` cria.

> [!NOTE]
> Este é um projeto da comunidade. Não tem vínculo com a Laravel nem o endosso dela. O Laravel para Rust está em beta (0.x), então as APIs podem mudar entre versões.

## O Que Está Incluído

- **Autenticação.** Login com "lembrar de mim", logout e limite de tentativas erradas. Não há página pública de cadastro: as contas são criadas na tela de usuários.
- **Dashboard.** Totais de usuários e as contas mais recentes.
- **CRUD de usuários.** Lista com busca e paginação, criar, editar com nova senha opcional e excluir com confirmação.
- **Configurações.** Perfil, senha e aparência (claro, escuro ou do sistema).
- **Layouts.** Sidebar ou header para a aplicação, e simples, card ou dividido para as páginas de autenticação.
- **Testes e CI.** 28 testes e um workflow do GitHub Actions que roda lint, checagem de tipos, build e testes a cada push na `main` e a cada pull request.

| Camada | Ferramentas |
| --- | --- |
| Backend | [Laravel para Rust](https://laravel.com/rust/docs) 0.3, PostgreSQL |
| Frontend | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Ferramentas | Vite Plus, `vue-tsc`, Clippy, rustfmt, GitHub Actions |

## Como Começar

### Pré-requisitos

Você precisa do [Rust](https://rustup.rs) 1.99 ou mais novo, do [Node.js](https://nodejs.org) (22.18, 24.11, ou 26 e mais novos), de um servidor [PostgreSQL](https://www.postgresql.org) rodando e da CLI do Laravel. Instale a CLI no macOS ou no Linux:

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

No Windows, use o instalador do PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Abra um terminal novo e confira se `laravel --version` mostra `Laravel CLI`.

> [!IMPORTANT]
> O [Laravel Herd](https://herd.laravel.com) e o instalador via Composer trazem um comando `laravel` próprio. Se `laravel --version` mostrar `Laravel Installer`, os comandos abaixo falham com `There are no commands defined in the "key" namespace`. Coloque `~/.laravel/bin` antes no seu `PATH`, ou dispense a CLI: troque `laravel <comando>` por `cargo run -- <comando>`, e `laravel dev` por `npm run dev`.

### Instalação

Clone o repositório, instale as dependências do frontend, crie o arquivo `.env` e a chave da aplicação, prepare o banco e suba o servidor, o worker de filas e o Vite juntos:

```shell
git clone https://github.com/HenriqueMoura/laravel-rust-starter-kit.git meu-app
cd meu-app

npm install
cp .env.example .env
laravel key:generate
laravel migrate
laravel db:seed
laravel dev
```

Abra <http://127.0.0.1:8000> e entre com a conta criada pelo seeder:

| E-mail | Senha |
| --- | --- |
| `test@example.com` | `password` |

A primeira compilação constrói o framework e leva alguns minutos. As seguintes são incrementais.

### Configuração

- **Banco de dados.** O `.env.example` conecta em `postgres://postgres@127.0.0.1/laravel`. Troque o `DATABASE_URL` no seu `.env` quando o servidor usar outro usuário, senha ou porta. O `laravel migrate` cria o banco quando ele não existe.
- **Porta.** Se a porta 8000 estiver ocupada, defina `SERVER_PORT` e `APP_URL` no seu `.env`.
- **Dados de exemplo.** O seeder também cria 24 usuários de exemplo, para a lista e a paginação terem dados. Remova essa linha em `database/seeders/mod.rs` quando não quiser.

## Desenvolvimento

O `laravel dev` roda o servidor, o worker de filas e o Vite com hot reload, e reinicia o servidor quando o código Rust muda.

| Comando | O que faz |
| --- | --- |
| `laravel dev` | Roda o servidor, o worker de filas e o Vite juntos |
| `laravel route:list` | Lista as rotas da aplicação |
| `laravel list` | Lista todos os comandos disponíveis |
| `cargo test` | Roda os testes |
| `cargo clippy --all-targets` | Analisa o código Rust (lint) |
| `cargo fmt` | Formata o código Rust |
| `npm run types:check` | Checa os tipos do frontend |
| `npm run check` | Roda o lint do frontend e confere a formatação (`npm run check:fix` corrige) |
| `npm run build` | Gera os assets do frontend para produção |

## Testes

Os testes enviam requisições reais pela aplicação e cobrem a autenticação, o dashboard, o CRUD de usuários e as páginas de configurações:

```shell
cargo test
```

Os testes precisam do servidor PostgreSQL do seu `.env`. Cada teste roda em uma cópia própria do banco e é desfeito no final, então os seus dados de desenvolvimento ficam intactos. Para rodar um arquivo ou um teste só, filtre pelo nome, como `cargo test --test users` ou `cargo test users_can_log_in`.

## Estrutura do Projeto

```
src/
├── app.rs                    # Guard de autenticação, rotas, middleware
├── routes/web.rs             # As rotas de todas as páginas
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: props compartilhadas com todas as páginas
│   └── toast.rs              # Envia um aviso (toast) para a próxima página
└── models/user.rs            # O model User e a factory dele

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # A conta de teste e os usuários de exemplo

resources/js/
├── app.ts                    # Entrada do Inertia: escolhe o layout de cada página
├── routes.ts                 # Funções com as URLs das rotas do web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout e as variações deles
├── components/               # Componentes da aplicação; components/ui guarda o shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Utilitários
└── types/                    # Tipos TypeScript compartilhados

tests/                        # sessions, dashboard, users, settings
```

## Adicionando um Recurso

As telas de usuários são o modelo a copiar. Para um recurso `posts`:

1. **Migration.** Rode `laravel make:migration create_posts_table` e descreva a tabela no arquivo novo.
2. **Model.** Crie `src/models/post.rs` com uma struct `#[model]` e exporte em `src/models/mod.rs`.
3. **Handlers.** Copie `src/http/handlers/users.rs` para `posts.rs`, com `index`, `create`, `store`, `edit`, `update` e `destroy`, e registre em `src/http/handlers/mod.rs`.
4. **Rotas.** Adicione `resource!(posts).except([Action::Show]);` dentro do grupo autenticado em `src/routes/web.rs`.
5. **Páginas.** Copie `resources/js/pages/users/` para `pages/posts/`, adicione as URLs em `resources/js/routes.ts` e o link em `mainNavItems`, no `resources/js/components/AppSidebar.vue`.
6. **Testes.** Copie `tests/users.rs` para `tests/posts.rs`.

## Personalização

### Layout da Aplicação

A aplicação usa o layout com sidebar. Para o layout com header, troque o import em `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

A sidebar tem três variações: `inset` (a padrão aqui), `sidebar` e `floating`. Defina no `<Sidebar>` em `resources/js/components/AppSidebar.vue`.

### Layout de Autenticação

A página de login usa o layout simples. Para o layout card ou dividido, troque o import em `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

### Componentes

Adicione mais componentes do shadcn-vue com a CLI deles:

```shell
npx shadcn-vue@latest add switch
```

No momento, a CLI escreve `import { cn } from "cn"` nos componentes novos e adiciona um pacote `cn`. Troque o import para `@/lib/utils` e remova `cn` do `package.json`.

### Banco de Dados

O kit usa PostgreSQL, o padrão do framework. Para rodar sem servidor de banco, troque para SQLite:

1. Substitua a feature `database-postgres` no `Cargo.toml` por `database-sqlite`.
2. Defina `DB_CONNECTION=sqlite` e `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` no seu `.env`.
3. Atualize a conexão padrão em `src/config/database.rs`.
4. Remova o serviço do Postgres em `.github/workflows/ci.yml`.

Com MySQL é igual, usando a feature `database-mysql`. Veja o [guia de banco de dados](https://laravel.com/rust/docs/database).

### Autorização

Todo usuário logado pode criar, editar e excluir usuários, menos a própria conta. Para restringir, adicione um papel ao `User` e uma [policy](https://laravel.com/rust/docs/authorization).

## Deploy

A aplicação compila para um único binário. Compile em modo release e gere os assets do frontend junto:

```shell
cargo build --release
npm run build
```

O Cargo grava o binário em `target/release/laravel-rust-starter-kit`. No servidor, mantenha `public/`, `resources/views/` e `storage/` ao lado dele, defina `APP_ENV=production` e `APP_DEBUG=false`, e rode as migrations com `migrate --force` a cada deploy. O [guia de deploy](https://laravel.com/rust/docs/deployment) cobre o resto, incluindo os workers de fila e o Laravel Cloud.

## Desenvolvimento com Agentes

O kit inclui um arquivo `AGENTS.md` e um conjunto de skills em `.agents/skills/`, para agentes de código como Claude Code, Codex e Cursor seguirem as convenções da aplicação e lerem a documentação da versão instalada do framework.

## Aprendendo Laravel para Rust

O Laravel para Rust tem uma [documentação](https://laravel.com/rust/docs) extensa, em inglês. Se você é novo no framework, comece pelo [guia de instalação](https://laravel.com/rust/docs/installation). Estes guias cobrem o que este kit mais usa:

- [Rotas](https://laravel.com/rust/docs/routing) e [validação](https://laravel.com/rust/docs/validation).
- [Autenticação](https://laravel.com/rust/docs/authentication) e [autorização](https://laravel.com/rust/docs/authorization).
- [Models](https://laravel.com/rust/docs/models) e [migrations](https://laravel.com/rust/docs/migrations).
- [Inertia](https://laravel.com/rust/docs/inertia) e [testes](https://laravel.com/rust/docs/testing).

## Contribuindo

Obrigado por considerar contribuir com este starter kit! Relatos de bugs e pull requests são bem-vindos no [GitHub](https://github.com/HenriqueMoura/laravel-rust-starter-kit/issues). Antes de abrir um pull request, confira se as mesmas checagens do CI passam na sua máquina:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## Vulnerabilidades de Segurança

Se você encontrar uma vulnerabilidade de segurança neste starter kit, [relate em privado](https://github.com/HenriqueMoura/laravel-rust-starter-kit/security/advisories/new) em vez de abrir uma issue pública. Para vulnerabilidades no próprio Laravel para Rust, siga a [política de segurança](https://github.com/laravel/rust-framework/security/policy) do framework.

## Créditos

- [Laravel para Rust](https://laravel.com/rust), da Laravel.
- O [starter kit Vue](https://github.com/laravel/vue-starter-kit) do Laravel, de onde vêm os layouts, os componentes e o tema.
- [Inertia](https://inertiajs.com), [shadcn-vue](https://www.shadcn-vue.com) e [Tailwind CSS](https://tailwindcss.com).

## Licença

O Laravel para Rust + Vue Starter Kit é um software de código aberto sob a [licença MIT](LICENSE.md).
