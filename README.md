# Laravel Rust Starter Kit (Vue)

A starter kit for [Laravel for Rust](https://laravel.com/rust) with a Vue frontend: login, a dashboard, and a complete users CRUD, ready to build on.

It follows the structure of Laravel's official [Vue starter kit](https://laravel.com/php/docs/starter-kits) for PHP, on top of the application that `laravel new --rust` creates.

[Leia em português](README.pt-BR.md)

| Login | Dashboard | Users |
| --- | --- | --- |
| ![Login](.github/screenshots/login.png) | ![Dashboard](.github/screenshots/dashboard.png) | ![Users](.github/screenshots/users.png) |

> [!NOTE]
> Laravel for Rust is in beta (0.x), so its APIs may change between releases. This kit is a community project and is not affiliated with Laravel.

## What's included

- **Authentication**: login with "remember me", logout, and throttling of failed attempts. There is no public sign-up page: accounts are created from the users screen.
- **Dashboard**: user totals and the latest accounts.
- **Users CRUD**: a list with search and pagination, create, edit (with an optional new password), and delete with confirmation.
- **Settings**: profile, password, and appearance (light, dark, or system).
- **Layouts**: sidebar or header for the app, and simple, card, or split for the auth pages.
- **Tests**: 28 feature tests that cover every route.

## Stack

| Layer | Tools |
| --- | --- |
| Backend | [Laravel for Rust](https://laravel.com/rust/docs) 0.3 (Axum and Tokio), PostgreSQL |
| Frontend | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Tooling | Vite Plus, `vue-tsc`, Clippy, GitHub Actions |

## Requirements

- Rust 1.99 or later
- Node.js 22.18, 24.11, or 26 and later
- PostgreSQL, running locally (the tests use it too)

`laravel --version` must print `Laravel CLI`. If it prints `Laravel Installer`, that is the PHP installer (it ships with [Laravel Herd](https://herd.laravel.com)), and commands fail with `There are no commands defined in the "key" namespace`. Put `~/.laravel/bin` first on your `PATH`, or use `cargo run -- <command>`.
- The [Laravel CLI](https://laravel.com/rust/docs/installation) (optional: every `laravel <command>` below also works as `cargo run -- <command>`)

## Getting started

```sh
git clone https://github.com/HenriqueMoura/laravel-rust-starter-kit.git my-app
cd my-app

cp .env.example .env
laravel key:generate

npm install
laravel migrate
laravel db:seed

laravel dev
```

Open <http://127.0.0.1:8000> and log in with the seeded account:

- Email: `test@example.com`
- Password: `password`

`.env.example` connects to `postgres://postgres@127.0.0.1/laravel`. Change `DATABASE_URL` in `.env` when your server uses another user, password, or port. `laravel migrate` creates the `laravel` database when it doesn't exist.

The first build compiles the framework and takes a few minutes. The seeder also creates 24 sample users, so the list and its pagination have data. Remove that line in `database/seeders/mod.rs` when you don't want them.

`laravel dev` runs the server, the queue worker, and Vite together, and is the same as `npm run dev`. If port 8000 is taken, set `SERVER_PORT` and `APP_URL` in `.env`.

## Commands

| Command | What it does |
| --- | --- |
| `laravel dev` | Runs the server, the queue worker, and Vite with hot reload |
| `cargo test` | Runs the feature tests (each test gets its own copy of the database, rolled back at the end) |
| `cargo clippy --all-targets` | Lints the Rust code |
| `cargo fmt` | Formats the Rust code |
| `npm run types:check` | Type-checks the frontend |
| `npm run check` | Lints and checks the format of the frontend (`npm run check:fix` fixes it) |
| `npm run build` | Builds the frontend for production |
| `laravel route:list` | Lists the routes |

For production, run `npm run build` and then `cargo run --release`.

## Project structure

```
src/
├── app.rs                    # Auth guard, routing, middleware
├── routes/web.rs             # All the pages' routes
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: the props shared with every page
│   └── toast.rs              # Flash a toast for the next page
└── models/user.rs            # The User model and its factory

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # The test account and sample users

resources/js/
├── app.ts                    # Inertia entry point: picks each page's layout
├── routes.ts                 # URL helpers for the routes in web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout, and their variants
├── components/               # App components; components/ui holds shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Utilities
└── types/                    # Shared TypeScript types

tests/                        # sessions, dashboard, users, settings
```

## Adding your own CRUD

The users screens are the pattern to copy. For a `posts` resource:

1. **Migration**: `laravel make:migration create_posts_table`, then describe the table in the new file.
2. **Model**: add `src/models/post.rs` with a `#[model]` struct and export it from `src/models/mod.rs`.
3. **Handlers**: copy `src/http/handlers/users.rs` to `posts.rs`, with `index`, `create`, `store`, `edit`, `update`, and `destroy`, and add it to `src/http/handlers/mod.rs`.
4. **Routes**: add `resource!(posts).except([Action::Show]);` inside the authenticated group in `src/routes/web.rs`.
5. **Pages**: copy `resources/js/pages/users/` to `pages/posts/`, add the URL helpers to `resources/js/routes.ts`, and add the link to `mainNavItems` in `components/AppSidebar.vue`.
6. **Tests**: copy `tests/users.rs` to `tests/posts.rs`.

## Customizing

**App layout.** The app uses the sidebar layout. For the header layout, change the import in `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

The sidebar has three variants: `inset` (the default here), `sidebar`, and `floating`. Set it on `<Sidebar>` in `resources/js/components/AppSidebar.vue`.

**Auth layout.** The login page uses the simple layout. For the card or split layout, change the import in `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

**Components.** Add more shadcn-vue components with their CLI:

```sh
npx shadcn-vue@latest add switch
```

At the time of writing, the CLI writes `import { cn } from "cn"` in new components and adds a `cn` package. Change the import to `@/lib/utils` and remove `cn` from `package.json`.

**Database.** The kit uses PostgreSQL, the framework's default. To run without a database server, switch to SQLite: replace the `database-postgres` feature in `Cargo.toml` with `database-sqlite`, set `DB_CONNECTION=sqlite` and `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` in `.env`, update the default connection in `src/config/database.rs`, and remove the Postgres service from `.github/workflows/ci.yml`. MySQL works the same way with `database-mysql`. See the [database guide](https://laravel.com/rust/docs/database).

**Who can manage users.** Every signed-in user can create, edit, and delete users (but not delete their own account). To restrict that, add a role to `User` and a [policy](https://laravel.com/rust/docs/authorization).

## Credits

- [Laravel for Rust](https://laravel.com/rust) by Laravel.
- The layouts, components, and theme come from Laravel's [Vue starter kit](https://github.com/laravel/vue-starter-kit) (MIT), adapted here for the Rust framework.

## License

Open-sourced software licensed under the [MIT license](LICENSE.md).
