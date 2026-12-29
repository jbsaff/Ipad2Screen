"""Textes affichés, dans la langue choisie : "lang" dans config.json, le français par défaut.
Un fichier par langue dans lang/, le même pour l'iPad et pour le Studio. Chaque texte y porte un nom, ses valeurs aussi :
tr("games.days_ago", days=3) donne « il y a 3 j ». Le journal, lui, reste en français.
Nouvelle langue : copier lang/fr.json, traduire, puis l'ajouter à LANGS dans studio/src/lang.rs."""
import json, os

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lang")
DEFAULT = "fr"
_now = {"code": None, "texts": {}}


def languages(): return sorted(f[:-5] for f in os.listdir(FOLDER) if f.endswith(".json"))
def code(): return _now["code"]
def texts(): return _now["texts"]


def use(name):
    """Choisit la langue ; absente ou inconnue : le français. Vrai si elle change."""
    name = name if name in languages() else DEFAULT
    if name == _now["code"]: return False
    with open(os.path.join(FOLDER, name + ".json"), encoding="utf-8") as f: _now.update(code=name, texts=json.load(f))
    return True


def use_from(folder):
    """Pour les programmes lancés seuls : la langue du config.json de ce dossier, même s'il est absent ou abîmé."""
    try:
        with open(os.path.join(folder, "config.json"), encoding="utf-8-sig") as f: use(json.load(f).get("lang"))
    except (OSError, ValueError, AttributeError): use(DEFAULT)


def tr(key, **values):
    """Le texte de ce nom. Un nom inconnu est rendu tel quel : jamais d'erreur à l'écran, les tests les trouvent."""
    text = _now["texts"].get(key, key)
    return text.format(**values) if values else text


use(DEFAULT)
