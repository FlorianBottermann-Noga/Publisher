"""Bereich „pruefung083“: die Nachweise der Prüfung 0.8.3 (Paket Oberfläche) als Teile des Ablauftests.

Die Schritte stehen in tests/oberflaeche/pruefung083.py (dort auch einzeln aufrufbar); hier werden sie
nur in Teile gefasst, damit `ablauf.py --nur pruefung083` und der CI-Job sie mit dem übrigen Ablauf
spielen. Welche Schritte es gibt, liest dieser Bereich aus `main()` dort (Liste `einzeln` und die
Schleife über die Schritte mit eigenem Browserkontext): Ein neuer Schritt in pruefung083.py ist so ohne
weitere Änderung auch hier ein Teil. Das Modul selbst wird erst beim Spielen geladen: Es legt beim Laden
seinen Fotoordner an, und der steht erst nach `--fotos` fest.
"""
import ast
import importlib
import os

from . import gemeinsam

QUELLE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "pruefung083.py")


def _p083():
    os.environ.setdefault("PRUEFUNG083_FOTOS", gemeinsam.fotopfad("pruefung083"))
    return importlib.import_module("pruefung083")


def _schritte():
    """(einzeln, eigene) aus main() in pruefung083.py: die Schritte auf einer gemeinsamen Seite und die
    mit eigenem Browserkontext, je in der Reihenfolge, in der main() sie spielt."""
    with open(QUELLE, encoding="utf-8") as f:
        baum = ast.parse(f.read(), QUELLE)
    haupt = next(x for x in baum.body if isinstance(x, ast.AsyncFunctionDef) and x.name == "main")
    namen = lambda liste: [x.id for x in liste.elts if isinstance(x, ast.Name)]  # noqa: E731
    einzeln = eigene = None
    for x in ast.walk(haupt):
        if isinstance(x, ast.Assign) and any(isinstance(z, ast.Name) and z.id == "einzeln" for z in x.targets):
            einzeln = namen(x.value)
        if isinstance(x, (ast.For, ast.AsyncFor)) and isinstance(x.iter, ast.List):
            eigene = namen(x.iter)
    if not einzeln or not eigene:
        raise SystemExit("pruefung083.py: main() ohne die Liste `einzeln` oder die Schleife der eigenen Schritte")
    return einzeln, eigene


EINZELN, EIGENE = _schritte()


async def p083_einzelseite(b, basis):
    """Die Schritte auf einer Seite (Fokus, Tastatur, Text einer Seite, Wettlauf, Hilfe, Kontrast, Sprachen,
    Zahnrad, Fenster, Seitenleiste …), danach der Nachtrag der Attrappe."""
    m = _p083()
    s = await m.neue_seite(b, basis)
    for name in EINZELN:
        await getattr(m, name)(s)
    await s.geh("/admin/?neu")
    await m.attrappe_nachtrag(s)
    await s.p.context.close()


def _eigener(name):
    async def teil(b, basis):
        await getattr(_p083(), name)(b, basis)
    teil.__name__ = teil.__qualname__ = "p083_" + name
    teil.__doc__ = "Schritt `%s` aus pruefung083.py (eigener Browserkontext)." % name
    return teil


TEILE = [p083_einzelseite] + [_eigener(n) for n in EIGENE]
