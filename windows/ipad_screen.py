"""Lanceur Windows d'Ipad2Screen (installé avec son propre Python).
  (rien)            lance le dashboard en arrière-plan       --auto  pareil, sans message (démarrage de Windows)
  --stop            l'arrête                                 --setup crée les réglages d'exemple
  --secret NOM      range un mot de passe dans le Gestionnaire d'identification
  --discord         relie Discord (salon vocal, bruitages)
  --claude [off]    affiche la vraie utilisation de Claude Code (ou l'enlève)
  --install-app     copie l'app sur l'iPad par SSH, à travers le câble"""
import ctypes, getpass, io, json, os, shlex, shutil, socket, subprocess, sys, tarfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE if os.path.isdir(os.path.join(HERE, "dashboard")) else os.path.dirname(HERE)     # installé, sinon dépôt
DASH, APP = os.path.join(ROOT, "dashboard"), os.path.join(ROOT, "app")
sys.path.insert(0, DASH)
import lang
from lang import tr
DATA = os.path.join(os.environ["APPDATA"], "ipad-screen")
LOG = os.path.join(DATA, "ipaddash.log")
APPLE = "https://apps.microsoft.com/detail/9np83lwlpz9k"
EVENT = "Local\\ipad-screen-stop"        # existe tant que le dashboard tourne ; le déclencher l'arrête
k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.CreateEventW.restype = k32.OpenEventW.restype = ctypes.c_void_p
for f in (k32.SetEvent, k32.CloseHandle): f.argtypes = [ctypes.c_void_p]
k32.WaitForSingleObject.argtypes = [ctypes.c_void_p, ctypes.c_uint32]


def box(text, kind=0x40): return ctypes.windll.user32.MessageBoxW(None, text, "Ipad2Screen", kind | 0x10000)


def running():
    h = k32.OpenEventW(2, False, EVENT)
    if h: k32.CloseHandle(h)
    return bool(h)


def stop():
    h = k32.OpenEventW(2, False, EVENT)
    if h: k32.SetEvent(h); k32.CloseHandle(h)
    for _ in range(50):
        if not running(): return True
        time.sleep(.1)
    return False


def setup():
    """Réglages perso : créés une fois, jamais écrasés."""
    os.makedirs(DATA, exist_ok=True)
    for name, example in (("config", "config.windows.example.json"), ("buttons", "buttons.windows.example.json")):
        path = os.path.join(DATA, name + ".json")
        if not os.path.exists(path): shutil.copyfile(os.path.join(DASH, example), path)


def check_settings():
    for name in ("config", "buttons"):
        path = os.path.join(DATA, name + ".json")
        try:
            with open(path, encoding="utf-8-sig") as f: json.load(f)
        except ValueError as e: return tr("windows.settings_invalid", path=path, error=e)
    return None


def start(auto):
    stop_event = k32.CreateEventW(None, True, False, EVENT)
    if ctypes.get_last_error() == 183:           # existe déjà
        if not auto: box(tr("windows.already_running"))
        return 0
    setup()
    # le journal repart de zéro à chaque lancement
    sys.stdout = sys.stderr = open(LOG, "w", encoding="utf-8", buffering=1)
    bad = check_settings()
    if bad: print(bad); box(bad, 0x10); return 1

    def wait():
        k32.WaitForSingleObject(stop_event, 0xFFFFFFFF); print("arrêt demandé"); os._exit(0)
    threading.Thread(target=wait, daemon=True).start()
    import usbmux
    try: found = usbmux.devices()
    except OSError as e:
        print(e)
        if not auto and box(tr("windows.usb_service_missing"), 0x34) == 6: os.startfile(APPLE)
    else:
        print("iPad branchés :", len(found))
    try:
        import push_cable
        push_cable.main()
    except Exception:
        import traceback; traceback.print_exc()
        if not auto: box(tr("windows.stopped_on_error", log=LOG), 0x10)
        return 1


def secret(name):
    import keyring, providers
    value = getpass.getpass(tr("windows.type_secret", name=name))
    if not value: print(tr("windows.secret_not_saved")); return 1
    keyring.set_password(providers.CFG["secrets_service"], name, value); print(tr("windows.secret_saved")); return 0


def link_discord():
    """Assistant : l'application Discord personnelle, son identifiant et son secret."""
    import keyring, providers
    print(tr("windows.discord_steps"))
    input(tr("windows.discord_open_page")); os.startfile("https://discord.com/developers/applications")
    cid = input(tr("windows.discord_type_id")).strip()
    if not (cid.isdigit() and 15 < len(cid) < 25): print(tr("windows.discord_not_an_id")); return 1
    value = getpass.getpass(tr("windows.discord_type_secret")).strip()
    if not value: print(tr("windows.discord_not_saved")); return 1
    import discord_rpc
    problem = discord_rpc.check(cid, value)
    if problem: print("\n" + problem + "\n" + tr("windows.discord_not_saved")); return 1
    setup(); path = os.path.join(DATA, "config.json")
    with open(path, encoding="utf-8-sig") as f: c = json.load(f)
    c["discord_client_id"] = cid
    with open(path + ".tmp", "w", encoding="utf-8") as f: json.dump(c, f, indent=2, ensure_ascii=False)
    os.replace(path + ".tmp", path)
    keyring.set_password(c["secrets_service"], "discord_client_secret", value)
    try: keyring.delete_password(c["secrets_service"], "discord_refresh_token")      # autorisation d'une ancienne application
    except keyring.errors.PasswordDeleteError: pass
    print(tr("windows.discord_saved"))
    stop(); subprocess.Popen([os.path.join(os.path.dirname(sys.executable), "pythonw.exe"), os.path.abspath(__file__), "--auto"]); return 0


