# Security Policy

## Supported Versions

Security fixes are applied to the latest `main` branch and released minor versions of Bizzy.

## Reporting a Vulnerability

If you discover a security vulnerability in Bizzy, please **do not** open a public GitHub issue.

Instead, report it privately to the maintainers (for example via GitHub Private Vulnerability Reporting on the repository's **Security** tab) with:

- A clear description of the vulnerability and potential impact
- Steps to reproduce or a proof-of-concept
- Any suggested mitigations or patches

We aim to acknowledge reports within 72 hours and coordinate a fix before public disclosure.

## Deployment Hardening Checklist

When running Bizzy in production via Docker:

- Place Bizzy behind a TLS-terminating reverse proxy (Caddy, Nginx, Traefik) and set `BIZZY_COOKIE_SECURE=true`.
- Back up your persistent `/data/bizzy.db` volume regularly (or use the built-in JSON backup export).
- Use strong, unique passwords for all workspace accounts.
