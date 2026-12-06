---
title: Configuration
permalink: /configuration/
---

# Configuration

Observer Lite is configured through environment variables. Most application settings can also be managed in the dashboard after the first login.

## Environment Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PORT` | No | `3000` | HTTP port the process listens on. |
| `SECRET_KEY` | Yes | none in Docker | Signing and encryption root secret. Use a long random value. |
| `DATABASE_PATH` | No | `/data/observer.db` | SQLite database path. |
| `DEBUG` | No | `false` | Extra log detail. Also opens `GET /api/docs`. Leave it off in production. |
| `MAX_CONCURRENT_CHECKS` | No | `32` | How many monitor checks may run at the same time. |

## Required Secret

`SECRET_KEY` is required in the Docker image. It protects JWT signing and credential encryption.

Use this pattern:

```bash
SECRET_KEY="$(openssl rand -hex 32)"
```

Do not rotate `SECRET_KEY` casually on an existing installation. Changing it can invalidate tokens and make previously encrypted notification credentials unreadable.

## Data Storage

The production image uses SQLite by default:

```text
/data/observer.db
```

Mount `/data` to persistent storage:

```bash
docker run -v observer_data:/data ...
```

Back up the database file while the app is stopped, or use a SQLite-safe backup process.

## Application Settings

The dashboard stores application settings in the `app_settings` table.

Common settings:

| Setting | Purpose |
| --- | --- |
| `data_retention_days` | Number of days to keep check result history. |
| `app_base_url` | Public URL used in generated links and notifications. |
| SMTP settings | Saved by the notification/settings UI for email delivery. |

Sensitive settings are masked when fetched by the API.

## Networking

Expose the container port you want users to reach:

```yaml
ports:
  - "3000:3000"
```

If Observer Lite runs behind a reverse proxy, terminate HTTPS at the proxy and forward traffic to the container.

Example Nginx location:

```nginx
location / {
  proxy_pass http://127.0.0.1:3000;
  proxy_http_version 1.1;
  proxy_set_header Host $host;
  proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
  proxy_set_header X-Forwarded-Proto $scheme;
}
```

## One process

Run a single Observer Lite process against a database.

The scheduler and the live updates live in that process. A second container on the same database file duplicates checks and splits dashboard events. The image starts one binary. There is no worker flag.

The process is already concurrent. Tokio uses one async worker per CPU for API requests. Outbound monitor checks are capped by `MAX_CONCURRENT_CHECKS` (default 32). Raise it when checks wait on each other. Lower it when the host runs out of sockets or the disk is busy. The startup log prints both numbers.

```yaml
environment:
  MAX_CONCURRENT_CHECKS: "32"
```

## GitHub Container Registry Tags

A green CI run builds the image and checks `/api/health`. It does not push to GHCR.

An image is published when you push a `v*` tag that matches the root `VERSION` file, or when you run the Docker workflow by hand.

| Tag | When it is published |
| --- | --- |
| `0.2.3` and `v0.2.3` | The tag matches `VERSION`. |
| `0.2` and `latest` | The same tag, and `VERSION` has no prerelease suffix. |

A prerelease such as `0.3.0-alpha.1` publishes `0.3.0-alpha.1` and `v0.3.0-alpha.1` only. It does not move `latest` or `0.3`.

```bash
git tag v0.2.3
git push origin v0.2.3
```