# ---- App iPad ----
def tunnel(port):
    """Port local relié au port de l'iPad par le câble."""
    import usbmux
    def pipe(a, b):
        try:
            while d := a.recv(65536): b.sendall(d)
        except OSError: pass
        for s in (a, b):
            try: s.shutdown(socket.SHUT_RDWR)
            except OSError: pass
    def serve():
        while True:
            c = srv.accept()[0]
            try: d = usbmux.connect(port)
            except OSError: c.close(); continue
            for a, b in ((c, d), (d, c)): threading.Thread(target=pipe, args=(a, b), daemon=True).start()
    srv = socket.create_server(("127.0.0.1", 0)); threading.Thread(target=serve, daemon=True).start()
    return srv.getsockname()[1]


# les %s sont les deux messages, dans la langue choisie
REMOTE = """set -e
command -v ldid >/dev/null || { echo %s; exit 1; }
A=/Applications/iPadScreen.app; mkdir -p $A; cd $A; tar xf -
ldid -Sent.plist iPadScreen.new; chmod 755 iPadScreen.new; mv -f iPadScreen.new iPadScreen; rm -f ent.plist
su mobile -c uicache; killall iPadScreen 2>/dev/null || true; sleep 1; uiopen ipadscreen:// || true; echo %s
"""


def package():
    """Archive tar de l'app, prête à déplier dans /Applications/iPadScreen.app."""
    import build_embedded
    res = os.path.join(APP, "Ipad2Screen", "Resources")
    files = {f: os.path.join(res, f) for f in sorted(os.listdir(res)) if f != "dashboard.html"}
    files.update({"iPadScreen.new": os.path.join(APP, "prebuilt", "Ipad2Screen"), "ent.plist": os.path.join(APP, "ent.plist")})
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.USTAR_FORMAT) as t:
        def add(name, data):
            i = tarfile.TarInfo(name); i.size, i.mode, i.mtime = len(data), 0o644, int(time.time()); t.addfile(i, io.BytesIO(data))
        for name, path in files.items():
            with open(path, "rb") as f: add(name, f.read())
        add("dashboard.html", build_embedded.build()[0].encode())
    return out.getvalue()


def install_app():
    import usbmux
    ssh = shutil.which("ssh") or os.path.join(os.environ["SystemRoot"], "System32", "OpenSSH", "ssh.exe")
    if not os.path.exists(ssh): print(tr("windows.ssh_missing")); return 1
    try: usbmux.connect(22).close()
    except OSError as e:
        print(tr("windows.ipad_unreachable", reason=e if tr("usb.app_closed") not in str(e) else tr("windows.openssh_missing"))); return 1
    base = [ssh, "-p", str(tunnel(22)), "-o", "StrictHostKeyChecking=no", "-o", "UserKnownHostsFile=NUL", "-o", "LogLevel=ERROR",
            "-o", "HostKeyAlgorithms=+ssh-rsa", "-o", "PubkeyAuthentication=no",
            "-o", "KexAlgorithms=+diffie-hellman-group14-sha1,diffie-hellman-group1-sha1", "-o", "Ciphers=+aes128-cbc,3des-cbc"]
    print(tr("windows.password_is_known"))
    if input(tr("windows.change_password")).strip().lower().startswith(tr("windows.yes")):
        print(tr("windows.type_passwords"))
        if subprocess.run([*base, "-t", "root@127.0.0.1", "passwd root && passwd mobile"]).returncode: return 1
    print(tr("windows.copying_app"))
    return subprocess.run([*base, "root@127.0.0.1", REMOTE % (shlex.quote(tr("windows.ldid_missing")), shlex.quote(tr("windows.app_installed")))], input=package()).returncode


def main():
    lang.use_from(DATA)
    a = sys.argv[1:] or ["--start"]
    if a[0] in ("--start", "--auto"): return start(a[0] == "--auto")
    if a[0] == "--stop": return 0 if stop() else 1
    if a[0] == "--setup": setup(); return 0
    if a[0] == "--secret" and len(a) == 2: return secret(a[1])
    if a[0] == "--discord": code = link_discord(); input(tr("windows.press_enter_to_close")); return code
    if a[0] == "--claude":
        import claude_usage
        done = claude_usage.install(sys.executable.replace("pythonw", "python"), a[1:] != ["off"])
        if sys.stdout: print(done)
        return 0
    if a[0] == "--install-app":
        code = install_app(); print(tr("windows.install_failed" if code else "windows.install_done"))
        input(tr("windows.press_enter_to_close")); return code
    print(__doc__); return 2


if __name__ == "__main__": sys.exit(main())
