"""Bildschirmfotos ohne Fehlalarm der CSP.

In WebKit legt Playwright für jedes Foto kurz `<style>body {}</style>` in die Seite, um Animationen
abzugleichen (`shouldToggleStyleSheetToSyncAnimations`, unabhängig von `caret` und `animations`).
Die CSP der erzeugten Website (`style-src 'self'`) weist das zu Recht ab. Übergangen wird genau
diese Meldung, nur auf der Seite des Fotos und nur, solange es entsteht. Jede andere Meldung der CSP
bleibt ein Fehler.
"""

MELDUNG = ("Refused to apply a stylesheet because its hash, its nonce, or 'unsafe-inline' does not "
           "appear in the style-src directive of the Content Security Policy.")
_laeuft = set()


def vom_foto(m):
    """Stammt die Konsolenmeldung `m` aus dem Foto, das gerade von ihrer Seite entsteht?"""
    return m.page in _laeuft and m.text == MELDUNG


async def foto(seite, pfad, ziel=None, **optionen):
    """Foto von `seite` (oder dem Element `ziel` darauf); die Schreibmarke bleibt stehen."""
    _laeuft.add(seite)
    try:
        await (ziel or seite).screenshot(path=pfad, caret="initial", **optionen)
        await seite.evaluate("0")  # Meldungen aus dem Foto kommen vor dieser Antwort an.
    finally:
        _laeuft.discard(seite)
