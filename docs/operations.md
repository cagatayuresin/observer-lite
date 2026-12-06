---
title: Operations
permalink: /operations/
---

# Operations

This page covers day-two operations: releases, backups, logs, upgrades, and health checks.

## GitHub Pages Documentation

The documentation site is built from the `docs/` directory and published by the Pages workflow.

After pushing to `main`, open the repository settings and confirm:

1. **Settings** -> **Pages**
2. Source is **GitHub Actions**
3. The latest **Pages** workflow completed successfully

The public URL is expected to be:

```text
https://cagatayuresin.github.io/observer-lite/
```

## GHCR Image Publishing

Docker images publish to GitHub Container Registry from the Docker workflow.

Triggers:

- Push a tag matching `v*`
- Manual workflow dispatch

A green CI run does not publish an image. The `v*` tag must match the root `VERSION` file. A stable version also updates `latest` and the major.minor tag. A prerelease version, one whose `VERSION` contains `-`, publishes only the exact version tags.

Release flow:

```bash
printf "0.1.1\n" > VERSION
git add VERSION
git commit -m "Bump version to 0.1.1"
git tag v0.1.1
git push origin main v0.1.1
```

The workflow rejects a tag if it does not match `VERSION`.

## Logs

Docker:

```bash
docker logs -f observer-lite
```

Docker Compose:

```bash
docker compose logs -f observer-lite
```

Look for:

- Migration errors
- Scheduler startup lines
- Notification delivery failures
- SQLite permission errors

## Health Checks

The image healthcheck calls:

```text
/api/health
```

Manual check:

```bash
curl -fsS http://localhost:3000/api/health
```

`GET /api/docs` is off unless `DEBUG` is true. It is a three-field JSON note, not a Swagger page.

## Load

Watch the running container while it works:

```bash
docker stats observer-lite
```

The columns that matter are `CPU %` and `MEM USAGE`. A short burst against the health endpoint shows whether the process keeps up:

```bash
python3 - << 'PY'
import concurrent.futures, time, urllib.request
url = "http://127.0.0.1:3000/api/health"
def once():
    started = time.perf_counter()
    with urllib.request.urlopen(url, timeout=5) as resp:
        resp.read()
    return (time.perf_counter() - started) * 1000
started = time.perf_counter()
with concurrent.futures.ThreadPoolExecutor(32) as pool:
    samples = list(pool.map(lambda _: once(), range(400)))
elapsed = time.perf_counter() - started
samples.sort()
print(f"{len(samples) / elapsed:.0f} req/s  p50 {samples[len(samples)//2]:.1f} ms  p95 {samples[int(len(samples)*0.95)]:.1f} ms")
PY
```

Run `docker stats observer-lite` in another terminal during that burst. If CPU stays low and checks start queueing, raise `MAX_CONCURRENT_CHECKS`. If memory or open connections climb, lower it.

## Backups

The important runtime file is:

```text
/data/observer.db
```

Recommended backup process:

1. Stop the container.
2. Copy the database file from the mounted volume.
3. Start the container again.
4. Periodically test restore in a separate environment.

For higher availability, use a SQLite-aware backup mechanism instead of copying a live file.

## Restore

1. Stop Observer Lite.
2. Replace `/data/observer.db` with the backup.
3. Start Observer Lite.
4. Check logs for migration output.
5. Log in and verify monitors, users, and notification channels.

## Upgrades

Pull the new image:

```bash
docker pull ghcr.io/cagatayuresin/observer-lite:latest
```

Docker Compose:

```bash
docker compose pull
docker compose up -d
```

Migrations run automatically during container startup.

## Data Retention

Observer Lite runs a daily retention job. The default retention period is 90 days.

Change it from the settings UI or API by updating:

```text
data_retention_days
```

## Security Operations

- Use HTTPS in front of the app.
- Store `SECRET_KEY` in a secret manager or protected environment.
- Keep the default admin account password changed.
- Review API keys periodically.
- Remove unused notification channels.
- Keep the container image updated.

## Scaling Notes

Observer Lite is designed for a single process.

Do not scale the same database behind multiple app containers unless scheduler ownership and event fan-out are redesigned. Multiple active schedulers can duplicate checks and notifications.
