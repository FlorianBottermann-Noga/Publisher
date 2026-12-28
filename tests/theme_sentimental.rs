//! Theme „Sentimental“ (ab 0.14.0, Umbau Schritt 3): das Design von SentimentalFramework als
//! Standard-Theme neuer Installationen. Neue Installationen starten damit und mit dem Farbschema
//! „klar“; bestehende Websites behalten ihr Theme, bis jemand es wechselt. Der Rahmen ist eigen
//! (zweizeilige Wortmarke ohne Logo), alle Inhalte zeichnet der gemeinsame Aufbau; wie „Blatt“
//! ohne Skript (hell und dunkel nach der Einstellung des Geräts), strenge CSP. Ab 1.0.0 gelesen
//! aus der erzeugten Website (`statisch::csp_pruefen`).

use crate::gemeinsam;

use axum::http::StatusCode;
use gemeinsam::statisch::{self, Ausgabe};
use serde_json::json;

#[tokio::test]
async fn neue_installation_startet_mit_sentimental() {
    let (s, mut alex) = gemeinsam::eingerichtet("SentimentalFramework", "Sentimentanalyse einfach entdecken.").await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    assert_eq!(w["theme"], "sentimental", "{}", w["theme"]);
    assert_eq!(w["farben"]["schema"], "klar");
    let themes = w["themes"].as_array().unwrap();
    let t = themes.iter().find(|t| t["kennung"] == "sentimental").expect("in der Themebibliothek");
    assert_eq!(t["name"], "Sentimental");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;

    let a = s.website("/").await;
    assert_eq!(a.status, StatusCode::OK);
    statisch::csp_pruefen(&a.text, "Startseite");
    let h = &a.text;
    assert!(h.contains("<body class=\"theme-sentimental\">"), "{h}");
    assert!(statisch::verweis(h, "/theme/sentimental-").is_some_and(|v| v.ends_with(".css")), "Stil des Themes");
    assert!(!h.contains("<script"), "ohne Skript wie Blatt");
    // Die Farben stehen in der Stildatei der Website.
    let farben = s.website(statisch::verweis(h, "/theme/website-").unwrap()).await.text;
    assert!(farben.contains("color-scheme:light") && farben.contains("--farbe-hintergrund:#ffffff;--farbe-text:#24343a;--farbe-akzent:#006b73"), "Farbschema klar: {farben}");
    // Ohne Logo die zweizeilige Wortmarke, vorgelesen als ganzer Name (Kopf und Fuß).
    let marke = "<a class=\"marke sf-wortmarke\" href=\"/\" aria-label=\"SentimentalFramework\"><span class=\"sf-wort-eins\" aria-hidden=\"true\">Sentimental</span><span class=\"sf-wort-zwei\" aria-hidden=\"true\">Framework</span></a>";
    assert_eq!(h.matches(marke).count(), 2, "{h}");
    assert!(h.contains("<header class=\"kopf sf-kopf\">") && h.contains("<footer class=\"fuss sf-fuss\">") && h.contains("<main id=\"inhalt\" class=\"inhalt sf-inhalt\">"));
    assert!(h.contains("<div class=\"sf-navigation\">") && !h.contains("menue-knopf") && !h.contains("data-lightbox"));
    // Keine Anmeldung: Die Website hat keine Verwaltung.
    assert!(!h.contains("/admin") && !h.contains("class=\"anmelden\""), "{h}");

    // Der Stil: aus der eigenen Quelle, ohne fremde Adressen; dunkel nach dem Gerät.
    let css = s.website(statisch::verweis(h, "/theme/sentimental-").unwrap()).await;
    assert_eq!(css.status, StatusCode::OK);
    assert!(css.text.contains("@media (prefers-color-scheme: dark)"));
    for nie in ["http://", "https://", "@import", "url("] { assert!(!css.text.contains(nie), "theme.css: {nie}"); }
    assert!(Ausgabe::lesen(&s).await.web.keys().all(|p| !p.starts_with("theme/sentimental") || !p.ends_with(".js")), "kein Skript");

    // Ein Text: gemeinsamer Aufbau im eigenen Rahmen.
    let blog = s.website("/blog").await;
    assert_eq!(blog.status, StatusCode::OK);
    statisch::csp_pruefen(&blog.text, "Blog");
    assert!(blog.text.contains("sf-kopf"));
}

#[tokio::test]
async fn bestehende_websites_behalten_ihr_theme() {
    let (s, mut alex) = gemeinsam::eingerichtet("Alex Beispiel", "Grafik und Illustration.").await;
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "linie" })).await;
    s.ok(&mut alex, "website_farben_setzen", json!({ "schema": "papier" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(h.contains("<body class=\"theme-linie\">") && !h.contains("sf-kopf"), "gewählt bleibt gewählt");
    // Zurück zu Sentimental, mit einem Namen aus einem Wort: einzeilige Wortmarke.
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "sentimental" })).await;
    s.ok(&mut alex, "website_grunddaten_setzen", json!({ "name": "Übersetzungsbüro" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(h.contains("<a class=\"marke sf-wortmarke sf-einzeilig\" href=\"/\"><span class=\"sf-wort-eins\">Übersetzungsbüro</span></a>"), "{h}");
    assert!(s.befehl(&mut alex, "website_farben_setzen", json!({ "schema": "klar" })).await.status.is_success(), "klar ist ein gültiges Schema");
}
