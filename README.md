<p align="center">
  <img src="web/logo.png" alt="Bizzy Logo" width="110" />
</p>

# Bizzy

**Open-source, self-hosted Business Management System built in Rust.**

Bizzy compiles into a single, fast binary with an embedded SQLite database (WAL mode) and a zero-CDN responsive web interface — making it effortless to run in one Docker container on a laptop, VPS, or company LAN.

---

## Key Features

- **Odoo-Style App Switcher & Context-Aware Workspace** — During first-run setup, pick **only** the business modules you need (nothing extra clutters your workspace). Launch into the full-screen App Switcher (`⊞` menu or `Alt+A`), switch contexts via the top bar dropdown, get a module-specific sidebar inside each app, and install or remove modules anytime from **Bizzy Apps**.
- **18 Composable Business & Industry Modules** — Pick any combination of apps under one workspace (e.g., *Projects + HR & Payroll + Sales CRM* or *Hotel + Restaurant + Events*):
  1. **Retail & Till PoS** — Cart with product variants, split Cash/M-Pesa/Bank payments, printable receipts, returns & refunds, and supplier purchase orders with moving-average costing.
  2. **Wholesale & Bulk PoS** — Sell by pack (cartons/bales) or individual units with automatic quantity price breaks, trade customer credit limits, and convertible 14-day quotations.
  3. **Restaurant & Kitchen** — Menu PoS by table or takeaway, Pay Now or Open Tab, forward-only Kitchen Board (`Received → Preparing → Ready → Served`), idempotent tab settlement, and sold-out controls.
  4. **Hotel & Lodging** — Date-based room availability (prevents double-booking), walk-in check-in & reservations with deposits, balance-checked checkout, and automatic Housekeeping queue (`Requires Cleaning → Clean`).
  5. **Services & Appointments** — Service PoS with staff attribution, automatic staff commissions & payouts, and one-tap **Complete & Charge** appointments.
  6. **Courier & Logistics** — Parcel dispatch with `BZY-COU-XXXXX` tracking IDs, printable waybills, fleet vehicle assignment, and atomic Pay-on-Delivery (COD) collection.
  7. **Real Estate & Rentals** — Buildings & units, active unit leases with security deposits, rent collection advancing `paid_until`, arrears/OVERDUE tracking, and lease termination.
  8. **Manufacturing & BOM** — Bill of Materials (recipes), warehouses, Manufacturing Orders with staging & QC gates (`Pass / Rework / Scrap`), Quick Log batches, and weighted moving-average batch costing.
  9. **Project Management** — Client & internal projects, Kanban deliverable board (`Backlog → In Progress → Review → Done`), billable milestones with one-click invoicing & payment collection, time tracking & billing, and project expense attribution.
  10. **HR & Payroll** — Employee directory, leave approvals, salary advances with automatic recovery, monthly payroll runs with printable payslips, and atomic multi-account ledger disbursement.
  11. **Sales CRM & Deal Pipeline** — Visual Kanban deal pipeline (`Lead → Qualified → Proposal → Negotiation → Won/Lost`), weighted revenue forecasting, follow-up activities, and one-click deal-to-invoice conversion.
  12. **Subscriptions & Memberships** — Recurring plans (`Weekly / Monthly / Quarterly / Yearly`), member renewals, grace/overdue tracking, pause/cancel lifecycle, and normalized MRR KPIs.
  13. **Assets, Fleet & Maintenance** — Fixed asset register with straight-line depreciation & net book value, custodian checkouts/returns, preventive service schedules, and repair cost booking.
  14. **Helpdesk & Support Tickets** — Customer issue & warranty ticket inbox, SLA priority timers (`Urgent / High / Medium / Low`), internal notes/replies, and billable repair collection.
  15. **Clinic & Pharmacy** — Patient registry with allergies & insurance, clinical visits, batch/expiry-guarded pharmacy dispensing, and co-pay/insurance billing.
  16. **Auto Garage & Workshop** — Vehicle & plate registry, bay job cards (`Checked In → Diagnosing → In Bay → Ready → Delivered`), inventory parts deduction + mechanic labor billing, and vehicle service history.
  17. **School & Training Academy** — Courses & cohorts, student enrollment with discounts, termly tuition installments with balances, and class session attendance registers.
  18. **Events & Venue Ticketing** — Tiered tickets with capacity enforcement, unique `BZY-EVT-XXXXXX` printable passes, duplicate-safe gate check-in validator, vendor expenses, and live per-event P&L.
- **Cash, M-Pesa & Bank Money Engine** — Live balances derived straight from the ledger (cannot drift), split payments with M-Pesa confirmation codes, and **Move Money** inter-account transfers with overdraft protection and optional transaction fee booking.
- **Payment Gateways & Customer STK Push** — Built-in admin vault in **Settings → Payment Gateways** for **M-Pesa (Safaricom Daraja STK Push)**, **Paystack**, **Flutterwave**, **Stripe**, and **Pesapal (v3)**. Send M-Pesa STK Push prompts directly from PoS checkouts, Invoices, Contacts, or the Ledger, generate shareable hosted payment links, verify signed webhooks (`Daraja`, `Paystack HMAC-SHA512`, `Flutterwave verif-hash`, `Stripe-Signature`, `Pesapal IPN`), and auto-reconcile paid invoices into your ledger (with an optional Local Sandbox Simulator for offline testing).
- **Dashboard & Financial Overview** — Real-time KPIs with period-over-period comparisons, per-module filtering, interactive Revenue vs. Expenses & Net Cash Flow charts, expense category breakdowns, invoice pipeline tracking, and actionable alerts.
- **Financial Statements & P&L** — Printable Profit & Loss statements, tax collected vs. tax-deductible expense summaries, monthly cash flow tables, and formula-safe CSV ledger exports.
- **Core Operations (Invoices, CRM, Inventory, Tasks)** — Multi-line printable invoices, customer/supplier CRM, unified stock catalog, Kanban tasks, Argon2id auth, Light/Dark themes, and full JSON backups.

---

## Quick Start with Docker

### Option 1: Docker Compose (Recommended)

```bash
docker compose up -d --build
```

Open **http://localhost:8080** in your browser. On first launch, the 2-step setup wizard lets you create your administrator account and currency defaults, pick **only the business modules** you want installed, and launch straight into a clean, real-time database-backed workspace synced live via Server-Sent Events (`/api/events`).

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
| `GET/PUT /api/payments/integrations` | Admin payment gateway API keys (M-Pesa Daraja, Paystack, Flutterwave, Stripe, Pesapal) & connection testing |
| `POST /api/payments/mpesa/stk-push` & `/collect` | Send M-Pesa STK Push prompts or generate hosted payment links + signed webhook reconciliation (`/api/payments/webhooks/{provider}`) |

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md) before opening an issue or pull request.

## Security

Please report security issues responsibly following [SECURITY.md](SECURITY.md).

## License

Bizzy is open-source software licensed under the [MIT License](LICENSE).
