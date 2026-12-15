<h1 align="center">Laravel for Rust + Vue Starter Kit</h1>

<p align="center">
<a href="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml"><img src="https://github.com/HenriqueMoura/laravel-rust-starter-kit/actions/workflows/ci.yml/badge.svg" alt="Статус CI"></a>
<a href="https://laravel.com/rust/docs"><img src="https://img.shields.io/badge/Laravel%20for%20Rust-0.3-F9322C" alt="Laravel for Rust 0.3"></a>
<a href="https://vuejs.org"><img src="https://img.shields.io/badge/Vue-3-42B883" alt="Vue 3"></a>
<a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Лицензия MIT"></a>
</p>

<p align="center">
<a href="README.md">🇺🇸 English</a> ·
<a href="README.pt-BR.md">🇧🇷 Português</a> ·
<a href="README.es.md">🇪🇸 Español</a> ·
<strong>🇷🇺 Русский</strong> ·
<a href="README.zh-CN.md">🇨🇳 简体中文</a>
</p>

| Вход | Дашборд | Пользователи |
| --- | --- | --- |
| ![Страница входа](.github/screenshots/login.png) | ![Дашборд](.github/screenshots/dashboard.png) | ![Список пользователей](.github/screenshots/users.png) |

## Введение

Этот стартовый набор — современная отправная точка для приложений на [Laravel for Rust](https://laravel.com/rust) с фронтендом на Vue и [Inertia](https://inertiajs.com). В нём уже есть страница входа, дашборд и полный CRUD пользователей, так что ваш первый коммит может быть сразу о вашем приложении.

Inertia позволяет строить одностраничное приложение на Vue с классической серверной маршрутизацией и обработчиками. Маршруты, валидацию и запросы вы пишете на Rust, а каждый обработчик отрисовывает страницу Vue с нужными ей пропсами. Отдельный API поддерживать не нужно.

Набор использует Vue 3 с Composition API, TypeScript, Tailwind CSS и библиотеку компонентов [shadcn-vue](https://www.shadcn-vue.com). Макеты, компоненты и тема взяты из официального [стартового набора Vue](https://github.com/laravel/vue-starter-kit) от Laravel для PHP и адаптированы к приложению, которое создаёт `laravel new --rust`.

> [!NOTE]
> Это проект сообщества. Он не связан с компанией Laravel и не одобрен ею. Laravel for Rust находится в бета-версии (0.x), поэтому его API может меняться от релиза к релизу.

## Что Входит в Набор

- **Аутентификация.** Вход с опцией «запомнить меня», выход и ограничение числа неудачных попыток. Публичной страницы регистрации нет: учётные записи создаются на экране пользователей.
- **Дашборд.** Счётчики пользователей и последние учётные записи.
- **CRUD пользователей.** Список с поиском и пагинацией, создание, редактирование с необязательной сменой пароля и удаление с подтверждением.
- **Настройки.** Профиль, пароль и оформление (светлое, тёмное или системное).
- **Макеты.** Боковая панель или шапка для приложения; простой, карточный или разделённый макет для страниц аутентификации.
- **Тесты и CI.** 28 функциональных тестов и workflow GitHub Actions, который запускает линтеры, проверку типов, сборку и тесты при каждом push в `main` и в каждом pull request.

| Слой | Инструменты |
| --- | --- |
| Бэкенд | [Laravel for Rust](https://laravel.com/rust/docs) 0.3, PostgreSQL |
| Фронтенд | Vue 3, [Inertia](https://inertiajs.com) 3, TypeScript, Tailwind CSS 4, [shadcn-vue](https://www.shadcn-vue.com) |
| Инструментарий | Vite Plus, `vue-tsc`, Clippy, rustfmt, GitHub Actions |

## Начало Работы

### Требования

Вам понадобятся [Rust](https://rustup.rs) 1.99 или новее, [Node.js](https://nodejs.org) (22.18, 24.11 либо 26 и новее), запущенный сервер [PostgreSQL](https://www.postgresql.org) и Laravel CLI. Установите CLI в macOS или Linux:

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

В Windows запустите установщик PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Откройте новый терминал и убедитесь, что `laravel --version` выводит `Laravel CLI`.

> [!IMPORTANT]
> [Laravel Herd](https://herd.laravel.com) и установщик на базе Composer поставляют собственную команду `laravel`. Если `laravel --version` выводит `Laravel Installer`, команды ниже завершатся ошибкой `There are no commands defined in the "key" namespace`. Поставьте `~/.laravel/bin` первым в `PATH` или обойдитесь без CLI: замените `laravel <команда>` на `cargo run -- <команда>`, а `laravel dev` — на `npm run dev`.

### Установка

Клонируйте репозиторий, затем установите зависимости фронтенда, создайте файл `.env` и ключ приложения, подготовьте базу данных и запустите сервер, обработчик очередей и Vite одной командой:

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

Откройте <http://127.0.0.1:8000> и войдите под учётной записью, которую создал сидер:

| Email | Пароль |
| --- | --- |
| `test@example.com` | `password` |

Первая сборка компилирует фреймворк и занимает несколько минут. Последующие сборки инкрементальные.

### Конфигурация

- **База данных.** `.env.example` подключается к `postgres://postgres@127.0.0.1/laravel`. Измените `DATABASE_URL` в файле `.env`, если ваш сервер использует другого пользователя, пароль или порт. `laravel migrate` создаёт базу данных, если её ещё нет.
- **Порт.** Если порт 8000 занят, задайте `SERVER_PORT` и `APP_URL` в файле `.env`.
- **Демо-данные.** Сидер также создаёт 24 демонстрационных пользователя, чтобы в списке и пагинации были данные. Удалите эту строку в `database/seeders/mod.rs`, если они вам не нужны.

## Разработка

`laravel dev` запускает сервер, обработчик очередей и Vite с горячей перезагрузкой и перезапускает сервер при изменении кода на Rust.

| Команда | Что делает |
| --- | --- |
| `laravel dev` | Запускает сервер, обработчик очередей и Vite вместе |
| `laravel route:list` | Показывает маршруты приложения |
| `laravel list` | Показывает все доступные команды |
| `cargo test` | Запускает функциональные тесты |
| `cargo clippy --all-targets` | Проверяет код на Rust линтером |
| `cargo fmt` | Форматирует код на Rust |
| `npm run types:check` | Проверяет типы во фронтенде |
| `npm run check` | Проверяет фронтенд линтером и его форматирование (`npm run check:fix` исправляет) |
| `npm run build` | Собирает ассеты фронтенда для продакшена |

## Тестирование

Функциональные тесты отправляют настоящие запросы через приложение и покрывают аутентификацию, дашборд, CRUD пользователей и страницы настроек:

```shell
cargo test
```

Тестам нужен сервер PostgreSQL из вашего файла `.env`. Каждый тест работает с собственной копией базы данных и откатывается по завершении, поэтому ваши данные разработки остаются нетронутыми. Чтобы запустить один файл или один тест, отфильтруйте по имени, например `cargo test --test users` или `cargo test users_can_log_in`.

## Структура Проекта

```
src/
├── app.rs                    # Guard аутентификации, маршруты, middleware
├── routes/web.rs             # Маршруты всех страниц
├── http/
│   ├── handlers/             # sessions, dashboard, users, settings/*
│   ├── middleware/           # HandleInertiaRequests: пропсы, общие для всех страниц
│   └── toast.rs              # Показывает уведомление (toast) на следующей странице
└── models/user.rs            # Модель User и её фабрика

database/
├── migrations/               # users, sessions, cache, jobs
└── seeders/mod.rs            # Тестовая учётная запись и демо-пользователи

resources/js/
├── app.ts                    # Точка входа Inertia: выбирает макет для каждой страницы
├── routes.ts                 # Хелперы URL для маршрутов из web.rs
├── pages/                    # auth/Login, Dashboard, users/*, settings/*, Error
├── layouts/                  # AppLayout, AuthLayout и их варианты
├── components/               # Компоненты приложения; в components/ui лежит shadcn-vue
├── composables/              # useAppearance, useCurrentUrl, useInitials
├── lib/                      # Утилиты
└── types/                    # Общие типы TypeScript

tests/                        # sessions, dashboard, users, settings
```

## Добавление Ресурса

Экраны пользователей — образец для копирования. Для ресурса `posts`:

1. **Миграция.** Выполните `laravel make:migration create_posts_table` и опишите таблицу в новом файле.
2. **Модель.** Добавьте `src/models/post.rs` со структурой `#[model]` и экспортируйте её из `src/models/mod.rs`.
3. **Обработчики.** Скопируйте `src/http/handlers/users.rs` в `posts.rs` с функциями `index`, `create`, `store`, `edit`, `update` и `destroy` и добавьте модуль в `src/http/handlers/mod.rs`.
4. **Маршруты.** Добавьте `resource!(posts).except([Action::Show]);` в группу для аутентифицированных пользователей в `src/routes/web.rs`.
5. **Страницы.** Скопируйте `resources/js/pages/users/` в `pages/posts/`, добавьте хелперы URL в `resources/js/routes.ts` и ссылку в `mainNavItems` в `resources/js/components/AppSidebar.vue`.
6. **Тесты.** Скопируйте `tests/users.rs` в `tests/posts.rs`.

## Кастомизация

### Макет Приложения

Приложение использует макет с боковой панелью. Чтобы перейти на макет с шапкой, измените импорт в `resources/js/layouts/AppLayout.vue`:

```ts
import AppLayout from '@/layouts/app/AppHeaderLayout.vue';
```

У боковой панели три варианта: `inset` (здесь по умолчанию), `sidebar` и `floating`. Задайте его в `<Sidebar>` в `resources/js/components/AppSidebar.vue`.

### Макет Аутентификации

Страница входа использует простой макет. Для карточного или разделённого макета измените импорт в `resources/js/layouts/AuthLayout.vue`:

```ts
import AuthLayout from '@/layouts/auth/AuthSplitLayout.vue';
```

### Компоненты

Добавляйте другие компоненты shadcn-vue с помощью их CLI:

```shell
npx shadcn-vue@latest add switch
```

На момент написания CLI пишет `import { cn } from "cn"` в новых компонентах и добавляет пакет `cn`. Замените импорт на `@/lib/utils` и удалите `cn` из `package.json`.

### База Данных

Набор использует PostgreSQL — базу данных фреймворка по умолчанию. Чтобы работать без сервера баз данных, перейдите на SQLite:

1. Замените feature `database-postgres` в `Cargo.toml` на `database-sqlite`.
2. Задайте `DB_CONNECTION=sqlite` и `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` в файле `.env`.
3. Обновите подключение по умолчанию в `src/config/database.rs`.
4. Удалите сервис Postgres из `.github/workflows/ci.yml`.

MySQL подключается так же, с feature `database-mysql`. См. [руководство по базам данных](https://laravel.com/rust/docs/database).

### Авторизация

Любой вошедший пользователь может создавать, редактировать и удалять пользователей, кроме собственной учётной записи. Чтобы это ограничить, добавьте роль в `User` и [политику](https://laravel.com/rust/docs/authorization).

## Развёртывание

Приложение компилируется в один бинарный файл. Соберите его в режиме release, а вместе с ним — ассеты фронтенда:

```shell
cargo build --release
npm run build
```

Cargo записывает бинарный файл в `target/release/laravel-rust-starter-kit`. На сервере держите рядом с ним `public/`, `resources/views/` и `storage/`, задайте `APP_ENV=production` и `APP_DEBUG=false` и запускайте миграции командой `migrate --force` при каждом развёртывании. Остальное, включая обработчики очередей и Laravel Cloud, описано в [руководстве по развёртыванию](https://laravel.com/rust/docs/deployment).

## Разработка с ИИ-агентами

В набор входят файл `AGENTS.md` и набор навыков в `.agents/skills/`, чтобы ИИ-агенты для программирования, такие как Claude Code, Codex и Cursor, следовали соглашениям приложения и читали документацию, соответствующую установленной версии фреймворка.

## Изучение Laravel for Rust

У Laravel for Rust подробная [документация](https://laravel.com/rust/docs) на английском языке. Если вы только знакомитесь с фреймворком, начните с [руководства по установке](https://laravel.com/rust/docs/installation). Эти руководства описывают то, что набор использует чаще всего:

- [Маршрутизация](https://laravel.com/rust/docs/routing) и [валидация](https://laravel.com/rust/docs/validation).
- [Аутентификация](https://laravel.com/rust/docs/authentication) и [авторизация](https://laravel.com/rust/docs/authorization).
- [Модели](https://laravel.com/rust/docs/models) и [миграции](https://laravel.com/rust/docs/migrations).
- [Inertia](https://laravel.com/rust/docs/inertia) и [тестирование](https://laravel.com/rust/docs/testing).

## Участие в Разработке

Спасибо, что хотите внести вклад в этот стартовый набор! Сообщения об ошибках и пул-реквесты приветствуются на [GitHub](https://github.com/HenriqueMoura/laravel-rust-starter-kit/issues). Прежде чем открыть пул-реквест, убедитесь, что на вашей машине проходят те же проверки, что и в CI:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## Уязвимости Безопасности

Если вы обнаружили уязвимость в этом стартовом наборе, пожалуйста, [сообщите о ней приватно](https://github.com/HenriqueMoura/laravel-rust-starter-kit/security/advisories/new), а не открывайте публичный issue. Об уязвимостях в самом Laravel for Rust сообщайте согласно [политике безопасности](https://github.com/laravel/rust-framework/security/policy) фреймворка.

## Благодарности

- [Laravel for Rust](https://laravel.com/rust) от Laravel.
- [Стартовый набор Vue](https://github.com/laravel/vue-starter-kit) от Laravel — источник макетов, компонентов и темы.
- [Inertia](https://inertiajs.com), [shadcn-vue](https://www.shadcn-vue.com) и [Tailwind CSS](https://tailwindcss.com).

## Лицензия

Laravel for Rust + Vue Starter Kit — программное обеспечение с открытым исходным кодом, распространяемое по [лицензии MIT](LICENSE.md).
