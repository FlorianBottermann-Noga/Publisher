//! Geplante Beiträge (docs/UMBAU.md 12.4, Schritt 5): Ein Text, der noch nie auf der Website
//! war, lässt sich mit einem Zeitpunkt vormerken („Erscheint am“, `texte.veroeffentlicht_am` in
//! der Zukunft). Er geht mit der nächsten Veröffentlichung in den Stand, erscheint aber erst zu
//! diesem Zeitpunkt.
//!
//! **Die Schranke liegt im Bau.** Ein Text des Stands, dessen `veroeffentlicht_am` nach der Zeit
//! der Veröffentlichung liegt, war bei ihr geplant. Ob er zur Bauzeit erscheint, sagt die
//! Datenbank, nicht der Stand ([`plan`]): So wirken Verschieben und Zurücknehmen vor dem
//! Zeitpunkt ohne neue Veröffentlichung, und ein zurückgenommener oder vorher gelöschter Text
//! erscheint nie. Er erscheint, wenn es ihn noch gibt, sein Zeitpunkt gesetzt und erreicht ist, er
//! nicht vor ihm in den Papierkorb kam und sein Eintrag in der Veröffentlichung noch gilt
//! (`website_online_revision`; Zurückziehen vor dem Zeitpunkt löscht ihn, erst die nächste
//! Veröffentlichung setzt ihn neu). Als Datum gilt dann sein Zeitpunkt. „Sofort“ für einen
//! geplanten Text heißt: jetzt. Andere Texte des Stands bleiben, wie sie sind.
//!
//! Bis dahin nimmt [`anwenden`] ihn aus dem Stand, mit allem, was nur er braucht (positive
//! Projektion wie `Stand::ohne_geschuetzte_inhalte`): Kategorien nur seine, Bilder
//! nur seiner. Im Kopfmenü stehen nur Seiten, nie Beiträge. Was dort fehlt, kann keine
//! Darstellung zeigen, auch keine künftige: keine Liste, kein Archiv, keine Kategorieseite, keinen
//! Nachbarlink, keinen Feed, keine Sitemap, keine Suche.
//!
//! **Fälligkeit.** Die Kennung der Eingabe des Baus (`statik`) enthält [`Plan::kennung`]: die
//! erschienenen geplanten Texte mit ihrem Zeitpunkt und den nächsten Zeitpunkt, zu dem einer
//! erscheint. Ist er erreicht, gilt die Ausgabe als veraltet; die Hintergrundrunde
//! ([`nachziehen_wenn_noetig`]) baut neu und lädt hoch. Läuft die Werkstatt zum Zeitpunkt nicht,
//! geschieht das in der ersten Runde nach dem Start (E22).

use super::stand::{self, Stand};
use crate::fehler::Ergebnis;
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Was zur Bauzeit aus den geplanten Texten eines Stands wird.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Texte des Stands, die zur Bauzeit nicht erscheinen.
    pub verborgen: BTreeSet<Uuid>,
    /// Darunter die, die noch erscheinen sollen, mit ihrem Zeitpunkt.
    pub wartend: BTreeMap<Uuid, Zeitpunkt>,
    /// Geplante Texte, die zur Bauzeit erscheinen, mit ihrem Zeitpunkt aus der Datenbank.
    pub erschienen: BTreeMap<Uuid, Zeitpunkt>,
}

impl Plan {
    /// Der nächste Zeitpunkt, zu dem ein Text erscheint.
    pub fn faellig(&self) -> Option<Zeitpunkt> { self.wartend.values().min().copied() }

    /// Was der Plan zur Kennung der Eingabe beiträgt. Leer, solange der Stand keinen geplanten
    /// Text hat, der erschienen ist oder noch erscheint: Websites ohne Plan bauen dann wie zuvor.
    pub fn kennung(&self) -> String {
        if self.erschienen.is_empty() && self.wartend.is_empty() { return String::new(); }
        let erschienen: Vec<String> = self.erschienen.iter().map(|(id, am)| format!("{id}@{}", am.datenbanktext())).collect();
        format!("{};{}", erschienen.join(","), self.faellig().map(Zeitpunkt::datenbanktext).unwrap_or_default())
    }
}

/// Was die Datenbank über einen Text sagt, der bei der Veröffentlichung geplant war.
#[derive(Clone, Copy, Debug)]
pub struct Zeile {
    pub id: Uuid,
    pub am: Option<Zeitpunkt>,
    pub geloescht_am: Option<Zeitpunkt>,
    /// Sein Eintrag in der Veröffentlichung gilt noch (`website_online_revision` gesetzt). Wurde
    /// er vor dem Zeitpunkt zurückgezogen, gilt er nicht mehr, auch wenn er wieder vorgemerkt
    /// wird: Dann erscheint er erst mit der nächsten Veröffentlichung.
    pub gilt: bool,
}

/// Die Texte eines Stands, die bei seiner Veröffentlichung (`erstellt`) geplant waren.
pub fn geplante(stand: &Stand, erstellt: Zeitpunkt) -> Vec<Uuid> {
    stand.texte.iter().filter(|t| t.veroeffentlicht_am > erstellt).map(|t| t.id).collect()
}

