//! Page answered for an expired, revoked or unknown link (PRD §12). Self
//! contained, in French and English: it carries no data of the share.

pub const EXPIRED: &str = r#"<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>Lien expiré · Link expired</title>
<style>
:root { color-scheme: light dark; --bg: #f7f8fa; --surface: #ffffff; --text: #101828; --text-2: #475467; --border: #e4e7ec; }
@media (prefers-color-scheme: dark) { :root { --bg: #0b0f17; --surface: #121826; --text: #f2f4f7; --text-2: #a3acbd; --border: #263042; } }
body { margin: 0; min-height: 100vh; display: grid; place-items: center; background: var(--bg); color: var(--text);
  font: 16px/1.5 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; }
main { max-width: 420px; margin: 16px; padding: 32px; background: var(--surface); border: 1px solid var(--border); border-radius: 16px; }
p.brand { margin: 0 0 16px; font-size: 12px; letter-spacing: .08em; text-transform: uppercase; color: var(--text-2); }
h1 { margin: 0 0 8px; font-size: 22px; }
p { margin: 0 0 12px; color: var(--text-2); }
hr { border: 0; border-top: 1px solid var(--border); margin: 20px 0; }
</style>
</head>
<body>
<main>
<p class="brand">Consolida</p>
<h1>Lien expiré</h1>
<p>Ce partage a expiré ou a été révoqué. Demandez un nouveau lien à la personne qui vous l'a envoyé.</p>
<hr>
<h1 lang="en">Link expired</h1>
<p lang="en">This share has expired or was revoked. Ask the person who sent it for a new link.</p>
</main>
</body>
</html>
"#;
