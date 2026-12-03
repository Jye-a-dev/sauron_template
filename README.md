# Sauron Template (Rust / Wasm CSR)

Template ứng dụng web Client-Side Rendering (CSR) hiện đại xây dựng bằng **Rust + Sauron 0.70 (Wasm)**, **Trunk**, và **Tailwind CSS v4**, tổ chức theo kiến trúc **Thin Entry + Feature-Based Hybrid** cùng đầy đủ quality gates cho làm việc nhóm.

## Tech Stack

| Thành phần               | Công nghệ / Gói                             | Phiên bản                          |
| ------------------------ | ------------------------------------------- | ---------------------------------- |
| UI Framework (Rust/Wasm) | `sauron`                                    | `0.70.0`                           |
| Wasm Bundler             | `trunk`                                     | `0.22.2`                           |
| Serialization            | `serde` / `serde_json`                      | `1.0.229` / `1.0.154`              |
| Rust Validation          | `validator` (derive)                        | `0.21.0`                           |
| Wasm Bindings            | `wasm-bindgen` / `web-sys`                  | `0.2.130` / `0.3.107`              |
| Panic Hook               | `console_error_panic_hook`                  | `0.1.7`                            |
| Styling                  | `tailwindcss` / `@tailwindcss/cli`          | `^4.3.5`                           |
| CSS Utilities & Icons    | `clsx` / `tailwind-merge` / `lucide-static` | `^2.1.1` / `^3.7.3` / `^1.87.0`    |
| TS & Env Validation      | `typescript` / `zod` / `dotenv`             | `^6.0.3` / `^4.6.7` / `^18.0.10`   |
| Linting & Formatting     | `eslint` / `typescript-eslint` / `prettier` | `^10.16.0` / `^8.74.0` / `^3.10.2` |
| Git Hooks                | `husky` / `lint-staged` / `@commitlint/cli` | `^9.1.7` / `^17.6.3` / `^21.3.0`   |

## Yêu cầu hệ thống

- **Rust** (khuyến nghị `1.85+` / edition `2024`) kèm target `wasm32-unknown-unknown`:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- **Trunk** (`cargo install trunk`)
- **Node.js** `22+` (xem `.nvmrc`) và **npm**

## Quick Start

1. Cài đặt dependencies Node:
   ```bash
   npm install
   ```
2. Tạo file `.env` từ `.env.example` (mặc định chạy ở port `5000`):
   ```bash
   cp .env.example .env
   ```
3. Khởi động môi trường phát triển (Tailwind v4 watch + Trunk dev server):
   ```bash
   npm run dev
   ```
   Truy cập ứng dụng tại: **http://localhost:5000**

> Mẹo trên Windows PowerShell: nếu policy chặn `npm.ps1`, dùng `npm.cmd run dev` (hoặc `cmd /c npm run dev`).

## Biến môi trường (`.env`)

Tất cả biến môi trường được kiểm tra bằng **Zod** trong `scripts/env.mjs` và `src/config/env.ts`. Biến `PORT` đặt sẵn trong shell sẽ tự động ghi đè giá trị trong `.env`.

| Biến                | Mặc định                    | Mô tả                                                                  |
| ------------------- | --------------------------- | ---------------------------------------------------------------------- |
| `PORT`              | `5000`                      | Cổng HTTP cho `npm run dev` và `npm run preview` (lắng nghe `0.0.0.0`) |
| `VITE_APP_URL`      | `http://localhost:5000`     | URL công khai của ứng dụng frontend                                    |
| `VITE_API_BASE_URL` | `http://localhost:8000/api` | Base URL của backend API                                               |
| `VITE_APP_NAME`     | `Sauron Template`           | Tên hiển thị của ứng dụng                                              |

## Cấu trúc thư mục

```text
sauron_template/
├── .github/
│   └── pull_request_template.md
├── .husky/
│   ├── commit-msg
│   └── pre-commit
├── .vscode/
│   ├── extensions.json
│   └── settings.json
├── scripts/
│   ├── build.mjs                # Biên dịch Tailwind v4 minify + trunk build --release
│   ├── dev.mjs                  # Tailwind v4 watch + trunk serve theo $PORT
│   ├── env.mjs                  # Nạp .env và validate bằng Zod
│   └── preview.mjs              # Static server phục vụ dist/ theo $PORT
├── src/
│   ├── components/
│   │   └── ui/                  # UI primitives tái sử dụng (badge, button, card, input)
│   ├── config/
│   │   ├── env.rs               # Đọc cấu hình build-time cho Rust/Wasm
│   │   └── env.ts               # Schema Zod cho biến môi trường phía Node/TS
│   ├── features/
│   │   └── example/             # Feature mẫu: form + validator + serde_json + Elm state
│   │       ├── api.rs
│   │       ├── components.rs
│   │       ├── mod.rs
│   │       ├── schemas.rs
│   │       ├── services.rs
│   │       └── types.rs
│   ├── styles/
│   │   └── main.css             # Entry Tailwind CSS v4 (@import "tailwindcss";)
│   ├── types/
│   │   └── api.rs               # Kiểu dữ liệu ApiResponse<T>, ApiError, PaginationMeta
│   ├── utils/
│   │   └── cn.ts                # Helper kết hợp class (clsx + tailwind-merge)
│   ├── lib.rs                   # Root Application trait (Sauron 0.70) & mount_app()
│   └── main.rs                  # Thin binary entry cho Trunk
├── AGENTS.md                    # Quy tắc kiến trúc cho AI coding agents
├── CLAUDE.md                    # Trỏ tới @AGENTS.md
├── Cargo.toml
├── Trunk.toml
├── index.html
├── package.json
├── tsconfig.json
├── eslint.config.mjs
└── prettier.config.mjs
```

## Các lệnh npm chính

- `npm run dev` — Chạy Tailwind CSS v4 ở chế độ watch song song với `trunk serve` trên `0.0.0.0:$PORT`.
- `npm run build` — Biên dịch CSS tối ưu (`--minify`) và đóng gói bản release Wasm vào `dist/`.
- `npm run preview` — Khởi chạy Node static server phục vụ thư mục `dist/` trên `0.0.0.0:$PORT`.
- `npm run type-check` — Chạy `cargo check --target wasm32-unknown-unknown` và `npx tsc --noEmit`.
- `npm run lint` — Chạy `cargo clippy --target wasm32-unknown-unknown -- -D warnings` và `npx eslint .`.
- `npm run format` — Chạy `cargo fmt` và `npx prettier --write .`.

## Quy ước Commit (Conventional Commits)

Mọi commit message được kiểm tra tự động qua `husky` + `commitlint`:

```text
<type>(<scope>): <mô tả ngắn gọn>
```

Các `type` hợp lệ: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
Ví dụ: `feat(example): add validator rules for task creation form`.