/// Der Plan zur Bauzeit aus den Zeilen der geplanten Texte (rechnet nur). Fehlt die Zeile, ist der
/// Text endgültig gelöscht.
pub fn berechnen(geplant: &[Uuid], zeilen: &[Zeile], bauzeit: Zeitpunkt) -> Plan {
    let mut p = Plan::default();
    for id in geplant {
        let gewollt = zeilen.iter().find(|z| z.id == *id).filter(|z| z.gilt).and_then(|z| {
            let am = z.am?;
            // Vor dem Zeitpunkt in den Papierkorb gelegt: Er erscheint nicht (wiederhergestellt
            // fehlt `geloescht_am`, dann gilt sein Zeitpunkt wieder).
            z.geloescht_am.is_none_or(|g| g >= am).then_some(am)
        });
        match gewollt {
            Some(am) if am <= bauzeit => { p.erschienen.insert(*id, am); }
            Some(am) => { p.verborgen.insert(*id); p.wartend.insert(*id, am); }
            None => { p.verborgen.insert(*id); }
        }
    }
    p
}

/// Der Plan eines Stands zur Bauzeit.
pub async fn plan(z: &Status, stand: &Stand, erstellt: Zeitpunkt, bauzeit: Zeitpunkt) -> Ergebnis<Plan> {
    let geplant = geplante(stand, erstellt);
    if geplant.is_empty() { return Ok(Plan::default()); }
    let zeilen: Vec<(Uuid, Option<Zeitpunkt>, Option<Zeitpunkt>, bool)> = sqlx::query_as(
        "SELECT id, veroeffentlicht_am, geloescht_am, website_online_revision IS NOT NULL FROM texte WHERE id IN (SELECT unhex(value) FROM json_each($1))",
    )
    .bind(crate::db::kennungen(&geplant))
    .fetch_all(&z.db)
    .await?;
    let zeilen: Vec<Zeile> = zeilen.into_iter().map(|(id, am, geloescht_am, gilt)| Zeile { id, am, geloescht_am, gilt }).collect();
    Ok(berechnen(&geplant, &zeilen, bauzeit))
}

/// Der Stand, wie er zur Bauzeit erscheint: ohne verborgene Texte und was nur sie brauchen,
/// erschienene mit ihrem Zeitpunkt. Ohne geplante Texte derselbe Stand,
/// unberührt.
pub fn anwenden<'a>(stand: &'a Stand, plan: &Plan) -> Cow<'a, Stand> {
    if plan.verborgen.is_empty() && plan.erschienen.is_empty() { return Cow::Borrowed(stand); }
    let mut s = stand.clone();
    for t in s.texte.iter_mut() {
        if let Some(am) = plan.erschienen.get(&t.id) {
            t.veroeffentlicht_am = *am;
        }
    }
    // Die Reihenfolge des Stands ist die der Zeit (neueste zuerst); ein verschobener Text rückt an
    // seinen Platz. Gleiche Zeiten behalten ihre Folge.
    s.texte.sort_by_key(|t| std::cmp::Reverse(t.veroeffentlicht_am));
    if plan.verborgen.is_empty() { return Cow::Owned(s); }

    let weg: Vec<&crate::inhalte::VeroeffentlichterText> = stand.texte.iter().filter(|t| plan.verborgen.contains(&t.id)).collect();
    s.texte.retain(|t| !plan.verborgen.contains(&t.id));
    // Bilder: Was nur verborgene Texte zeigen, fällt weg. Was auch andere zeigen, bleibt; ob es
    // dann nur noch geschützte Inhalte zeigen, rechnet `nur_geschuetzt` neu (wie
    // `website::medien_pruefen`: erst die Seiten, dann die Texte). Andere Bilder bleiben, wie sie
    // sind.
    let betroffen: BTreeSet<Uuid> = weg.iter().flat_map(|t| stand::medien_des_textes(t)).collect();
    for id in betroffen {
        let mut oeffentlich = false;
        let mut geschuetzt: Vec<Uuid> = Vec::new();
        let mut gebraucht = false;
        for x in &s.seiten {
            if stand::medien_der_textbloecke(&[], &x.bloecke).contains(&id) {
                gebraucht = true;
                if x.schutz.aktiv { geschuetzt.push(x.id); } else { oeffentlich = true; }
            }
        }
        for t in &s.texte {
            if stand::medien_des_textes(t).contains(&id) {
                gebraucht = true;
                if !t.geschuetzt() { oeffentlich = true; } else if !geschuetzt.contains(&t.id) { geschuetzt.push(t.id); }
            }
        }
        if !gebraucht {
            s.medien.remove(&id);
        } else if let Some(m) = s.medien.get_mut(&id) {
            m.nur_geschuetzt = if oeffentlich { Vec::new() } else { geschuetzt };
        }
    }
    Cow::Owned(s)
}

