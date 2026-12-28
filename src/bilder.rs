//! Grenzen für Bilder (ab 1.0.0).
//!
//! Publisher erzeugt keine Bilder (docs/UMBAU.md E23): Was auf die Website geht, ob Bild der
//! Bibliothek, Logo, Favicon oder Ordnerbild, ist die Datei des Betreibers ohne Metadaten
//! (`medien::metadaten::fuer_die_website`). Dekodiert, neu kodiert oder verkleinert wird nichts;
//! das ausgelieferte Programm enthält keine Bildbibliothek. Diese Grenzen gelten für jedes Bild,
//! das öffentlich wird oder die Oberfläche zeigt; die Abmessungen kommen aus dem Kopf der Datei.

/// Höchstens so viele Bytes hat ein Bild für die Website (Fotos vom Telefon passen bequem hinein).
pub const MAX_BYTES: usize = 15 * 1024 * 1024;
/// Höchstens so viele Pixel je Seite.
pub const MAX_SEITE: u32 = 12_000;
/// Höchstens so viele Pixel insgesamt (etwa 25 Megapixel, ein großes Kamerafoto), bei Animationen
/// je Einzelbild. Mehr braucht keine Website, und ein Browser soll an keinem Bild hängen bleiben
/// (Dekompressionsbombe).
pub const MAX_PIXEL: u64 = 25_000_000;
