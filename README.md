<h1 align="center">Laravel for Rust + Vue Starter Kit</h1>

<p align="center">
<a href="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml"><img src="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml/badge.svg" alt="CI Status"></a>
<a href="https://laravel.com/rust/docs"><img src="https://img.shields.io/badge/Laravel%20for%20Rust-0.3-F9322C" alt="Laravel for Rust 0.3"></a>
<a href="https://vuejs.org"><img src="https://img.shields.io/badge/Vue-3-42B883" alt="Vue 3"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
<strong>🇺🇸 English</strong> ·
<a href="README.pt-BR.md">🇧🇷 Português</a> ·
<a href="README.es.md">🇪🇸 Español</a> ·
<a href="README.ru.md">🇷🇺 Русский</a> ·
<a href="README.zh-CN.md">🇨🇳 简体中文</a>
</p>

| Login | Dashboard | Users |
| --- | --- | --- |
| ![The login page](.github/screenshots/login.png) | ![The dashboard](.github/screenshots/dashboard.png) | ![The users list](.github/screenshots/users.png) |

## Introduction

This starter kit provides a modern starting point for building [Laravel for Rust](https://laravel.com/rust) applications with a Vue frontend using [Inertia](https://inertiajs.com). It ships a login page, a dashboard, and a complete users CRUD, so your first commit can be about your own application.

Inertia lets you build a single-page Vue application with classic server-side routing and handlers. You write your routes, validation, and queries in Rust, and each handler renders a Vue page with the props it needs. There is no separate API to maintain.

The kit uses Vue 3 and the Composition API, TypeScript, Tailwind CSS, and the [shadcn-vue](https://www.shadcn-vue.com) component library. Its layouts, components, and theme come from Laravel's official [Vue starter kit](https://github.com/laravel/vue-starter-kit) for PHP, adapted to the application that `laravel new --rust` creates.

> [!NOTE]
> This is a community project. It is not affiliated with or endorsed by Laravel. Laravel for Rust is in beta (0.x), so its APIs may change between releases.

## What's Included

- **Authentication.** Login with "remember me", logout, and throttling of failed attempts. There is no public registration page: accounts are created from the users screen.
- **Dashboard.** User totals and the latest accounts.
- **Users CRUD.** A list with search and pagination, create, edit with an optional new password, and delete with confirmation.
- **Settings.** Profile, password, and appearance (light, dark, or system).
- **Layouts.** Sidebar or header for the application, and simple, card, or split for the authentication pages.
- **Tests and CI.** 28 feature tests and a GitHub Actions workflow that lints, type-checks, builds, and tests every push to `main` and every pull request.

| Layer | Tools |
| --- | --- |
| Backend | [Laravel for Rust](https://laravel.com/rust/docs) 0.3, PostgreSQL |
| Frontend | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Tooling | Vite Plus, `vue-tsc`, Clippy, rustfmt, GitHub Actions |

## Getting Started

### Prerequisites

You'll need [Rust](https://rustup.rs) 1.99 or later, [Node.js](https://nodejs.org) (22.18, 24.11, or 26 and later), a running [PostgreSQL](https://www.postgresql.org) server, and the Laravel CLI. Install the CLI on macOS or Linux:

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

On Windows, run the PowerShell installer instead:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Open a new terminal, and check that `laravel --version` prints `Laravel CLI`.

> [!IMPORTANT]
> [Laravel Herd](https://herd.laravel.com) and the Composer-based installer ship their own `laravel` command. If `laravel --version` prints `Laravel Installer`, the commands below fail with `There are no commands defined in the "key" namespace`. Put `~/.laravel/bin` first on your `PATH`, or skip the CLI: replace `laravel <command>` with `cargo run -- <command>`, and `laravel dev` with `npm run dev`.

### Installation

Clone the repository, then install the frontend dependencies, create your `.env` file and application key, set up the database, and start the server, queue worker, and Vite together:

```shell
git clone https://github.com/HenriqueMoura/laravel-rust-starter-kit.git my-app
cd my-app

npm install
cp .env.example .env
laravel key:generate
laravel migrate
laravel db:seed
laravel dev
```

Open <http://127.0.0.1:8000> and log in with the seeded account:

| Email | Password |
| --- | --- |
| `test@example.com` | `password` |

The first build compiles the framework and takes a few minutes. Later builds are incremental.

### Configuration

- **Database.** `.env.example` connects to `postgres://postgres@127.0.0.1/laravel`. Change `DATABASE_URL` in your `.env` file when your server uses another user, password, or port. `laravel migrate` creates the database when it doesn't exist.
- **Port.** If port 8000 is taken, set `SERVER_PORT` and `APP_URL` in your `.env` file.
- **Sample data.** The seeder also creates 24 sample users, so the list and its pagination have data. Remove that line in `database/seeders/mod.rs` when you don't want them.

## Development

`laravel dev` runs the server, the queue worker, and Vite with hot reload, and restarts the server when your Rust code changes.

| Command | What it does |
| --- | --- |
| `laravel dev` | Runs the server, the queue worker, and Vite together |
| `laravel route:list` | Lists the application's routes |
| `laravel list` | Lists every available command |
| `cargo test` | Runs the feature tests |
| `cargo clippy --all-targets` | Lints the Rust code |
| `cargo fmt` | Formats the Rust code |
| `npm run types:check` | Type-checks the frontend |
| `npm run check` | Lints the frontend and checks its formatting (`npm run check:fix` fixes it) |
| `npm run build` | Builds the frontend assets for production |

## Testing

The feature tests send real requests through the application and cover authentication, the dashboard, the users CRUD, and the settings pages:

```shell
cargo test
```

The tests need the PostgreSQL server from your `.env` file. Each test runs on its own copy of the database and rolls back when it ends, so your development data stays untouched. To run a single file or test, filter by name, such as `cargo test --test users` or `cargo test users_can_log_in`.

## Project Structure

```
src/
├── app.rs                    # Auth guard, routing, middleware
├── routes/web.rs             # The routes for every page
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: the props shared with every page
│   └── toast.rs              # Flashes a toast for the next page
└── models/user.rs            # The User model and its factory

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # The test account and the sample users

resources/js/
├── app.ts                    # Inertia entry point: picks each page's layout
├── routes.ts                 # URL helpers for the routes in web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout, and their variants
├── components/               # Application components; components/ui holds shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Utilities
└── types/                    # Shared TypeScript types

tests/                        # sessions, dashboard, users, settings
```

## Adding a Resource

The users screens are the pattern to copy. For a `posts` resource:

1. **Migration.** Run `laravel make:migration create_posts_table`, then describe the table in the new file.
2. **Model.** Add `src/models/post.rs` with a `#[model]` struct, and export it from `src/models/mod.rs`.
3. **Handlers.** Copy `src/http/handlers/users.rs` to `posts.rs`, with `index`, `create`, `store`, `edit`, `update`, and `destroy`, and add it to `src/http/handlers/mod.rs`.
4. **Routes.** Add `resource!(posts).except([Action::Show]);` inside the authenticated group in `src/routes/web.rs`.
5. **Pages.** Copy `resources/js/pages/users/` to `pages/posts/`, add the URL helpers to `resources/js/routes.ts`, and add the link to `mainNavItems` in `resources/js/components/AppSidebar.vue`.
6. **Tests.** Copy `tests/users.rs` to `tests/posts.rs`.

## Customization

### Application Layout

The application uses the sidebar layout. For the header layout, change the import in `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

The sidebar has three variants: `inset` (the default here), `sidebar`, and `floating`. Set it on `<Sidebar>` in `resources/js/components/AppSidebar.vue`.

### Authentication Layout

The login page uses the simple layout. For the card or split layout, change the import in `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

### Components

Add more shadcn-vue components with their CLI:

```shell
npx shadcn-vue@latest add switch
```

At the time of writing, the CLI writes `import { cn } from "cn"` in new components and adds a `cn` package. Change the import to `@/lib/utils` and remove `cn` from `package.json`.

### Database

The kit uses PostgreSQL, the framework's default. To run without a database server, switch to SQLite:

1. Replace the `database-postgres` feature in `Cargo.toml` with `database-sqlite`.
2. Set `DB_CONNECTION=sqlite` and `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` in your `.env` file.
3. Update the default connection in `src/config/database.rs`.
4. Remove the Postgres service from `.github/workflows/ci.yml`.

MySQL works the same way with the `database-mysql` feature. See the [database guide](https://laravel.com/rust/docs/database).

### Authorization

Every signed-in user can create, edit, and delete users, except their own account. To restrict that, add a role to `User` and a [policy](https://laravel.com/rust/docs/authorization).

## Deployment

Your application compiles to a single binary. Build it in release mode, and build your frontend assets alongside it:

```shell
cargo build --release
npm run build
```

Cargo writes the binary to `target/release/laravel-rust-starter-kit`. On the server, keep `public/`, `resources/views/`, and `storage/` next to it, set `APP_ENV=production` and `APP_DEBUG=false`, and run your migrations with `migrate --force` on each deploy. The [deployment guide](https://laravel.com/rust/docs/deployment) covers the rest, including queue workers and Laravel Cloud.

## Agentic Development

The kit includes an `AGENTS.md` file and a set of skills under `.agents/skills/`, so coding agents such as Claude Code, Codex, and Cursor follow the application's conventions and read the documentation that matches the installed framework version.

## Learning Laravel for Rust

Laravel for Rust has extensive [documentation](https://laravel.com/rust/docs). If you're new to the framework, start with the [installation guide](https://laravel.com/rust/docs/installation). These guides cover what this kit uses most:

- [Routing](https://laravel.com/rust/docs/routing) and [validation](https://laravel.com/rust/docs/validation).
- [Authentication](https://laravel.com/rust/docs/authentication) and [authorization](https://laravel.com/rust/docs/authorization).
- [Models](https://laravel.com/rust/docs/models) and [migrations](https://laravel.com/rust/docs/migrations).
- [Inertia](https://laravel.com/rust/docs/inertia) and [testing](https://laravel.com/rust/docs/testing).

## Contributing

Thank you for considering contributing to this starter kit! Bug reports and pull requests are welcome on [GitHub](https://github.com/HenriqueMoura/laravel-rust-starter-kit/issues). Before you open a pull request, make sure the same checks CI runs pass on your machine:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## Security Vulnerabilities

If you discover a security vulnerability in this starter kit, please [report it privately](https://github.com/HenriqueMoura/laravel-rust-starter-kit/security/advisories/new) instead of opening a public issue. For vulnerabilities in Laravel for Rust itself, follow the framework's [security policy](https://github.com/laravel/rust-framework/security/policy).

## Credits

- [Laravel for Rust](https://laravel.com/rust), by Laravel.
- Laravel's [Vue starter kit](https://github.com/laravel/vue-starter-kit), the source of the layouts, components, and theme.
- [Inertia](https://inertiajs.com), [shadcn-vue](https://www.shadcn-vue.com), and [Tailwind CSS](https://tailwindcss.com).

## License

The Laravel for Rust + Vue Starter Kit is open-sourced software licensed under the [MIT license](LICENSE.md).
