# Email templates

These four HTML files are the mail Observer Lite sends:

| File | When it is used |
| --- | --- |
| `down.html` | A monitor opens an incident. |
| `recovery.html` | That monitor recovers. |
| `ssl.html` | A certificate is inside its warning window. |
| `test.html` | You press Test on an email channel. |

Put a replacement in `/data/templates/email/` using the same file name. That copy wins over the files shipped in the image. See [Email templates](../../docs/email-templates.md) for the placeholders and the rules.
