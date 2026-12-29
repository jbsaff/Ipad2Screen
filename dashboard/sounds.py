"""Bruitages. En vocal et avec Discord relié : passe par le soundboard de Discord, tout le salon entend.
Sinon : joué sur ce PC seulement. Les sons par défaut de Discord sont pris sur son serveur au premier usage, jamais fournis ici.
Tes sons : fichiers .mp3 ou .wav (Linux : .ogg, .opus et .flac aussi) dans le dossier « sons » des réglages."""
import json, os, pathlib, queue, re, shutil, subprocess, threading, urllib.request
import discord_rpc, providers
from lang import tr
WIN = providers.WIN
if WIN: import ctypes

FOLDER = os.path.join(providers.DATA, "sons")
CACHE = os.path.join(providers.DATA, "cache")
SAVED = os.path.join(CACHE, "sons-discord.json")
KINDS = (".mp3", ".wav") if WIN else (".mp3", ".wav", ".ogg", ".opus", ".flac")
URL = "https://cdn.discordapp.com/soundboard-sounds/%s"
DEFAULTS = (("2", "sounds.air_horn"), ("7", "sounds.ba_dum_tss"), ("5", "sounds.trombone"), ("1", "sounds.quack"), ("3", "sounds.crickets"), ("4", "sounds.applause"))
_play, _known = queue.Queue(), {}


def _mine():
    try: return sorted(f for f in os.listdir(FOLDER) if f.lower().endswith(KINDS))
    except OSError: return []


def _set(key, kind=list):
    v = providers.CFG.get("sounds_" + key); return v if isinstance(v, kind) else kind()


def listing():
    """Tuiles : sons par défaut, puis les fichiers perso, puis ceux des serveurs Discord, dans l'ordre choisi au Studio.
    off : caché sur l'iPad ; gone : supprimé (le Studio peut le remettre) ; name : nom d'origine d'un son renommé."""
    _known.clear()
    for i, name in DEFAULTS: _known["s-" + i] = {"label": tr(name), "icon": i, "sound": i, "guild": "0"}
    for f in _mine(): _known["s-f-" + (re.sub(r"[^a-z0-9]+", "-", f.lower()).strip("-"))] = {"label": os.path.splitext(f)[0], "icon": "", "file": os.path.join(FOLDER, f)}
    for s in discord_rpc.sounds:
        if s.get("guild_id") not in (None, "0", ""): _known["s-" + s["sound_id"]] = {"label": s.get("name", "?"), "icon": "", "sound": s["sound_id"], "guild": s["guild_id"]}
    order, off, gone, names = _set("order"), _set("hidden"), _set("deleted"), _set("names", dict); out = []
    for k, v in sorted(_known.items(), key=lambda i: order.index(i[0]) if i[0] in order else len(order)):
        o = {"id": k, "label": str(names.get(k) or v["label"]), "icon": v["icon"]}
        if names.get(k): o["name"] = v["label"]
        if k in off: o["off"] = True
        if k in gone: o["gone"] = True
        out.append(o)
    return out[:200]


def state():
    r = discord_rpc.state
    return {"list": listing(), "to": "all" if r.get("channel") else "linked" if r["status"] in ("ok", "closed") else "me", "sync": r["status"] == "ok"}


def path(sound):
    """Fichier local d'un son Discord, téléchargé une seule fois."""
    p = os.path.join(CACHE, "son-%s.mp3" % sound)
    if not os.path.exists(p):
        os.makedirs(CACHE, exist_ok=True)
        with urllib.request.urlopen(urllib.request.Request(URL % sound, headers={"User-Agent": "ipad2screen"}), timeout=8) as r: data = r.read(2000000)
        tmp = "%s.%d.tmp" % (p, threading.get_ident())
        with open(tmp, "wb") as f: f.write(data)
        os.replace(tmp, p)
    return p


def _keep(l):
    """Liste et fichiers des sons de serveurs, gardés ici : ils restent quand Discord est fermé."""
    os.makedirs(CACHE, exist_ok=True)
    with open(SAVED + ".tmp", "w", encoding="utf-8") as f: json.dump(l, f, ensure_ascii=False)
    os.replace(SAVED + ".tmp", SAVED)
    def files():
        for s in l:
            try: path(s["sound_id"])
            except OSError as e: print("bruitage pas téléchargé :", type(e).__name__)
    threading.Thread(target=files, daemon=True).start()


def _mci(cmd):
    out = ctypes.create_unicode_buffer(128); code = ctypes.windll.winmm.mciSendStringW(cmd, out, 128, None)
    if code: raise OSError("lecture impossible (%d)" % code)
    return out.value


def _modern(p, volume=1):
    """Lecteur moderne de Windows, pour l'Ogg : le format des sons de serveurs Discord, inconnu de MCI."""
    from winrt.windows.foundation import Uri
    from winrt.windows.media.core import MediaSource
    from winrt.windows.media.playback import MediaPlayer
    m = MediaPlayer(); m.command_manager.is_enabled = False        # sinon le bruitage prendrait la place de la musique sur l'iPad
    m.volume = volume; m.source = MediaSource.create_from_uri(Uri(pathlib.Path(p).as_uri())); m.play()
    return m


def _ogg(p):
    with open(p, "rb") as f: return f.read(4) == b"OggS"


def _player():
    """MCI veut que tout se passe dans le même fil. Un nouveau son remplace le précédent.
    Un son fini est refermé : Windows refuse d'effacer un fichier encore ouvert."""
    modern, busy = None, False         # shortcut: un Ogg reste ouvert jusqu'au son suivant, à refermer si on accepte les .ogg perso sous Windows
    while True:
        try: p = _play.get(timeout=.5 if busy else None)
        except queue.Empty:
            try:
                if _mci("status bruit mode") != "playing": busy = False; _mci("close bruit")
            except OSError: busy = False
            continue
        busy = False
        try:
            try: _mci("close bruit")
            except OSError: pass
            if modern: modern.close(); modern = None
            if _ogg(p): modern = _modern(p); continue
            _mci('open "%s" type mpegvideo alias bruit' % p); _mci("play bruit"); busy = True
        except Exception as e: print("bruitage :", type(e).__name__, e)


def _player_linux():
    """PipeWire lit tous ces formats. Un nouveau son remplace le précédent."""
    now = None
    while True:
        p = _play.get()
        if now and now.poll() is None: now.terminate()
        if now: now.wait()
        cmd = next((c for c in (["pw-play"], ["ffplay", "-nodisp", "-autoexit", "-loglevel", "quiet"]) if shutil.which(c[0])), None)
        if not cmd: print("bruitage : installe pipewire-utils"); now = None; continue
        now = subprocess.Popen([*cmd, p], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def play(aid):
    s = _known.get(aid) or (listing() and _known.get(aid))
    if not s: return False
    if "sound" in s and discord_rpc.play(s["sound"], s["guild"]): return True
    _play.put(s.get("file") or path(s["sound"])); return True


def start():
    os.makedirs(FOLDER, exist_ok=True); discord_rpc.keep = _keep
    try:
        with open(SAVED, encoding="utf-8") as f: discord_rpc.sounds = json.load(f)
    except (OSError, ValueError): pass            # jamais relié : demandés à la première liaison
    threading.Thread(target=_player if WIN else _player_linux, daemon=True).start()
