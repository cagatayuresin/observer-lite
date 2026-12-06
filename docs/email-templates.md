---
title: Email Templates
permalink: /email-templates/
---

# Email Templates

Down, recovery, SSL warning, and channel-test mail are HTML files. Observer Lite fills `{{placeholders}}` and sends the result. There is no template language beyond that replacement.

The shipped files live in `templates/email/` in the repository and in the image at `/usr/local/share/observer-lite/templates/email/`.

## Files

| File | Mail |
| --- | --- |
| `down.html` | Monitor is down. |
| `recovery.html` | Monitor recovered. |
| `ssl.html` | Certificate is inside the warning window. |
| `test.html` | Channel test. |

A file with another name is ignored. Replacing one of these four changes that mail.

## Placeholders

Use the name in double braces. Observer Lite escapes `&`, `<`, `>`, and `"` in the value, so a monitor name cannot break the markup.

| Placeholder | `down.html` | `recovery.html` | `ssl.html` | `test.html` |
| --- | --- | --- | --- | --- |
| `{{title}}` | yes | yes | yes | yes |
| `{{name}}` | yes | yes | yes | |
| `{{url}}` | yes | yes | yes | |
| `{{started_at}}` | yes | | | |
| `{{reason}}` | yes | | | |
| `{{resolved_at}}` | | yes | | |
| `{{duration}}` | | yes | | |
| `{{days}}` | | | yes | |
| `{{body}}` | | | | yes |

Times are UTC. `{{days}}` is the whole number of days left. An unknown placeholder is left as written.

## Override without rebuilding

Copy the file you want to change into the data volume:

```bash
docker compose exec observer-lite mkdir -p /data/templates/email
docker compose cp templates/email/ssl.html observer-lite:/data/templates/email/ssl.html
```

`/data/templates/email/<name>.html` is read on every send and wins over the copy in the image. Empty files are ignored. Set `OBSERVER_TEMPLATE_DIR` when the defaults live somewhere else; `/data/templates/email` still wins when that file exists.

## What to put in the HTML

Mail clients drop remote images, SVG, and web fonts. Keep the file to a table layout and inline `style` attributes.

The shipped files use the palette for every filled area:

| Role | Color |
| --- | --- |
| Page | `#B4D7CD` |
| Card | `#FFEEB3` |
| Title | `#F47321` |
| Label | `#8EA8C3` |
| Down and SSL bar | `#F47321` |
| Recovery bar | `#B4D7CD` |
| Test bar | `#8EA8C3` |

The words on the cream card are `#1c2833`. Those four palette colors are all light, so a sentence in mint or mist on cream disappears.

A short file that still renders:

```html
<!DOCTYPE html>
<html lang="en">
<body style="margin:0;padding:24px;background:#B4D7CD;">
  <table role="presentation" width="560" cellpadding="0" cellspacing="0" style="background:#FFEEB3;">
    <tr>
      <td style="height:8px;background:#F47321;font-size:0;">&nbsp;</td>
    </tr>
    <tr>
      <td style="padding:24px;font-family:Arial,Helvetica,sans-serif;color:#1c2833;">
        <h1 style="margin:0;font-size:22px;color:#F47321;">{{title}}</h1>
        <p>{{name}} is down.</p>
        <p>{{url}}</p>
        <p style="color:#8EA8C3;">{{reason}}</p>
      </td>
    </tr>
  </table>
</body>
</html>
```

Send a channel test after editing `test.html`. The other three files are used the next time that event happens.
