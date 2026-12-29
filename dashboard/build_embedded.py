#!/usr/bin/env python3
"""Génère app/Ipad2Screen/Resources/dashboard.html : page autonome (CSS+JS en ligne, drapeau câble) pour l'app native iOS 9."""
import hashlib, html, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "app", "Ipad2Screen", "Resources", "dashboard.html")
sys.path.insert(0, HERE)
import lang


def read(name):
    with open(os.path.join(HERE, name), encoding="utf-8") as f: return f.read()


def page():
    """index.html dans la langue choisie : {{nom}} devient le texte, {{texts}} ceux que demande app.js."""
    js, texts = read("app.js"), lang.texts()
    out = re.sub(r"\{\{(\w+\.[\w.]+)\}\}", lambda m: html.escape(texts[m[1]]), read("index.html").replace("{{lang}}", lang.code()))
    return out.replace("{{texts}}", json.dumps({k: v for k, v in texts.items() if '"%s"' % k in js}).replace("</", "<\\/"))


def build():
    """(page, empreinte) ; la page connaît son empreinte, le PC la remplace si elle est ancienne."""
    out = page().replace('<link rel="stylesheet" href="style.css">', "<style>\n" + read("style.css") + "\n</style>")
    out = out.replace('<script src="app.js"></script>',
                      '<script>window.__CABLE__=true;</script>\n<script>\n' + read("app.js") + '\n</script>')
    tag = hashlib.sha1(out.encode()).hexdigest()[:12]
    return out.replace("window.__CABLE__=true;", 'window.__CABLE__=true;window.__PAGE="%s";' % tag), tag


def main():
    import providers              # choisit la langue de config.json
    out = build()[0]
    open(os.path.normpath(OUT), "w", encoding="utf-8", newline="\n").write(out)
    print("écrit %s (%d octets)" % (os.path.normpath(OUT), len(out)))


if __name__ == "__main__":
    main()
