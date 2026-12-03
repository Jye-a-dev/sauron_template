# Repository Architecture & AI Coding Rules

## Core Stack & Modern Sauron (0.70+)

- Implement `sauron::Application` with `type MSG = Msg;`, `fn update(&mut self, msg: Msg) -> Cmd<Msg>`, and `fn view(&self) -> Node<Msg>`.
- Mount the application via `Program::mount_to_body(App::new())` inside `src/lib.rs`, invoked by thin `src/main.rs`.
- FORBIDDEN: Legacy two-parameter `Cmd<Self, Msg>`, deprecated `start_app` helpers, or pre-0.70 `Application` signatures.
- Compile Wasm CSR bundles exclusively via `trunk` (`Trunk.toml` + `index.html`) and Node wrapper scripts (`scripts/*.mjs`).

## Styling & Tailwind CSS v4

- Use Tailwind CSS v4 (`@import "tailwindcss";` in `src/styles/main.css` compiled by `@tailwindcss/cli`).
- FORBIDDEN: Legacy Tailwind v3 `tailwind.config.js`, `@tailwind base/components/utilities` directives, or inline `jss!` CSS-in-Rust unless strictly scoped.
- Use `src/utils/cn.ts` (`clsx` + `tailwind-merge`) for TypeScript class composition helpers.

## Architecture & Validation

- Keep `src/main.rs` and `src/lib.rs` thin; isolate domain logic inside `src/features/<feature>/` (`api.rs`, `components.rs`, `schemas.rs`, `services.rs`, `types.rs`).
- Place shared UI primitives in `src/components/ui/` and shared API contracts in `src/types/api.rs`.
- Validate all Rust forms/payloads with `serde` + `validator` (`#[derive(Validate)]`) and all Node/TS environment variables with `zod` (`src/config/env.ts` & `scripts/env.mjs`).
- NEVER hardcode ports in `package.json` or scripts; always read `PORT` from `.env` (default `5000`) and respect pre-set environment overrides.

## Quality Gates

- Never introduce `#[allow(clippy::all)]` or `@ts-ignore` to hide errors.
- Before finishing any task, run and verify: `npm run type-check`, `npm run lint`, `npm run format`, and `npm run build`.
- Follow Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`, `refactor:`) enforced by `husky` + `commitlint`.
