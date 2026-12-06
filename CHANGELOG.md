# Changelog

All notable changes to Observer Lite are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Observer Lite uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

Work on `0.3.0-alpha` that is not on `main` yet.

### Added
- Rust server in one static binary. The Vue app is embedded. The running image has no Node or Python.
- Tokio scheduler. The monitor table is the schedule.
- SSL certificate mark on the monitor list. Mint means plenty of time left, cream means inside the warning window, orange means close to expiry or an invalid certificate, mist means not checked yet.
- HTML email templates in `templates/email`. A file of the same name in `/data/templates/email` replaces the shipped mail. See `docs/email-templates.md`.
- Optional expiry date when creating an API key. An expired key is rejected.
- Startup log prints the CPU worker count and `MAX_CONCURRENT_CHECKS`.

### Changed
- Port 587 uses STARTTLS. Port 465 with encryption enabled uses TLS from the first byte.
- Maintenance windows skip a monitor's scheduled check only when the window lists that monitor and alert suppression is on.
- The maintenance form selects monitors. A window with none covers nothing.
- Favicon is the radar mark in the palette (`#1c2833`, `#8EA8C3`, `#B4D7CD`, `#F47321`).
- Email templates use the cream, mint, mist, and orange palette. The sentence text stays dark so it can be read on cream.

### Fixed
- Saving a monitor, including a change to its interval, no longer runs an extra check at once. A check you just triggered and a save no longer send two SSL warnings.
- An SSL warning is sent at most once per monitor per UTC day, including after a restart.
- `GET /api/docs` is closed unless `DEBUG` is on. It was never a Swagger UI.
- Logout waits until the login route is open.
- The mobile menu scrim is a button, so it can be closed from the keyboard.
- The startup worker count reads `NonZeroUsize::get` directly.
- Docs no longer describe Swagger, ReDoc, slowapi, APScheduler, or a `--workers` flag as the current app. `repeat_cron` is documented as stored and not applied.

## [0.2.3] — 2026-09-27

### Fixed
- Treat timestamps read from SQLite as UTC so a heartbeat monitor can be marked down after the grace period, and incident duration is recorded when a monitor recovers.

## [0.2.2] — 2026-09-27

### Security
- Scope monitor list and detail reads so viewers only see monitors they created or are assigned to. Unassigned monitors return not found.
- Omit `heartbeat_token` from monitor responses unless the caller is an admin or the monitor creator. Reported by zeroninetoo.
- Serve built frontend files from a fixed map so a request path cannot leave the static directory.
- Replace `python-jose` with PyJWT and raise locked dependencies past the open Dependabot advisories.

## [0.2.0] — 2026-05-06
### Added
- Feature: Added multi-select monitor assignment on Group creation/edit form.
- Feature: Added silent notification configuration option for Telegram channels.

### Fixed
- Bugfix: Allow clearing optional fields (like Response Body Match) on Monitor edit.

## [0.1.0] — 2026-05-05

Initial public release.

### Added
- HTTP/HEAD/POST monitor types with flexible status code DSL (`2xx`, `!5xx`, `200|404`)
- Response body matching: `contains`, `equals`, `not_equals`
- Response time warning threshold per monitor
- Configurable retry before alerting (`retry_count` + `retry_interval_seconds`)
- Ping (ICMP) monitor type via system `ping` binary
- SSL certificate validity and expiry monitoring
- Heartbeat (push-based) monitor type with grace period
- Maintenance windows
- In-process job scheduler persisted to SQLite
- Incident state machine: open on N consecutive failures, close on recovery
- Recovery notifications with downtime duration
- Email notifications via SMTP
- Telegram notifications via Bot API
- Per-monitor notification channel assignment (`on_down`, `on_recovery`, `on_ssl_warn` flags)
- Multi-user system with roles: `superadmin`, `admin`, `viewer`
- Per-monitor user assignment with individual alert opt-in
- Monitor groups for organisational grouping
- API keys with prefix `obs_`, SHA-256 stored, optional expiry
- Audit log for all write operations
- Admin-configurable data retention (default 90 days), enforced by a nightly cleanup job
- Daily SSL expiry scan job
- Server-Sent Events (SSE) real-time dashboard updates
- JSON import/export for monitor configurations
- Stats API: uptime %, average response time, total incidents (configurable time window)
- 90-day uptime bar visualisation
- Response time chart (uPlot)
- Dark-mode Vue 3 frontend (Tailwind CSS, no CDN dependencies)
- Single Docker image: multi-stage build, embedded SQLite, `VOLUME ["/data"]`
- Forced password change for the default `admin` account on first login
- Rate limiting on login (5/min/IP) and heartbeat (1/10 s/token)
- SMTP and Telegram credentials encrypted at rest (Fernet / AES-128-CBC)
- SECURITY.md, CONTRIBUTING.md, and this CHANGELOG

[Unreleased]: https://github.com/cagatayuresin/observer-lite/compare/v0.2.3...HEAD
[0.2.3]: https://github.com/cagatayuresin/observer-lite/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/cagatayuresin/observer-lite/compare/v0.2.0...v0.2.2
[0.2.0]: https://github.com/cagatayuresin/observer-lite/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/cagatayuresin/observer-lite/releases/tag/v0.1.0
