<h1 align="center">Laravel for Rust + Vue Starter Kit</h1>

<p align="center">
<a href="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml"><img src="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml/badge.svg" alt="CI 状态"></a>
<a href="https://laravel.com/rust/docs"><img src="https://img.shields.io/badge/Laravel%20for%20Rust-0.3-F9322C" alt="Laravel for Rust 0.3"></a>
<a href="https://vuejs.org"><img src="https://img.shields.io/badge/Vue-3-42B883" alt="Vue 3"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT 许可证"></a>
</p>

<p align="center">
<a href="README.md">🇺🇸 English</a> ·
<a href="README.pt-BR.md">🇧🇷 Português</a> ·
<a href="README.es.md">🇪🇸 Español</a> ·
<a href="README.ru.md">🇷🇺 Русский</a> ·
<strong>🇨🇳 简体中文</strong>
</p>

| 登录 | 仪表盘 | 用户 |
| --- | --- | --- |
| ![登录页面](.github/screenshots/login.png) | ![仪表盘](.github/screenshots/dashboard.png) | ![用户列表](.github/screenshots/users.png) |

## 简介

本入门套件为使用 [Inertia](https://inertiajs.com) 构建带有 Vue 前端的 [Laravel for Rust](https://laravel.com/rust) 应用提供了一个现代化的起点。它自带登录页面、仪表盘和完整的用户 CRUD，让你的第一次提交就可以专注于自己的应用。

Inertia 让你用经典的服务端路由和处理器来构建 Vue 单页应用。路由、验证和查询都用 Rust 编写，每个处理器渲染一个 Vue 页面并传入它需要的 props，无需维护单独的 API。

本套件使用 Vue 3 与组合式 API、TypeScript、Tailwind CSS 以及 [shadcn-vue](https://www.shadcn-vue.com) 组件库。布局、组件和主题来自 Laravel 官方面向 PHP 的 [Vue 入门套件](https://github.com/laravel/vue-starter-kit)，并针对 `laravel new --rust` 创建的应用做了适配。

> [!NOTE]
> 这是一个社区项目，与 Laravel 没有隶属关系，也未获得其背书。Laravel for Rust 目前处于测试阶段（0.x），其 API 在不同版本之间可能会发生变化。

## 包含的功能

- **身份认证。** 带“记住我”的登录、退出登录，以及对失败尝试的限流。没有公开的注册页面：账号在用户管理页面中创建。
- **仪表盘。** 用户统计和最新创建的账号。
- **用户 CRUD。** 带搜索和分页的列表、创建、编辑（可选择设置新密码）以及需要确认的删除。
- **设置。** 个人资料、密码和外观（浅色、深色或跟随系统）。
- **布局。** 应用可选侧边栏或顶部导航布局，认证页面可选简洁、卡片或分栏布局。
- **测试与 CI。** 28 个功能测试，以及一个 GitHub Actions 工作流，在每次推送到 `main` 和每个 pull request 时执行代码检查、类型检查、构建和测试。

| 层 | 工具 |
| --- | --- |
| 后端 | [Laravel for Rust](https://laravel.com/rust/docs) 0.3、PostgreSQL |
| 前端 | Vue 3、[Inertia](https://inertiajs.com) 3、TypeScript、Tailwind CSS 4、[shadcn-vue](https://www.shadcn-vue.com) |
| 工具链 | Vite Plus、`vue-tsc`、Clippy、rustfmt、GitHub Actions |

## 快速开始

### 环境要求

你需要 [Rust](https://rustup.rs) 1.99 或更高版本、[Node.js](https://nodejs.org)（22.18、24.11，或 26 及更高版本）、一个正在运行的 [PostgreSQL](https://www.postgresql.org) 服务器，以及 Laravel CLI。在 macOS 或 Linux 上安装 CLI：

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

在 Windows 上，请改用 PowerShell 安装程序：

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

打开一个新的终端，确认 `laravel --version` 输出 `Laravel CLI`。

> [!IMPORTANT]
> [Laravel Herd](https://herd.laravel.com) 和基于 Composer 的安装器都自带各自的 `laravel` 命令。如果 `laravel --version` 输出的是 `Laravel Installer`，下面的命令会报错 `There are no commands defined in the "key" namespace`。请把 `~/.laravel/bin` 放到 `PATH` 的最前面，或者不使用 CLI：把 `laravel <命令>` 换成 `cargo run -- <命令>`，把 `laravel dev` 换成 `npm run dev`。

### 安装

克隆仓库，然后安装前端依赖、创建 `.env` 文件和应用密钥、初始化数据库，并同时启动服务器、队列 worker 和 Vite：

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

打开 <http://127.0.0.1:8000>，使用 seeder 创建的账号登录：

| 邮箱 | 密码 |
| --- | --- |
| `test@example.com` | `password` |

首次构建需要编译框架，会花费几分钟。之后的构建是增量的。

### 配置

- **数据库。** `.env.example` 连接到 `postgres://postgres@127.0.0.1/laravel`。如果你的服务器使用其他用户、密码或端口，请修改 `.env` 文件中的 `DATABASE_URL`。数据库不存在时，`laravel migrate` 会自动创建。
- **端口。** 如果 8000 端口已被占用，请在 `.env` 文件中设置 `SERVER_PORT` 和 `APP_URL`。
- **示例数据。** seeder 还会创建 24 个示例用户，让列表和分页有数据可显示。不需要时，删除 `database/seeders/mod.rs` 中的那一行即可。

## 开发

`laravel dev` 会运行服务器、队列 worker 和带热更新的 Vite，并在 Rust 代码变更时重启服务器。

| 命令 | 作用 |
| --- | --- |
| `laravel dev` | 同时运行服务器、队列 worker 和 Vite |
| `laravel route:list` | 列出应用的路由 |
| `laravel list` | 列出所有可用命令 |
| `cargo test` | 运行功能测试 |
| `cargo clippy --all-targets` | 检查 Rust 代码（lint） |
| `cargo fmt` | 格式化 Rust 代码 |
| `npm run types:check` | 对前端进行类型检查 |
| `npm run check` | 检查前端代码及其格式（`npm run check:fix` 可自动修复） |
| `npm run build` | 构建用于生产环境的前端资源 |

## 测试

功能测试会向应用发送真实的请求，覆盖身份认证、仪表盘、用户 CRUD 和设置页面：

```shell
cargo test
```

测试需要 `.env` 文件中配置的 PostgreSQL 服务器。每个测试都在各自的数据库副本上运行，结束时回滚，因此你的开发数据不会受到影响。要只运行某个文件或某个测试，可以按名称过滤，例如 `cargo test --test users` 或 `cargo test users_can_log_in`。

## 项目结构

```
src/
├── app.rs                    # 认证 guard、路由、中间件
├── routes/web.rs             # 所有页面的路由
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests：所有页面共享的 props
│   └── toast.rs              # 为下一个页面闪存一条提示（toast）
└── models/user.rs            # User 模型及其工厂

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # 测试账号和示例用户

resources/js/
├── app.ts                    # Inertia 入口：为每个页面选择布局
├── routes.ts                 # web.rs 中各路由对应的 URL 辅助函数
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout、AuthLayout 及其变体
├── components/               # 应用组件；components/ui 存放 shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # 工具函数
└── types/                    # 共享的 TypeScript 类型

tests/                        # sessions, dashboard, users, settings
```

## 添加资源

用户相关的页面就是可以照搬的范例。以 `posts` 资源为例：

1. **迁移。** 运行 `laravel make:migration create_posts_table`，然后在新文件中描述表结构。
2. **模型。** 新建 `src/models/post.rs`，在其中定义一个 `#[model]` 结构体，并在 `src/models/mod.rs` 中导出。
3. **处理器。** 把 `src/http/handlers/users.rs` 复制为 `posts.rs`，包含 `index`、`create`、`store`、`edit`、`update` 和 `destroy`，并将其添加到 `src/http/handlers/mod.rs`。
4. **路由。** 在 `src/routes/web.rs` 的已认证分组中添加 `resource!(posts).except([Action::Show]);`。
5. **页面。** 把 `resources/js/pages/users/` 复制为 `pages/posts/`，在 `resources/js/routes.ts` 中添加 URL 辅助函数，并在 `resources/js/components/AppSidebar.vue` 的 `mainNavItems` 中添加链接。
6. **测试。** 把 `tests/users.rs` 复制为 `tests/posts.rs`。

## 自定义

### 应用布局

应用默认使用侧边栏布局。要改用顶部导航布局，请修改 `resources/js/layouts/AppLayout.vue` 中的导入：

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

侧边栏有三种变体：`inset`（此处的默认值）、`sidebar` 和 `floating`。在 `resources/js/components/AppSidebar.vue` 的 `<Sidebar>` 上设置。

### 认证布局

登录页面使用简洁布局。要改用卡片或分栏布局，请修改 `resources/js/layouts/AuthLayout.vue` 中的导入：

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

### 组件

使用 shadcn-vue 的 CLI 添加更多组件：

```shell
npx shadcn-vue@latest add switch
```

在撰写本文时，该 CLI 会在新组件中写入 `import { cn } from "cn"`，并添加一个 `cn` 依赖包。请把导入改为 `@/lib/utils`，并从 `package.json` 中移除 `cn`。

### 数据库

本套件使用框架默认的 PostgreSQL。如果想在没有数据库服务器的情况下运行，可以切换到 SQLite：

1. 把 `Cargo.toml` 中的 `database-postgres` feature 替换为 `database-sqlite`。
2. 在 `.env` 文件中设置 `DB_CONNECTION=sqlite` 和 `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`。
3. 更新 `src/config/database.rs` 中的默认连接。
4. 从 `.github/workflows/ci.yml` 中移除 Postgres 服务。

MySQL 的做法相同，使用 `database-mysql` feature。详见[数据库指南](https://laravel.com/rust/docs/database)。

### 授权

每个已登录的用户都可以创建、编辑和删除用户，但不能删除自己的账号。要加以限制，请为 `User` 添加角色，并编写一个[策略](https://laravel.com/rust/docs/authorization)。

## 部署

你的应用会被编译成单个二进制文件。以 release 模式构建它，并同时构建前端资源：

```shell
cargo build --release
npm run build
```

Cargo 会把二进制文件写入 `target/release/laravel-rust-starter-kit`。在服务器上，把 `public/`、`resources/views/` 和 `storage/` 放在它旁边，设置 `APP_ENV=production` 和 `APP_DEBUG=false`，并在每次部署时用 `migrate --force` 运行迁移。其余内容（包括队列 worker 和 Laravel Cloud）请参阅[部署指南](https://laravel.com/rust/docs/deployment)。

## 智能体辅助开发

本套件包含一个 `AGENTS.md` 文件以及 `.agents/skills/` 下的一组技能，让 Claude Code、Codex 和 Cursor 等编程智能体遵循应用的约定，并阅读与已安装框架版本相匹配的文档。

## 学习 Laravel for Rust

Laravel for Rust 拥有详尽的[文档](https://laravel.com/rust/docs)（英文）。如果你刚接触这个框架，请从[安装指南](https://laravel.com/rust/docs/installation)开始。以下指南涵盖了本套件最常用的内容：

- [路由](https://laravel.com/rust/docs/routing)和[验证](https://laravel.com/rust/docs/validation)。
- [身份认证](https://laravel.com/rust/docs/authentication)和[授权](https://laravel.com/rust/docs/authorization)。
- [模型](https://laravel.com/rust/docs/models)和[迁移](https://laravel.com/rust/docs/migrations)。
- [Inertia](https://laravel.com/rust/docs/inertia) 和[测试](https://laravel.com/rust/docs/testing)。

## 贡献

感谢你考虑为本入门套件做出贡献！欢迎在 [GitHub](https://github.com/HenriqueMoura/laravel-rust-starter-kit/issues) 上提交 bug 报告和 pull request。在提交 pull request 之前，请确认 CI 执行的这些检查在你的机器上都能通过：

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## 安全漏洞

如果你在本入门套件中发现了安全漏洞，请[私下报告](https://github.com/HenriqueMoura/laravel-rust-starter-kit/security/advisories/new)，不要公开提交 issue。如果漏洞出在 Laravel for Rust 本身，请遵循该框架的[安全策略](https://github.com/laravel/rust-framework/security/policy)。

## 致谢

- [Laravel for Rust](https://laravel.com/rust)，由 Laravel 开发。
- Laravel 的 [Vue 入门套件](https://github.com/laravel/vue-starter-kit)，本项目布局、组件和主题的来源。
- [Inertia](https://inertiajs.com)、[shadcn-vue](https://www.shadcn-vue.com) 和 [Tailwind CSS](https://tailwindcss.com)。

## 许可证

Laravel for Rust + Vue Starter Kit 是基于 [MIT 许可证](LICENSE.md)发布的开源软件。
