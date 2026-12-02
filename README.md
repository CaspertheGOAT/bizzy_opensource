# Bizzy

**Open-source, self-hosted Business Management System built in Rust.**

Bizzy compiles into a single, fast binary with an embedded SQLite database (WAL mode) and a zero-CDN responsive web interface — making it effortless to run in one Docker container on a laptop, VPS, or company LAN.

---

## Key Features

- **Dashboard & Financial Overview** — Real-time KPIs (Revenue, Expenses, Net Profit & Margin, Accounts Receivable, Cash Balance) with period-over-period comparisons, interactive Revenue vs. Expenses & Net Cash Flow charts, expense category breakdowns, invoice pipeline tracking, and actionable alerts.
- **Financial Statements & P&L** — Printable Profit & Loss statements, tax collected vs. tax-deductible expense summaries, monthly cash flow tables, and formula-safe CSV ledger exports.
- **Invoices & Billing** — Multi-line invoice builder with automatic numbering, tax & discount calculations, status lifecycle (`draft`, `sent`, `overdue`, `paid`, `cancelled`), printable/PDF invoice sheets, automatic income recording when paid, and automatic inventory stock deduction.
- **Expenses & Cash Flow Ledger** — Unified inflow/outflow ledger with category filtering, vendor links, payment methods, tax-deductible flags, and CSV export.
- **Contacts (CRM)** — Track customers and suppliers with lifetime billed totals and outstanding receivables.
- **Products & Inventory** — Catalog of physical products and services with unit cost, sale price, profit margin calculation, low-stock reorder alerts, and quick stock adjustments.
- **Tasks & Operations** — Kanban task tracker (`To Do`, `In Progress`, `Completed`) with priorities, due dates, and contact links.
- **Self-Hosted Security & Portability** — Argon2id password hashing, SHA-256 hashed HTTP-only session cookies, role-based access (`admin`, `manager`, `member`), light/dark mode, and one-click JSON backup exports.

---

## Quick Start with Docker

### Option 1: Docker Compose (Recommended)

```bash
docker compose up -d --build
```

Open **http://localhost:8080** in your browser. On first launch, the setup wizard lets you create your administrator account, set your company currency/tax defaults, and optionally load 6 months of realistic sample financial data to explore immediately.

### Option 2: `docker build` & `docker run`

```bash
docker build -t bizzy:latest .

docker run -d \
  --name bizzy \
  -p 8080:8080 \
  -v bizzy_data:/data \
  --restart unless-stopped \
  bizzy:latest
```

Your SQLite database persists inside the `bizzy_data` Docker volume at `/data/bizzy.db`.

---

## Local Development (Cargo)

Requires Rust 1.85+ (edition 2024). No external database server or Node.js runtime is required.

```bash
# Run the server locally (creates ./data/bizzy.db automatically)
cargo run

# Hot-reload web UI assets from ./web without recompiling Rust
BIZZY_DEV_ASSETS_DIR=./web cargo run

# Run the test suite
cargo test
```

---

## Configuration

All configuration is handled via environment variables (see [.env.example](.env.example)):

| Variable | Default | Description |
|---|---|---|
| `BIZZY_HOST` | `0.0.0.0` | Network interface to bind |
| `BIZZY_PORT` | `8080` | HTTP listening port |
| `BIZZY_DB_PATH` | `./data/bizzy.db` (`/data/bizzy.db` in Docker) | Path to the SQLite database file |
| `BIZZY_SESSION_TTL_DAYS` | `14` | Session cookie lifetime in days |
| `BIZZY_COOKIE_SECURE` | `false` | Set `true` when deploying behind HTTPS/TLS |
| `BIZZY_SEED_DEMO` | `false` | Set `true` to auto-seed sample data on a fresh database |
| `BIZZY_DEV_ASSETS_DIR` | *(unset)* | Load `web/` static files from disk instead of embedded bytes |
| `RUST_LOG` | `bizzy=info,tower_http=info` | Structured log verbosity filter |

---

## Architecture Overview

```text
bizzy/
├── src/
│   ├── main.rs            # Binary entrypoint & graceful SIGTERM/Ctrl+C shutdown
│   ├── lib.rs             # Axum router, middleware layers & AppState
│   ├── config.rs          # Environment-driven configuration
│   ├── auth.rs            # Argon2id password hashing & hashed session cookie auth
│   ├── db/                # Bundled SQLite (WAL), versioned migrations & demo seeder
│   ├── api/               # JSON REST API endpoints (/api/dashboard, /invoices, ...)
│   └── web.rs             # Compile-time embedded SPA assets (zero CDN dependencies)
├── web/                   # Responsive HTML/CSS/JS UI & native interactive SVG charts
├── tests/                 # End-to-end HTTP integration tests
├── Dockerfile             # Multi-stage non-root production container with HEALTHCHECK
└── docker-compose.yml     # One-command self-hosted deployment
```

### API Endpoints

| Endpoint | Description |
|---|---|
| `GET /api/health` | Service, database & uptime health check |
| `GET /api/auth/status` | Workspace setup & authentication status |
| `POST /api/auth/setup` | First-run administrator & company setup |
| `POST /api/auth/login` / `logout` | Session cookie authentication (also accepts `Authorization: Bearer <token>`) |
| `GET /api/dashboard?period=...` | Executive KPIs, monthly cash flow, category breakdowns, alerts & P&L |
| `GET/POST/PUT/DELETE /api/invoices` | Invoice CRUD + `POST /api/invoices/{id}/status` |
| `GET/POST/PUT/DELETE /api/transactions` | Cash flow ledger + `GET /api/transactions/export.csv` |
| `GET/POST/PUT/DELETE /api/contacts` | Customer & supplier CRM |
| `GET/POST/PUT/DELETE /api/products` | Catalog + `POST /api/products/{id}/adjust-stock` |
| `GET/POST/PUT/DELETE /api/tasks` | Operational task board |
| `GET/PUT /api/settings` | Business profile, team users, password change & `GET /api/settings/export.json` |

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md) before opening an issue or pull request.

## Security

Please report security issues responsibly following [SECURITY.md](SECURITY.md).

## License

Bizzy is open-source software licensed under the [MIT License](LICENSE).
