<h1 align="center">Laravel para Rust + Vue Starter Kit</h1>

<p align="center">
<a href="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml"><img src="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml/badge.svg" alt="Estado del CI"></a>
<a href="https://laravel.com/rust/docs"><img src="https://img.shields.io/badge/Laravel%20for%20Rust-0.3-F9322C" alt="Laravel para Rust 0.3"></a>
<a href="https://vuejs.org"><img src="https://img.shields.io/badge/Vue-3-42B883" alt="Vue 3"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Licencia MIT"></a>
</p>

<p align="center">
<a href="README.md">🇺🇸 English</a> ·
<a href="README.pt-BR.md">🇧🇷 Português</a> ·
<strong>🇪🇸 Español</strong> ·
<a href="README.ru.md">🇷🇺 Русский</a> ·
<a href="README.zh-CN.md">🇨🇳 简体中文</a>
</p>

| Inicio de sesión | Dashboard | Usuarios |
| --- | --- | --- |
| ![La página de inicio de sesión](.github/screenshots/login.png) | ![El dashboard](.github/screenshots/dashboard.png) | ![La lista de usuarios](.github/screenshots/users.png) |

## Introducción

Este starter kit es un punto de partida moderno para crear aplicaciones [Laravel para Rust](https://laravel.com/rust) con un frontend en Vue usando [Inertia](https://inertiajs.com). Incluye una página de inicio de sesión, un dashboard y un CRUD completo de usuarios, para que tu primer commit ya trate de tu propia aplicación.

Inertia te permite crear una aplicación Vue de una sola página con rutas y handlers clásicos del lado del servidor. Escribes las rutas, la validación y las consultas en Rust, y cada handler renderiza una página Vue con las props que necesita. No hay una API aparte que mantener.

El kit usa Vue 3 con la Composition API, TypeScript, Tailwind CSS y la biblioteca de componentes [shadcn-vue](https://www.shadcn-vue.com). Los layouts, los componentes y el tema vienen del [starter kit de Vue](https://github.com/laravel/vue-starter-kit) oficial de Laravel para PHP, adaptados a la aplicación que crea `laravel new --rust`.

> [!NOTE]
> Este es un proyecto de la comunidad. No está afiliado a Laravel ni cuenta con su respaldo. Laravel para Rust está en beta (0.x), así que sus APIs pueden cambiar entre versiones.

## Qué Incluye

- **Autenticación.** Inicio de sesión con "recordarme", cierre de sesión y límite de intentos fallidos. No hay página pública de registro: las cuentas se crean desde la pantalla de usuarios.
- **Dashboard.** Totales de usuarios y las cuentas más recientes.
- **CRUD de usuarios.** Lista con búsqueda y paginación, crear, editar con una contraseña nueva opcional y eliminar con confirmación.
- **Ajustes.** Perfil, contraseña y apariencia (claro, oscuro o del sistema).
- **Layouts.** Barra lateral o cabecera para la aplicación, y simple, tarjeta o dividido para las páginas de autenticación.
- **Pruebas y CI.** 28 pruebas funcionales y un workflow de GitHub Actions que ejecuta el lint, la comprobación de tipos, la compilación y las pruebas en cada push a `main` y en cada pull request.

| Capa | Herramientas |
| --- | --- |
| Backend | [Laravel para Rust](https://laravel.com/rust/docs) 0.3, PostgreSQL |
| Frontend | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Herramientas | Vite Plus, `vue-tsc`, Clippy, rustfmt, GitHub Actions |

## Primeros Pasos

### Requisitos Previos

Necesitas [Rust](https://rustup.rs) 1.99 o posterior, [Node.js](https://nodejs.org) (22.18, 24.11, o 26 y posteriores), un servidor [PostgreSQL](https://www.postgresql.org) en ejecución y la CLI de Laravel. Instala la CLI en macOS o Linux:

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

En Windows, usa el instalador de PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Abre una terminal nueva y comprueba que `laravel --version` muestra `Laravel CLI`.

> [!IMPORTANT]
> [Laravel Herd](https://herd.laravel.com) y el instalador basado en Composer traen su propio comando `laravel`. Si `laravel --version` muestra `Laravel Installer`, los comandos de abajo fallan con `There are no commands defined in the "key" namespace`. Pon `~/.laravel/bin` al principio de tu `PATH`, o prescinde de la CLI: sustituye `laravel <comando>` por `cargo run -- <comando>`, y `laravel dev` por `npm run dev`.

### Instalación

Clona el repositorio, instala las dependencias del frontend, crea tu archivo `.env` y la clave de la aplicación, prepara la base de datos e inicia el servidor, el worker de colas y Vite a la vez:

```shell
git clone https://github.com/HenriqueMoura/laravel-rust-starter-kit.git mi-app
cd mi-app

npm install
cp .env.example .env
laravel key:generate
laravel migrate
laravel db:seed
laravel dev
```

Abre <http://127.0.0.1:8000> e inicia sesión con la cuenta que crea el seeder:

| Correo | Contraseña |
| --- | --- |
| `test@example.com` | `password` |

La primera compilación construye el framework y tarda unos minutos. Las siguientes son incrementales.

### Configuración

- **Base de datos.** `.env.example` se conecta a `postgres://postgres@127.0.0.1/laravel`. Cambia `DATABASE_URL` en tu archivo `.env` cuando tu servidor use otro usuario, contraseña o puerto. `laravel migrate` crea la base de datos cuando no existe.
- **Puerto.** Si el puerto 8000 está ocupado, define `SERVER_PORT` y `APP_URL` en tu archivo `.env`.
- **Datos de ejemplo.** El seeder también crea 24 usuarios de ejemplo, para que la lista y su paginación tengan datos. Elimina esa línea en `database/seeders/mod.rs` cuando no los quieras.

## Desarrollo

`laravel dev` ejecuta el servidor, el worker de colas y Vite con recarga en caliente, y reinicia el servidor cuando cambia tu código Rust.

| Comando | Qué hace |
| --- | --- |
| `laravel dev` | Ejecuta el servidor, el worker de colas y Vite a la vez |
| `laravel route:list` | Lista las rutas de la aplicación |
| `laravel list` | Lista todos los comandos disponibles |
| `cargo test` | Ejecuta las pruebas funcionales |
| `cargo clippy --all-targets` | Analiza el código Rust (lint) |
| `cargo fmt` | Formatea el código Rust |
| `npm run types:check` | Comprueba los tipos del frontend |
| `npm run check` | Analiza el frontend y comprueba su formato (`npm run check:fix` lo corrige) |
| `npm run build` | Compila los assets del frontend para producción |

## Pruebas

Las pruebas funcionales envían peticiones reales a través de la aplicación y cubren la autenticación, el dashboard, el CRUD de usuarios y las páginas de ajustes:

```shell
cargo test
```

Las pruebas necesitan el servidor PostgreSQL de tu archivo `.env`. Cada prueba se ejecuta sobre su propia copia de la base de datos y se revierte al terminar, así que tus datos de desarrollo quedan intactos. Para ejecutar un solo archivo o una sola prueba, filtra por nombre, por ejemplo `cargo test --test users` o `cargo test users_can_log_in`.

## Estructura del Proyecto

```
src/
├── app.rs                    # Guard de autenticación, rutas, middleware
├── routes/web.rs             # Las rutas de todas las páginas
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: las props compartidas con todas las páginas
│   └── toast.rs              # Envía un aviso (toast) a la página siguiente
└── models/user.rs            # El modelo User y su factory

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # La cuenta de prueba y los usuarios de ejemplo

resources/js/
├── app.ts                    # Punto de entrada de Inertia: elige el layout de cada página
├── routes.ts                 # Funciones con las URL de las rutas de web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout y sus variantes
├── components/               # Componentes de la aplicación; components/ui contiene shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Utilidades
└── types/                    # Tipos de TypeScript compartidos

tests/                        # sessions, dashboard, users, settings
```

## Añadir un Recurso

Las pantallas de usuarios son el modelo a copiar. Para un recurso `posts`:

1. **Migración.** Ejecuta `laravel make:migration create_posts_table` y describe la tabla en el archivo nuevo.
2. **Modelo.** Añade `src/models/post.rs` con un struct `#[model]` y expórtalo desde `src/models/mod.rs`.
3. **Handlers.** Copia `src/http/handlers/users.rs` a `posts.rs`, con `index`, `create`, `store`, `edit`, `update` y `destroy`, y añádelo a `src/http/handlers/mod.rs`.
4. **Rutas.** Añade `resource!(posts).except([Action::Show]);` dentro del grupo autenticado en `src/routes/web.rs`.
5. **Páginas.** Copia `resources/js/pages/users/` a `pages/posts/`, añade las URL a `resources/js/routes.ts` y el enlace a `mainNavItems` en `resources/js/components/AppSidebar.vue`.
6. **Pruebas.** Copia `tests/users.rs` a `tests/posts.rs`.

## Personalización

### Layout de la Aplicación

La aplicación usa el layout con barra lateral. Para el layout con cabecera, cambia el import en `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

La barra lateral tiene tres variantes: `inset` (la predeterminada aquí), `sidebar` y `floating`. Defínela en `<Sidebar>`, en `resources/js/components/AppSidebar.vue`.

### Layout de Autenticación

La página de inicio de sesión usa el layout simple. Para el layout de tarjeta o el dividido, cambia el import en `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

### Componentes

Añade más componentes de shadcn-vue con su CLI:

```shell
npx shadcn-vue@latest add switch
```

En el momento de escribir esto, la CLI escribe `import { cn } from "cn"` en los componentes nuevos y añade un paquete `cn`. Cambia el import a `@/lib/utils` y elimina `cn` de `package.json`.

### Base de Datos

El kit usa PostgreSQL, la opción predeterminada del framework. Para funcionar sin servidor de base de datos, cambia a SQLite:

1. Sustituye la feature `database-postgres` de `Cargo.toml` por `database-sqlite`.
2. Define `DB_CONNECTION=sqlite` y `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` en tu archivo `.env`.
3. Actualiza la conexión predeterminada en `src/config/database.rs`.
4. Elimina el servicio de Postgres de `.github/workflows/ci.yml`.

Con MySQL es igual, usando la feature `database-mysql`. Consulta la [guía de base de datos](https://laravel.com/rust/docs/database).

### Autorización

Cualquier usuario con sesión iniciada puede crear, editar y eliminar usuarios, salvo su propia cuenta. Para restringirlo, añade un rol a `User` y una [policy](https://laravel.com/rust/docs/authorization).

## Despliegue

Tu aplicación se compila en un único binario. Compílalo en modo release y genera a la vez los assets del frontend:

```shell
cargo build --release
npm run build
```

Cargo escribe el binario en `target/release/laravel-rust-starter-kit`. En el servidor, mantén `public/`, `resources/views/` y `storage/` junto a él, define `APP_ENV=production` y `APP_DEBUG=false`, y ejecuta las migraciones con `migrate --force` en cada despliegue. La [guía de despliegue](https://laravel.com/rust/docs/deployment) cubre el resto, incluidos los workers de colas y Laravel Cloud.

## Desarrollo con Agentes

El kit incluye un archivo `AGENTS.md` y un conjunto de skills en `.agents/skills/`, para que los agentes de programación como Claude Code, Codex y Cursor sigan las convenciones de la aplicación y lean la documentación que corresponde a la versión instalada del framework.

## Aprender Laravel para Rust

Laravel para Rust tiene una [documentación](https://laravel.com/rust/docs) extensa, en inglés. Si el framework es nuevo para ti, empieza por la [guía de instalación](https://laravel.com/rust/docs/installation). Estas guías cubren lo que más usa este kit:

- [Rutas](https://laravel.com/rust/docs/routing) y [validación](https://laravel.com/rust/docs/validation).
- [Autenticación](https://laravel.com/rust/docs/authentication) y [autorización](https://laravel.com/rust/docs/authorization).
- [Modelos](https://laravel.com/rust/docs/models) y [migraciones](https://laravel.com/rust/docs/migrations).
- [Inertia](https://laravel.com/rust/docs/inertia) y [pruebas](https://laravel.com/rust/docs/testing).

## Contribuir

¡Gracias por plantearte contribuir a este starter kit! Los informes de errores y los pull requests son bienvenidos en [GitHub](https://github.com/HenriqueMoura/laravel-rust-starter-kit/issues). Antes de abrir un pull request, comprueba que las mismas verificaciones que ejecuta el CI pasan en tu máquina:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## Vulnerabilidades de Seguridad

Si descubres una vulnerabilidad de seguridad en este starter kit, [repórtala en privado](https://github.com/HenriqueMoura/laravel-rust-starter-kit/security/advisories/new) en lugar de abrir una issue pública. Para vulnerabilidades en el propio Laravel para Rust, sigue la [política de seguridad](https://github.com/laravel/rust-framework/security/policy) del framework.

## Créditos

- [Laravel para Rust](https://laravel.com/rust), de Laravel.
- El [starter kit de Vue](https://github.com/laravel/vue-starter-kit) de Laravel, de donde vienen los layouts, los componentes y el tema.
- [Inertia](https://inertiajs.com), [shadcn-vue](https://www.shadcn-vue.com) y [Tailwind CSS](https://tailwindcss.com).

## Licencia

Laravel para Rust + Vue Starter Kit es software de código abierto bajo la [licencia MIT](LICENSE.md).