/// Nach einem gelungenen Bau: Geplante Texte, die er zum ersten Mal zeigt, sind ab ihrem
/// Zeitpunkt online (`website_erstmals_online`, danach lässt sich ihr Datum nicht mehr ändern),
/// und jeder steht einmal im Protokoll (`automatisch`, `beitrag_erschienen`, mit seiner
/// Kennung).
pub async fn erschienen_vermerken(z: &Status, plan: &Plan) -> Ergebnis<()> {
    if plan.erschienen.is_empty() { return Ok(()); }
    let ids: Vec<Uuid> = plan.erschienen.keys().copied().collect();
    let neu: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE texte SET website_erstmals_online = veroeffentlicht_am \
         WHERE id IN (SELECT unhex(value) FROM json_each($1)) AND website_erstmals_online IS NULL AND veroeffentlicht_am IS NOT NULL RETURNING id",
    )
    .bind(crate::db::kennungen(&ids))
    .fetch_all(&z.db)
    .await?;
    for id in neu {
        tracing::info!(text = %id, "Geplanter Beitrag erschienen");
        crate::protokoll::automatisch(&z.db, "beitrag_erschienen", Some(id.to_string()), None).await;
    }
    Ok(())
}

/// Baut neu und lädt hoch, wenn sich der Plan seit dem letzten Bau geändert hat: Ein geplanter
/// Text ist fällig, verschoben, zurückgenommen oder gelöscht (Hintergrundrunde, und nach jedem
/// Befehl, der einen geplanten Text ändert). `true`: Es wurde neu gebaut. Auch ein gescheiterter
/// Bau vermerkt den Plan; so versucht es nicht jede Runde neu, sondern erst, wenn sich wieder
/// etwas ändert (der Fehler steht unter Website › Veröffentlichen).
///
/// Bei ausgeschalteter Website-Funktion geschieht nichts (`false`): Der vermerkte Plan bleibt der
/// des letzten Baus, und die erste Hintergrundrunde nach dem Einschalten zieht nach.
pub async fn nachziehen_wenn_noetig(z: &Status) -> Ergebnis<bool> {
    if !z.website_an() { return Ok(false); }
    let Some((_, erstellt, stand)) = super::letzter_stand(z).await? else { return Ok(false) };
    let jetzt = plan(z, &stand, erstellt, Zeitpunkt::jetzt()).await?.kennung();
    let vermerk = crate::db::einstellung(&z.db, crate::statik::EINSTELLUNG_BAU).await?;
    let gebaut = vermerk.as_ref().and_then(|v| v.get("plan")).and_then(Value::as_str).unwrap_or("");
    if jetzt == gebaut { return Ok(false); }
    crate::schaufenster::nachziehen(z).await;
    Ok(true)
}

/// Nach einem Befehl, der einen geplanten Text ändern kann (Vormerken, Papierkorb): neu bauen,
/// wenn der Plan es verlangt. Ein Fehler steht im Log; die Änderung selbst gilt.
pub async fn nach_aenderung(z: &Status) {
    if let Err(f) = nachziehen_wenn_noetig(z).await { tracing::warn!("Geplante Beiträge: {}", f.text); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zeit::Dauer;

    fn zeit(minuten: i64) -> Zeitpunkt { Zeitpunkt::aus_utc(2027, 3, 1, 9, 0, 0).unwrap() + Dauer::minuten(minuten) }

    #[test]
    fn plan_nach_der_datenbank() {
        let (a, b, c, d, e, f) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let g = Uuid::new_v4();
        let zeile = |id, am, geloescht_am| Zeile { id, am, geloescht_am, gilt: true };
        let zeilen = [
            zeile(a, Some(zeit(-5)), None),
            zeile(b, Some(zeit(30)), None),
            zeile(c, None, None),
            zeile(d, Some(zeit(-5)), Some(zeit(-10))),
            zeile(e, Some(zeit(-5)), Some(zeit(-1))),
            Zeile { gilt: false, ..zeile(g, Some(zeit(-5)), None) },
        ];
        let alle = [a, b, c, d, e, f, g];
        let p = berechnen(&alle, &zeilen, zeit(0));
        assert_eq!(p.erschienen.keys().copied().collect::<BTreeSet<_>>(), [a, e].into_iter().collect(), "erreicht; gelöscht erst nach dem Erscheinen");
        assert_eq!(p.verborgen, [b, c, d, f, g].into_iter().collect(), "geplant, zurückgenommen, vorher gelöscht, endgültig gelöscht, zurückgezogen und wieder vorgemerkt");
        assert_eq!(p.wartend, [(b, zeit(30))].into_iter().collect());
        assert_eq!(p.faellig(), Some(zeit(30)));
        // Die Kennung ändert sich, wenn der nächste fällig wird, vorher nicht.
        assert_eq!(p.kennung(), berechnen(&alle, &zeilen, zeit(29)).kennung());
        let faellig = berechnen(&alle, &zeilen, zeit(30));
        assert_ne!(p.kennung(), faellig.kennung());
        assert_eq!(faellig.faellig(), None);
        assert_eq!(Plan::default().kennung(), "", "ohne Plan trägt er nichts zur Kennung bei");
    }
}
