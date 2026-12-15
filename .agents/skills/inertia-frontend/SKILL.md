---
name: inertia-frontend
description: Builds Inertia v3, Vue 3, TypeScript, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Vue 3 + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for Laravel for Rust's server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and testing). The framework docs show their client examples in React; this application uses Vue, so translate them to `@inertiajs/vue3`. For client-side Inertia v3 APIs (`<Form>`, `useForm`, layouts, manual visits, scroll management), consult the official Inertia docs at https://inertiajs.com/docs/v3 and pick the Vue tab—just note that server-side examples there are written in Laravel PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia client entry point; chooses each page's layout from its name.
- `resources/js/pages/` — Page components matching `inertia::render("users/Index", ...)` → `resources/js/pages/users/Index.vue`.
- `resources/js/pages/Error.vue` — Custom Inertia error page.
- `resources/js/layouts/` — `AppLayout.vue` (sidebar or header variant) and `AuthLayout.vue` (simple, card, or split variant).
- `resources/js/components/` — Shared components. `components/ui/` holds shadcn-vue components: add more with `npx shadcn-vue@latest add <name>` and leave their generated code as it is.
- `resources/js/composables/`, `resources/js/lib/`, `resources/js/types/` — Composables, utilities, and shared types.
- `resources/js/routes.ts` — URL helpers for the routes in `src/routes/web.rs`. Add a helper when you add a route, and use the helpers instead of writing URLs in components.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point and theme tokens.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, error page, and history encryption.

Keep types used by only one page in the page file.

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("resource/Page", props! { ... })`. Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or tokens) into serialized props.
- Shared props are `name`, `auth.user`, `sidebarOpen`, and `status`. Type new ones in `resources/js/types/global.d.ts`.
- Set page titles on the server with `head::merge(Head::new().title("..."))` in the handler. The client runs with `serverHead: true`, so don't add a `<Head title>` to pages.
- For a one-time message after a form submission, call `toast::success("...")` or `toast::error("...")` from `src/http/toast.rs` before returning the redirect. The layout shows it as a toast through `resources/js/lib/flashToast.ts`.
- Return `redirect!(...)` or `Redirect::back()` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors attached to the form.

## Vue, Inertia v3 & Tailwind v4 Conventions

- Use `<script setup lang="ts">` and type every page's props with `defineProps<{ ... }>()` to match the Rust `props! { ... }` payload.
- Give a page its breadcrumbs (or an auth page its title and description) with `defineOptions({ layout: { ... } })`. When they depend on props, call `setLayoutProps` and reset them with `onUnmounted(resetLayoutProps)`, as `pages/users/Edit.vue` does.
- Always use Inertia's `<Link>` component (not `<a>` tags) for internal links so navigation stays client-side.
- Prefer Inertia's `<Form>` component from `@inertiajs/vue3` with `v-slot="{ errors, processing }"` for form submissions (it handles CSRF, validation errors, `processing`, and resets cleanly). Use `useForm` or `router` only when you need programmatic control, and never submit raw `<form>` elements without Inertia.
- Always handle the initial `undefined` state with a loading or skeleton state when rendering deferred props.
- Configure Tailwind CSS v4 theme tokens in `resources/css/app.css` with `@theme` (do not create a `tailwind.config.js`). Use the theme's semantic colors (`bg-background`, `text-muted-foreground`, `border-border`) so pages work in light and dark mode.
- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or random values from Rust props, or initialize browser-only state inside `onMounted`.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `npm run build` (or ensure `npm run dev` is running).

## Verification Commands

```sh
npm run types:check   # TypeScript typecheck (vue-tsc --noEmit)
npm run check         # Vite Plus lint/format check
npm run build         # Production frontend build
npm run build:ssr     # Production client + SSR build
```
