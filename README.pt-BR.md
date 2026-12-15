# Laravel Rust Starter Kit (Vue)

Um starter kit para o [Laravel para Rust](https://laravel.com/rust) com frontend em Vue: login, dashboard e um CRUD completo de usuários, pronto para você construir em cima.

Ele segue a estrutura do [starter kit Vue](https://laravel.com/php/docs/starter-kits) oficial do Laravel para PHP, em cima da aplicação que o `laravel new --rust` cria.

[Read in English](README.md)

| Login | Dashboard | Usuários |
| --- | --- | --- |
| ![Login](.github/screenshots/login.png) | ![Dashboard](.github/screenshots/dashboard.png) | ![Usuários](.github/screenshots/users.png) |

> [!NOTE]
> O Laravel para Rust está em beta (0.x), então as APIs podem mudar entre versões. Este kit é um projeto da comunidade e não tem vínculo com a Laravel.

## O que vem pronto

- **Autenticação**: login com "lembrar de mim", logout e limite de tentativas erradas. Não há página pública de cadastro: as contas são criadas na tela de usuários.
- **Dashboard**: totais de usuários e as contas mais recentes.
- **CRUD de usuários**: lista com busca e paginação, criar, editar (com nova senha opcional) e excluir com confirmação.
- **Configurações**: perfil, senha e aparência (claro, escuro ou do sistema).
- **Layouts**: sidebar ou header para o app, e simples, card ou dividido para as telas de autenticação.
- **Testes**: 28 testes de funcionalidade que cobrem todas as rotas.

A interface e as mensagens de validação estão em inglês, como no framework.

## Stack

| Camada | Ferramentas |
| --- | --- |
| Backend | [Laravel para Rust](https://laravel.com/rust/docs) 0.3 (Axum e Tokio), PostgreSQL |
| Frontend | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Ferramentas | Vite Plus, `vue-tsc`, Clippy, GitHub Actions |

## Requisitos

- Rust 1.99 ou mais novo
- Node.js 22.18, 24.11, ou 26 e mais novos
- PostgreSQL rodando na máquina (os testes também usam)

O `laravel --version` precisa mostrar `Laravel CLI`. Se mostrar `Laravel Installer`, é o instalador do PHP (vem com o [Laravel Herd](https://herd.laravel.com)), e os comandos falham com `There are no commands defined in the "key" namespace`. Coloque `~/.laravel/bin` antes no seu `PATH`, ou use `cargo run -- <comando>`.
- A [CLI do Laravel](https://laravel.com/rust/docs/installation) (opcional: todo `laravel <comando>` abaixo também funciona como `cargo run -- <comando>`)

## Como começar

```sh
git clone https://github.com/HenriqueMoura/laravel-rust-starter-kit.git meu-app
cd meu-app

cp .env.example .env
laravel key:generate

npm install
laravel migrate
laravel db:seed

laravel dev
```

Abra <http://127.0.0.1:8000> e entre com a conta criada pelo seeder:

- E-mail: `test@example.com`
- Senha: `password`

O `.env.example` conecta em `postgres://postgres@127.0.0.1/laravel`. Troque o `DATABASE_URL` no `.env` quando o seu servidor usar outro usuário, senha ou porta. O `laravel migrate` cria o banco `laravel` quando ele não existe.

A primeira compilação constrói o framework e leva alguns minutos. O seeder também cria 24 usuários de exemplo, para a lista e a paginação terem dados. Remova essa linha em `database/seeders/mod.rs` quando não quiser.

O `laravel dev` roda o servidor, o worker de filas e o Vite juntos, e é o mesmo que `npm run dev`. Se a porta 8000 estiver ocupada, defina `SERVER_PORT` e `APP_URL` no `.env`.

## Comandos

| Comando | O que faz |
| --- | --- |
| `laravel dev` | Roda o servidor, o worker de filas e o Vite com hot reload |
| `cargo test` | Roda os testes (cada teste usa uma cópia própria do banco, desfeita no final) |
| `cargo clippy --all-targets` | Analisa o código Rust |
| `cargo fmt` | Formata o código Rust |
| `npm run types:check` | Confere os tipos do frontend |
| `npm run check` | Analisa e confere a formatação do frontend (`npm run check:fix` corrige) |
| `npm run build` | Gera o frontend para produção |
| `laravel route:list` | Lista as rotas |

Para produção, rode `npm run build` e depois `cargo run --release`.

## Estrutura do projeto

```
src/
├── app.rs                    # Guard de autenticação, rotas, middleware
├── routes/web.rs             # As rotas de todas as páginas
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: props compartilhadas com todas as páginas
│   └── toast.rs              # Envia um aviso (toast) para a próxima página
└── models/user.rs            # O model User e sua factory

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # A conta de teste e os usuários de exemplo

resources/js/
├── app.ts                    # Entrada do Inertia: escolhe o layout de cada página
├── routes.ts                 # Funções com as URLs das rotas do web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout e suas variações
├── components/               # Componentes do app; components/ui guarda o shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Utilitários
└── types/                    # Tipos TypeScript compartilhados

tests/                        # sessions, dashboard, users, settings
```

## Criando o seu próprio CRUD

As telas de usuários são o modelo a copiar. Para um recurso `posts`:

1. **Migration**: `laravel make:migration create_posts_table` e descreva a tabela no arquivo novo.
2. **Model**: crie `src/models/post.rs` com uma struct `#[model]` e exporte em `src/models/mod.rs`.
3. **Handlers**: copie `src/http/handlers/users.rs` para `posts.rs`, com `index`, `create`, `store`, `edit`, `update` e `destroy`, e adicione em `src/http/handlers/mod.rs`.
4. **Rotas**: adicione `resource!(posts).except([Action::Show]);` dentro do grupo autenticado em `src/routes/web.rs`.
5. **Páginas**: copie `resources/js/pages/users/` para `pages/posts/`, adicione as URLs em `resources/js/routes.ts` e o link em `mainNavItems` no `components/AppSidebar.vue`.
6. **Testes**: copie `tests/users.rs` para `tests/posts.rs`.

## Personalizando

**Layout do app.** O app usa o layout com sidebar. Para o layout com header, troque o import em `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

A sidebar tem três variações: `inset` (a padrão aqui), `sidebar` e `floating`. Defina no `<Sidebar>` em `resources/js/components/AppSidebar.vue`.

**Layout de autenticação.** O login usa o layout simples. Para o card ou o dividido, troque o import em `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

**Componentes.** Adicione mais componentes do shadcn-vue com a CLI deles:

```sh
npx shadcn-vue@latest add switch
```

No momento, a CLI escreve `import { cn } from "cn"` nos componentes novos e adiciona um pacote `cn`. Troque o import para `@/lib/utils` e remova `cn` do `package.json`.

**Banco de dados.** O kit usa PostgreSQL, o padrão do framework. Para rodar sem servidor de banco, troque para SQLite: substitua a feature `database-postgres` no `Cargo.toml` por `database-sqlite`, defina `DB_CONNECTION=sqlite` e `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` no `.env`, atualize a conexão padrão em `src/config/database.rs` e remova o serviço do Postgres em `.github/workflows/ci.yml`. Com MySQL é igual, usando `database-mysql`. Veja o [guia de banco de dados](https://laravel.com/rust/docs/database).

**Quem pode gerenciar usuários.** Todo usuário logado pode criar, editar e excluir usuários (menos excluir a própria conta). Para restringir, adicione um papel ao `User` e uma [policy](https://laravel.com/rust/docs/authorization).

## Créditos

- [Laravel para Rust](https://laravel.com/rust), da Laravel.
- Os layouts, os componentes e o tema vêm do [starter kit Vue](https://github.com/laravel/vue-starter-kit) da Laravel (MIT), adaptados aqui para o framework em Rust.

## Licença

Software de código aberto sob a [licença MIT](LICENSE.md).
