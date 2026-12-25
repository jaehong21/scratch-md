"""Build the Scratch landing page from the checked-in Quiet site."""
from pathlib import Path
import re
from shutil import copyfile

here = Path(__file__).resolve().parent
source = here.parent / "public"
out = here / "public"
quiet = (source / "index.html").read_text()


def between(start, end):
    offset = quiet.index(start) + len(start)
    return quiet[offset:quiet.index(end, offset)]


def icon(marker):
    return "<svg" + between(marker, "</svg>").split("<svg", 1)[1] + "</svg>"


repo = "https://github.com/jaehong21/scratch-md"
github = icon('<a class="pill-link" href="https://github.com/')
apple = icon('<a class="dl mac"')
actions = f"""
    <div class="actions">
      <a class="dl mac" href="{repo}/blob/main/docs/scratch/README.md#local-build">
        {apple}<span><small>Build from source</small><strong>macOS</strong></span>
      </a>
      <a class="dl linux" href="{repo}/blob/main/docs/scratch/FEATURES.md">
        {github}<span><small>What’s different</small><strong>Scratch features</strong></span>
      </a>
    </div>"""
title = "Scratch — Markdown editor for jaehong21"
description = "A personal Markdown editor for macOS, forked from Quiet.md."
demo = "https://quiet.md/demo/?lib=han-meimei"
html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{title}</title>
<meta name="description" content="{description}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:image" content="https://scratch.jaehong21.com/home.jpg">
<meta property="og:url" content="https://scratch.jaehong21.com/">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="/icon.png">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="preload" as="image" href="/bg.png">
<style>
{between('<style>', '</style>')}
  .tagline a, .intro a {{ color: inherit; text-underline-offset: .16em; }}
  .window {{ display: block; }}
  @media (max-width: 640px) {{
    .window iframe {{ display: none; }}
    .window img {{ height: auto; }}
    h1 {{ font-size: min(9vw, 36px); }}
  }}
</style>
</head>
<body>
<div class="page">
  <nav>
    <a class="brand" href="/"><img src="/logo.png" alt="">Scratch</a>
    <a class="pill-link" href="{repo}" aria-label="Scratch on GitHub">{github}<span>GitHub</span></a>
  </nav>
  <header>
    <div class="badge"><b>Beta</b><span>Open source · macOS</span></div>
    <h1>Markdown editor<br><span>for jaehong21</span></h1>
    <p class="tagline">Forked from <a href="https://quiet.md/?lang=en">Quiet.md</a></p>
    {actions}
  </header>
  <main class="live">
    <article class="showcase">
      <div class="wash fade intro">
        <h2>Leaf through someone else’s notebook</h2>
        <p>Explore a history of science student’s notes in the <a href="{demo}">Quiet.md demo</a>.</p>
      </div>
      <div class="stage">
        <div class="window">
          <div class="lights"><i></i><i></i><i></i></div>
          <a href="{demo}"><img src="/notebook.webp" alt="Open the sample notebook in Quiet.md"></a>
        </div>
      </div>
    </article>
    <section class="voices">
      <div class="wash fade intro"><h2>What people are saying about Quiet.md</h2>
        <p>Posts from X, quoted as they were written.</p></div>
      <div class="wall" id="wall"></div>
    </section>
  </main>
  <section class="cta">
    <h2>Build Scratch for macOS</h2>
    {actions}
  </section>
  <footer>
    <a href="/LICENSE.txt">Quiet.md · MIT License</a>
    {between('<footer>', '</footer>').split('</span>')[1]}
  </footer>
</div>
<script src="/voices/voices.js"></script>
<script>
{between('<script src="/voices/voices.js"></script>', '</script>').split('<script>')[1]}
if (matchMedia("(min-width: 641px)").matches) {{
  const frame = document.createElement("iframe");
  frame.title = "Quiet.md sample notebook";
  frame.loading = "lazy";
  frame.src = "{demo}";
  document.querySelector(".window").append(frame);
}}
const seen = new IntersectionObserver{between('const seen = new IntersectionObserver', '</script>')}
</script>
</body>
</html>
"""

out.mkdir(exist_ok=True)
for name in ("bg.png", "logo.png", "icon.png", "apple-touch-icon.png", "home.jpg"):
    copyfile(source / name, out / name)
copyfile(source / "notebooks/han-meimei/home.webp", out / "notebook.webp")
copyfile(here.parents[1] / "LICENSE", out / "LICENSE.txt")
(out / "voices").mkdir(exist_ok=True)
for path in (source / "voices").iterdir():
    if path.suffix in (".jpg", ".png", ".webp") or path.name == "voices.js":
        copyfile(path, out / "voices" / path.name)
# Catch upstream markup and asset changes before publishing a broken page.
for required in ("<h1>Markdown editor", "Forked from", "#local-build",
                 ".stage {", "window.VOICES", "wall.append(", "seen.observe("):
    if required not in html:
        raise ValueError(f"Missing landing page content: {required}")
voices = (out / "voices/voices.js").read_text()
avatars = re.findall(r'"avatar":\s*"(/voices/[^"]+)"', voices)
if not avatars:
    raise ValueError("No Quiet post avatars found; check the voices data format")
assets = re.findall(r'(?:src="|href="|url\()(/[^")]+)', html)
for url in set(assets + avatars):
    if not (out / url.lstrip("/")).stat().st_size:
        raise ValueError(f"Empty landing page asset: {url}")
(out / "index.html").write_text(html)
