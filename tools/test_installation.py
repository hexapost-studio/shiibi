"""Test de bout en bout du parcours « créer son personnage », partie application.

Fait comme un utilisateur : dépose le .zip de l'atelier (tools/test_parcours.mjs) dans le
dossier des personnages, choisit ce personnage (réglage écrit par le menu Personnage),
ouvre shiibi, puis vérifie que l'archive a été installée et que l'app tourne avec.
Mesure aussi la mémoire occupée avec ce personnage et avec Nora (le plus lourd).

    python3 tools/test_installation.py <binaire shiibi> <testeur.zip> [--nora <dossier skins/nora>] [--base <dossier>]

Le dossier de réglages est redirigé vers un dossier temporaire, ou vers --base (HOME,
APPDATA ou XDG_CONFIG_HOME selon le système) : rien n'est écrit chez l'utilisateur.
Sortie : code 0 si tout va bien ; un résumé lisible sur la sortie standard.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import time

try:
    import psutil  # mémoire de l'app (facultatif)
except ImportError:
    psutil = None


def config_dir(base):
    if sys.platform == "darwin":
        return os.path.join(base, "Library", "Application Support", "shiibi")
    if sys.platform == "win32":
        return os.path.join(base, "shiibi")
    return os.path.join(base, "shiibi")


def env_for(base):
    env = dict(os.environ)
    if sys.platform == "darwin":
        env["HOME"] = base
    elif sys.platform == "win32":
        env["APPDATA"] = base
    else:
        env["XDG_CONFIG_HOME"] = base
    return env


def mo(p):
    if psutil is None:
        return None
    try:
        return round(psutil.Process(p.pid).memory_info().rss / 1024 / 1024, 1)
    except psutil.Error:
        return None


def run(binary, env, args=(), secs=10):
    """Lance shiibi, attend, renvoie (encore vivant ?, mémoire en Mo, sortie d'erreur)."""
    p = subprocess.Popen([binary, *args], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    time.sleep(secs)
    alive = p.poll() is None
    mem = mo(p) if alive else None
    if alive:
        p.terminate()
    try:
        out = p.communicate(timeout=10)[0].decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        p.kill()
        out = p.communicate()[0].decode("utf-8", "replace")
    return alive, mem, out


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    binary, zip_path = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    nora = None
    if "--nora" in sys.argv:
        nora = os.path.abspath(sys.argv[sys.argv.index("--nora") + 1])
    if "--base" in sys.argv:
        base = os.path.abspath(sys.argv[sys.argv.index("--base") + 1])
        os.makedirs(base, exist_ok=True)
    else:
        base = tempfile.mkdtemp(prefix="shiibi-test-")
    env = env_for(base)
    cfg = config_dir(base)
    skins = os.path.join(cfg, "skins")
    os.makedirs(skins, exist_ok=True)

    # 1. l'utilisateur dépose le .zip téléchargé, sans le décompresser
    shutil.copy(zip_path, os.path.join(skins, "testeur.zip"))
    # 2. il choisit « Testeur » dans le menu Personnage (ce que le menu enregistre)
    with open(os.path.join(cfg, "settings.toml"), "w", encoding="utf-8") as f:
        f.write('skin = "testeur"\n')
    # 3. il ouvre shiibi
    alive, mem, out = run(binary, env, ["--stats"])
    ok = True
    installed = os.path.isfile(os.path.join(skins, "testeur", "template.toml")) and os.path.isfile(
        os.path.join(skins, "testeur", "textures", "body.png")
    )
    kept = os.path.isfile(os.path.join(skins, "testeur.zip"))
    print(f"archive décompressée dans le dossier des personnages : {'oui' if installed else 'NON'}")
    print(f"archive gardée (rien n'est supprimé) : {'oui' if kept else 'NON'}")
    # --stats affiche le perso chargé (« Testeur ») ; sous Windows l'app n'a pas de console
    named = "« Testeur »" in out
    if named or sys.platform != "win32":
        print(f"perso chargé au démarrage : {'Testeur' if named else 'AUTRE (choix non suivi)'}")
        ok &= named
    else:
        print("perso chargé au démarrage : non lisible ici (voir la capture)")
    print(f"shiibi tourne avec le personnage Testeur : {'oui' if alive else 'NON'}" + (f" ({mem} Mo)" if mem else ""))
    ok &= installed and kept and alive
    if not alive or "introuvable" in out:
        print("sortie de shiibi :\n" + out)

    if nora:
        alive, mem, out = run(binary, env, ["--skin", nora])
        print(f"shiibi tourne avec Nora : {'oui' if alive else 'NON'}" + (f" ({mem} Mo)" if mem else ""))
        ok &= alive
        if not alive:
            print("sortie de shiibi :\n" + out)
    print("RÉSULTAT : " + ("réussi" if ok else "ÉCHEC"))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
