/* „Text gestalten …“ (ab 1.5.0): macht aus einem Text einen gestalteten, ob er schlicht ist oder schon Überschriften hat.
 *
 * Feste Regeln, keine KI: Diese Datei liest den Text Zeile für Zeile und erkennt, was sich eindeutig
 * erkennen lässt (Überschriften, Listen, Schritte, Fragen mit Antworten, Hinweise …). Nichts verlässt den
 * Rechner, und dieselbe Eingabe führt immer zum selben Ergebnis.
 *
 *   P.gestalten.lesen(bloecke, o)       findet die Stellen: {zeilen, stellen, bloecke}; ändert nichts
 *   P.gestalten.anwenden(ergebnis, aus) setzt die Blöcke neu zusammen, ohne die Stellen in `aus`
 *   P.gestalten.fenster(d)              Vorschau und Auswahl; „Übernehmen“ ist ein einziger Schritt für Rückgängig
 *
 * Drei Zusagen, die jede Regel hält:
 *   - Der Wortlaut bleibt. Weg fällt nur, was ein Baustein ersetzt: „- “, „1.“, „#“, „**“, „Schritt 1:“.
 *   - Listen und Bausteine, die schon da sind, bleiben stehen. Überschriften auch, außer sie tragen mehrere gleich
 *     gebaute kurze Abschnitte: Die werden zusammen Karten, „Fragen & Antworten“ oder Schritte (ab 1.6.0).
 *     Zeichenformate, Links und Fußnoten wandern mit.
 *   - Im Zweifel nichts tun: Ein übersehener Baustein ist schnell eingefügt, ein falscher stört.
 * Die Signalwörter gelten in allen vier Sprachen zugleich, denn ein Text muss nicht die Sprache der
 * Oberfläche haben. */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon, K = null;

  // ------------------------------------------------------------ Text mit Formaten
  /* Ein Stück Text ist {t, f}: f sind seine Zeichenformate, Stellen ab dem Anfang von t (wie P.inline). */
  function stueck(x, von, bis) {
    var l = [];
    x.f.forEach(function (f) {
      if (f.von === f.bis) { if (f.von >= von && f.von <= bis) l.push(Object.assign({}, f, { von: f.von - von, bis: f.bis - von })); return; }
      var a = Math.max(f.von, von), e = Math.min(f.bis, bis);
      if (a < e) l.push(Object.assign({}, f, { von: a - von, bis: e - von }));
    });
    return { t: x.t.slice(von, bis), f: l };
  }
  function eng(x) { var v = x.t.match(/^\s*/)[0].length; return stueck(x, v, Math.max(v, x.t.replace(/\s+$/, "").length)); }
  /** Ohne die ersten n Zeichen (ein Zeichen der Gliederung wie „- “ oder „1. “). */
  function ab(x, n) { return eng(stueck(x, n, x.t.length)); }
  function reihe(l, trenner) {
    return l.reduce(function (s, x, i) {
      var vor = i ? s.t + trenner : "";
      return { t: vor + x.t, f: s.f.concat(x.f.map(function (f) { return Object.assign({}, f, { von: f.von + vor.length, bis: f.bis + vor.length }); })) };
    }, { t: "", f: [] });
  }
  function ganzFett(x) { return x.f.some(function (f) { return f.art === "fett" && f.von === 0 && f.bis >= x.t.replace(/[\s:]+$/, "").length; }); }
  function ohneFett(x) { return ganzFett(x) ? { t: x.t, f: x.f.filter(function (f) { return f.art !== "fett"; }) } : x; }
  /** Nimmt Zeichen heraus (spannen: [[von, bis], …], aufsteigend) und rückt die Formate nach. */
  function ohne(x, spannen) {
    function neu(p) { return spannen.reduce(function (n, s) { return n - Math.max(0, Math.min(p, s[1]) - s[0]); }, p); }
    var aus = "", pos = 0;
    spannen.forEach(function (s) { aus += x.t.slice(pos, s[0]); pos = s[1]; });
    return { t: aus + x.t.slice(pos), f: x.f.map(function (f) { return Object.assign({}, f, { von: neu(f.von), bis: neu(f.bis) }); }).filter(function (f) { return f.art === "fussnote" || f.bis > f.von; }) };
  }
  /** Formate je Feld eines Blocks: {t: […], s0: […]}; leere fallen weg, ohne Formate null. */
  function mitFormaten(daten, felder) {
    var f = {}, da = false;
    Object.keys(felder).forEach(function (k) { if (felder[k].length) { f[k] = felder[k]; da = true; } });
    if (da) daten.formate = f;
    return daten;
  }

  // ------------------------------------------------------------ Schreibweisen aus Markdown
  /* Texte aus Chats, Notizen und Editoren bringen **fett**, *kursiv* und [Text](https://…) als Zeichen mit. */
  var ZEICHEN = [
    { re: /\[([^\[\]\n]{1,300})\]\((https?:\/\/[^\s()\\@]{3,1900})\)/g, art: "link", v: 1 },
    { re: /\*\*([^\s*](?:[^*\n]*[^\s*])?)\*\*/g, art: "fett", v: 2 },
    { re: /(^|[^\w_])__([^\s_](?:[^_\n]*[^\s_])?)__(?![\w_])/g, art: "fett", v: 2, vor: true },
    { re: /(^|[^\w*])\*([^\s*](?:[^*\n]*[^\s*])?)\*(?![\w*])/g, art: "kursiv", v: 1, vor: true }
  ];
  function zeichenLesen(x) {
    return ZEICHEN.reduce(function (x, r) {
      var spannen = [], neu = [], m;
      r.re.lastIndex = 0;
      while ((m = r.re.exec(x.t))) {
        var von = m.index + (r.vor ? m[1].length : 0), innen = r.vor ? m[2] : m[1], a = von + r.v, e = a + innen.length, ende = m.index + m[0].length;
        spannen.push([von, a], [e, ende]);
        neu.push(r.art === "link" ? { art: "link", von: a, bis: e, wert: m[2] } : { art: r.art, von: a, bis: e });
      }
      return spannen.length ? ohne({ t: x.t, f: x.f.concat(neu) }, spannen) : x;
    }, x);
  }

  // ------------------------------------------------------------ Zeilen
  /* Der Text als Folge seiner Zeilen: {bi (Block), t, f, fest (kein schlichter Absatz), teil (Zeile eines
   * mehrzeiligen Absatzes), luecke (steht davor eine leere Zeile? undefined: nicht bekannt)}. */
  function zeilenVon(bloecke) {
    var aus = [], leer = false;
    bloecke.forEach(function (b, bi) {
      if (b.art !== "absatz") { aus.push({ bi: bi, b: b, fest: true, t: b.text || "", f: b.art === "ueberschrift" ? ((b.daten || {}).formate || {}).t || [] : [], luecke: leer }); leer = false; return; }
      var ganz = { t: b.text || "", f: ((b.daten || {}).formate || {}).t || [] }, pos = 0, l = ganz.t.split("\n");
      l.forEach(function (roh, n) {
        var x = eng(stueck(ganz, pos, pos + roh.length));
        pos += roh.length + 1;
        if (!x.t && !x.f.length) { leer = true; return; }
        aus.push({ bi: bi, b: b, t: x.t, f: x.f, teil: l.length > 1, luecke: leer ? true : n > 0 ? false : abstand[x.t] });
        leer = false;
      });
    });
    return aus;
  }
  /* Beim Einfügen fallen leere Zeilen weg (editor_ablage.js). Für die Regeln sind sie viel wert: Sie zeigen,
   * wo eine Liste endet. Darum merkt sich die Ablage sie hier, nur im Speicher und nur vom letzten Einfügen.
   * Hat ein Text gar keine, sagt das nichts. */
  var abstand = Object.create(null);
  function eingefuegt(klar) {
    abstand = Object.create(null);
    var leer = true;
    if (!/\S[^\S\n]*\n\s*\n\s*\S/.test(klar)) return;
    String(klar).split("\n").slice(0, 20000).forEach(function (z) { var s = z.replace(/\t/g, " ").trim(); if (!s) { leer = true; return; } abstand[s] = leer; leer = false; });
  }

  // ------------------------------------------------------------ Wörter und Muster
  var MONAT = "(?:Januar|Jänner|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember|January|February|March|May|June|July|October|December|janvier|février|mars|avril|mai|juin|juillet|août|septembre|octobre|novembre|décembre|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|Jan\\.|Feb\\.|Apr\\.|Aug\\.|Sept?\\.|Okt\\.|Oct\\.|Nov\\.|Dez\\.|Dec\\.)";
  var JAHR = "(?:1[4-9]|20)\\d\\d";
  var PUNKT = /^[-–—−*•·▪▫◦‣●○■▸►➤➔→✓✔]\s+(?=\S)/, NUMMER = /^(?:(\d{1,3})[.)]|\((\d{1,3})\))\s+(?=\S)/, HAKEN = /^(?:[-*•]\s+)?(?:\[([ xX✓]?)\]|([☐□❑☑☒]))\s*(?=\S)/;
  var DATUM_VORN = new RegExp("^\\d{1,2}\\.\\s*(?:" + MONAT + "|\\d{1,2}\\.)", "i");
  var SCHRITT = /^(?:Schritt|Step|Étape|Etape|Paso)\s+(\d{1,2})\s*[:.)–—-]\s*(?=\S)/i;
  var KAPITEL = /^(?:Kapitel|Teil|Abschnitt|Chapter|Part|Chapitre|Partie|Capítulo|Parte)\s+(?:\d{1,3}|[IVXLC]{1,7}|[A-Z])(?![\wäöüß])/;
  var NUMMER_KOPF = /^(\d{1,2}(?:\.\d{1,2}){0,3})[.)]?\s+(?=[A-ZÄÖÜÉÈÀÇÑÁÍÓÚ¿¡„“"«])/;
  var HINWEIS = "Hinweis|Achtung|Wichtig|Tipp|Merke|Merksatz|Vorsicht|Warnung|Info|Zur Info|Gut zu wissen|Nicht vergessen|Übrigens|Note|Important|Warning|Tip|Caution|Remember|Good to know|Attention|À noter|Astuce|Conseil|Bon à savoir|Remarque|Avertissement|Nota|Consejo|Aviso|Atención|Importante|Advertencia|Ojo|Recuerda|Bueno es saber";
  var KASTEN = new RegExp("^(?:" + HINWEIS + ")(?![\\wäöüßéáíóú])[^.!?:\\n]{0,40}[:!]\\s+\\S"), KASTEN_KOPF = new RegExp("^(?:" + HINWEIS + ")\\s*[:!]?$"),
    KASTEN_BITTE = /^(?:Bitte (?:beachte|beachten|denk|denke|denken|vergiss|vergesst|vergessen)|Please note|Veuillez noter|Merci de noter|Ten en cuenta|Tenga en cuenta)(?![\wäöüß])/;
  var GRUSS = /^(?:Hallo|Hi|Hey|Moin|Servus|Liebe[rs]?|Sehr geehrte|Guten (?:Tag|Morgen|Abend)|Viele (?:liebe )?Grüße|Herzliche?|Mit freundlichen|Freundliche Grüße|Beste Grüße|Schöne Grüße|Grüße|Dear|Hello|Best regards|Kind regards|Regards|Sincerely|Yours|Best wishes|Bonjour|Bonsoir|Salut|Chère?s?|Madame|Monsieur|Cordialement|Bien à|Hola|Querid[oa]s?|Estimad[oa]s?|Buenos|Buenas|Saludos|Atentamente|Un saludo|Un abrazo|PS|P\. ?S)(?![\wäöüß])/;
  var NEBENBEI = /^(?:Von|By|Par|Por|Foto|Fotos|Bild|Bilder|Text|Photo|Autor|Autorin|Author|Auteur|Quelle|Source|Fuente|Stand|©)(?![\wäöüß])/;
  var KONTAKT = /@|https?:\/\/|www\.|^(?:Tel|Telefon|Fax|Mobil)\b|(?:\+|\b0)\d[\d \/()-]{6,}|\b\d{4,5} [A-ZÄÖÜ][a-zäöü]/;
  var ZAHLENWORT = /(?:^|[^\wäöüß])(?:Zahlen|Fakten|Kennzahlen|Bilanz|Statistik|Auf einen Blick|In Kürze|Numbers|Facts|Figures|At a glance|Chiffres|En bref|Cifras|Datos|De un vistazo)(?![\wäöüß])/i;
  var FRAGENWORT = /(?:^|[^\wäöüß])(?:Fragen|gefragt|FAQ|Questions?|Preguntas|Q ?& ?A)(?![\wäöüß])/i;
  var ANLEITUNG = /(?:^|[^\wäöüß])(?:Schritte?n?|Anleitung|So geht|So funktioniert|So machst|So machen|So gehst|So gehen|So läuft|So wird|Ablauf|Vorgehen|Zubereitung|Steps?|Instructions?|Directions|Method|How to|How it works|Étapes?|Préparation|Mode d.emploi|Comment faire|Comment ça marche|Déroulement|Pasos?|Instrucciones|Preparación|Cómo)(?![\wäöüß])/i;
  /* Damit beginnt ein neuer Abschnitt, auch mitten unter kurzen Zeilen. */
  var ABLAUF_KOPF = /^(?:So (?:geht|funktioniert|machst|machen|gehst|gehen|läuft|wird)|Ablauf|Vorgehen|Zubereitung|Anleitung|Schritt für Schritt|How (?:to|it)|Directions|Instructions|Comment|Déroulement|Préparation|Étapes|Cómo|Preparación|Instrucciones|Pasos)(?![\wäöüß])/i;
  var ZUTATEN = /^(?:Zutaten|Material|Materialien|Werkzeug|Einkaufsliste|Packliste|Mitbringen|Du brauchst|Sie brauchen|Das brauchst du|Das brauchen Sie|Was du brauchst|Was Sie brauchen|Ingredients|Materials|Tools|You need|What you need|Packing list|Shopping list|Ingrédients|Matériel|Il te faut|Il vous faut|Ingredientes|Materiales|Necesitas|Qué necesitas)(?:\s+(?:für|for|pour|para)\s.{1,40}|\s*\(.{1,40}\))?$/i;
  /* Zeilen, die für sich allein fast immer Überschriften sind. EINSTIEG ist nie der Titel eines ganzen Texts. */
  var EINSTIEG = /^(?:Abstract|Einleitung|Einführung|Vorwort|Zusammenfassung|Inhalt|Introduction|Preface|Foreword|Summary|Contents|Avant-propos|Résumé|Sommaire|Introducción|Prólogo|Resumen|Índice)$/i;
  var KOPFWORT = /^(?:Kontakt|Anfahrt|Adresse|Öffnungszeiten|Anmeldung|Preise|Termine|Programm|Ablauf|Angebot|Leistungen|Über (?:mich|uns)|Hintergrund|Methodik?|Methode|Ergebnisse?|Diskussion|Fazit|Ausblick|Literatur|Quellen|Contact|Address|Opening hours|Prices|Schedule|Programme?|Services|About (?:me|us)|Background|Methods?|Results|Discussion|Conclusions?|References|Accès|Horaires|Tarifs|Inscription|À propos|Contexte|Méthode|Résultats|Bibliographie|Contacto|Dirección|Horarios?|Precios|Programa|Servicios|Sobre (?:mí|nosotros|nosotras)|Método|Resultados|Discusión|Conclusi(?:ón|ones)|Bibliografía)$/i;
  var ZUERST = /^(?:Zuerst|Zunächst|Als Erstes|Als erstes|Erst einmal|First of all|Firstly|First|To start|Tout d.abord|D.abord|Premièrement|Pour commencer|Primero|En primer lugar|Para empezar)(?![\wäöüß])/;
  var DANACH = /^(?:Dann|Danach|Anschließend|Als Nächstes|Als nächstes|Nun|Jetzt|Schließlich|Zum Schluss|Zuletzt|Am Ende|Abschließend|Im Anschluss|Im nächsten Schritt|Then|Next|After that|Afterwards|Now|Finally|Lastly|Ensuite|Puis|Après cela|Maintenant|Enfin|Pour finir|Luego|Después|A continuación|Ahora|Por último|Finalmente|Para terminar)(?![\wäöüß])/;
  // Wer eine Anleitung schreibt, spricht jemanden an oder befiehlt; wer erzählt, tut das nicht.
  var ANSPRACHE = /(?:^|[^\wäöüß])(?:du|dich|dir|deine?[nmrs]?|ihr|euch|eure?[nmrs]?|man|Sie|Ihnen|Ihre?[nmrs]?|you|your|tu|te|ton|ta|tes|vous|votre|vos|usted|tú|hay que|se debe|se puede)(?![\wäöüß])|(?:^|\s)(?:wird|werden)\s.*(?:ge[a-zäöüß]+(?:t|en)|iert)[.!]/;
  var ERZAEHLT = /(?:^|[^\wäöüß])(?:ich|er|sie|wir|mich|ihn|uns|war|waren|wurden?|hatten?|ging(?:en)?|kam(?:en)?|sah(?:en)?|lief(?:en)?|stand(?:en)?|fuhr(?:en)?|nahm(?:en)?|gab(?:en)?|fand(?:en)?|blieb(?:en)?|ließ(?:en)?|rief(?:en)?|begann(?:en)?|[a-zäöüß]{3,}te(?:n)?|I|he|she|we|they|was|were|had|went|came|saw|took|[a-z]{3,}ed|je|il|elle|nous|ils|elles|était|avait|yo|él|ella|nosotros|ellos|era|fue|había)(?![\wäöüß])/;
  var HARMLOS = /(?:^|[^\wäöüß])(?:bitte|heute|heiße|weite|breite|zweite[nr]?|dritte[nr]?|letzte[nr]?|nächste[nr]?|erste[nr]?|beste[nr]?|gute[nr]?|needed|red|mixed|seed|feed)(?![\wäöüß])/g;

  function satzende(s) { return /[.!?…:]["“”»«’)]*$/.test(s); }
  function woerter(s) { return s.split(/\s+/).length; }
  /** Fließtext: ein Satz, auch ein kurzer, im Unterschied zu einer einzelnen Zeile wie einer Anschrift. */
  function istSatz(z) { return !z.fest && (z.t.length > 80 || (satzende(z.t) && woerter(z.t) >= 3)); }
  function markiert(z) { return !z.fest && (PUNKT.test(z.t) || (NUMMER.test(z.t) && !DATUM_VORN.test(z.t)) || HAKEN.test(z.t)); }
  /** Die Sätze eines Absatzes als [von, bis]. Abkürzungen („z. B.“, „Nr. 3“) trennen nicht. */
  function saetze(s) {
    var l = [], von = 0, re = /[.!?…]["“”»«)]*\s+(?=["„“«¿¡(]*[A-ZÄÖÜÉÈÀÇÑÁÍÓÚ0-9])/g, m;
    while ((m = re.exec(s))) {
      if (/(?:^|[\s(])(?:\d{1,2}|[A-Za-zÄÖÜäöü]|bzw|ca|etc|evtl|ggf|inkl|max|min|Nr|Dr|Prof|Hr|Fr|St|Str|Mr|Mrs|Ms|No|vs|Abb|Art|Abs|Mio|Mrd|Jan|Feb|Aug|Sept?|Okt|Oct|Nov|Dez|Dec)\.\s+$/.test(s.slice(0, m.index) + m[0]) && s[m.index] === ".") continue;
      l.push([von, m.index + m[0].replace(/\s+$/, "").length]); von = m.index + m[0].length;
    }
    l.push([von, s.length]);
    return l;
  }
  function anleitend(s) { return ANSPRACHE.test(s) || !ERZAEHLT.test(s.replace(HARMLOS, " ")); }

  // ------------------------------------------------------------ Die Regeln
  /* Jede Regel sieht ab Zeile i nach und liefert {art, n (so viele Zeilen), bloecke} oder null. w.z sind die
   * Zeilen, w.kopf[i], ob Zeile i schon als Überschrift gilt. Ein neuer Block nennt in `aus` die Zeile, deren
   * Kennung er übernimmt. */
  function block(art, z, x, daten) { return { art: art, text: x ? x.t : "", daten: mitFormaten(daten || {}, { t: x ? x.f : [] }), aus: z.teil ? null : z.b.id }; }
  function folge(z, i, passt, hoechstens) { var n = 0; while (i + n < z.length && n < (hoechstens || 500) && !z[i + n].fest && passt(z[i + n], n)) n++; return z.slice(i, i + n); }
  function eintraege(art, z, felder, l) {
    if (l.length > 30) return null;
    var daten = { eintraege: [] }, f = {};
    l.forEach(function (e, i) {
      var x = {};
      felder.forEach(function (k) { var s = e[k] || { t: "", f: [] }; x[k] = s.t; f["e" + i + "_" + k] = s.f; });
      daten.eintraege.push(x);
    });
    if (l.some(function (e) { return felder.some(function (k) { return e[k] && e[k].t.length > 1900; }); })) return null;
    return { art: art, text: "", daten: mitFormaten(daten, f), aus: z.teil ? null : z.b.id };
  }
  function zeilenblock(art, z, l, daten) {
    var f = {};
    l.forEach(function (x, i) { f["s" + i] = x.f; });
    return { art: art, text: l.map(function (x) { return x.t; }).join("\n"), daten: mitFormaten(daten || {}, f), aus: z.teil ? null : z.b.id };
  }
  /** Was über Zeile i steht, als Zusammenhang („Zahlen und Fakten“, „So geht’s“). */
  function davor(w, i) { return i > 0 ? w.z[i - 1].t : ""; }

  function trennlinie(w, i) {
    var s = w.z[i].t;
    return /^(?:([*_=~·•—–#-])(?:\s*\1){2,}|⁂|❦)$/.test(s) ? { art: "trennlinie", n: 1, bloecke: [block("trennlinie", w.z[i], null)] } : null;
  }
  function tabelle(w, i) {
    var re = /^\|?\s*:?-{2,}:?\s*(?:\|\s*:?-{2,}:?\s*)*\|?$/, z = w.z;
    if (z[i].t.indexOf("|") < 0 || !z[i + 1] || z[i + 1].fest || z[i + 1].t.indexOf("|") < 0 || !re.test(z[i + 1].t)) return null;
    var l = folge(z, i, function (x) { return x.t.indexOf("|") >= 0; }, 200), zellen = [], f = {}, breite = 0;
    l.forEach(function (x, n) {
      if (n === 1) return;
      var s = x.t.replace(/\|\s*$/, ""), pos = /^\|/.test(s) ? 1 : 0, r = [];
      s.slice(pos).split("|").forEach(function (c) { r.push(eng(stueck(x, pos, pos + c.length))); pos += c.length + 1; });
      breite = Math.max(breite, r.length); zellen.push(r);
    });
    if (zellen.length < 2 || breite < 2 || breite > 12) return null;
    zellen.forEach(function (r, ri) { while (r.length < breite) r.push({ t: "", f: [] }); r.forEach(function (c, ci) { f["c" + ri + "_" + ci] = ri ? c.f : ohneFett(c).f; }); });
    return { art: "tabelle", n: l.length, bloecke: [{ art: "tabelle", text: zellen.map(function (r) { return r.map(function (c) { return c.t; }).join("\t"); }).join("\n"), daten: mitFormaten({}, f), aus: z[i].teil ? null : z[i].b.id }] };
  }
  function checkliste(w, i) {
    var l = folge(w.z, i, function (x) { return HAKEN.test(x.t); });
    if (l.length < 2) return null;
    return { art: "checkliste", n: l.length, bloecke: [zeilenblock("checkliste", w.z[i], l.map(function (x) { return ab(x, x.t.match(HAKEN)[0].length); }),
      { erledigt: l.map(function (x) { var m = x.t.match(HAKEN); return /[xX✓]/.test(m[1] || "") || /[☑☒]/.test(m[2] || ""); }) })] };
  }
  var TRENNT = "(?:\\s*[:|]\\s+|\\s+[–—-]\\s+|\\s+(?=[A-ZÄÖÜÉÈÀÇÑÁÍÓÚ„“\"«¿¡]))";
  var ZEITEN = [
    new RegExp("^((?:(?:[Ss]eit|[Aa]b|[Ss]ince|[Dd]epuis|[Dd]esde)\\s+)?" + JAHR + "(?:\\s*[–—-]\\s*(?:" + JAHR + "|\\d\\d(?!\\d)|heute|today|aujourd.hui|hoy))?)" + TRENNT),
    new RegExp("^((?:\\d{1,2}\\.?\\s*(?:de\\s+)?)?" + MONAT + "(?:\\s+(?:de\\s+)?\\d{1,2},)?(?:\\s+(?:de\\s+)?" + JAHR + ")?)" + TRENNT, "i"),
    new RegExp("^(\\d{1,2}\\.\\s?\\d{1,2}\\.(?:\\s?\\d{2,4})?|\\d{1,2}\\/\\d{1,2}(?:\\/\\d{2,4})?)" + TRENNT),
    new RegExp("^((?:(?:[Aa]b|[Uu]m|[Ff]rom|[Aa]t)\\s+)?\\d{1,2}[:.]\\d\\d(?:\\s*(?:Uhr|h|[ap]\\.?m\\.?))?(?:\\s*(?:[–—-]|bis|to|à|a)\\s*\\d{1,2}[:.]\\d\\d)?(?:\\s*(?:Uhr|h|[ap]\\.?m\\.?))?)" + TRENNT),
    new RegExp("^((?:(?:[Aa]b|[Uu]m)\\s+)?\\d{1,2}(?:\\s*(?:[–—-]|bis)\\s*\\d{1,2})?\\s*Uhr|\\d{1,2}\\s*h(?:\\s?\\d\\d)?|\\d{1,2}\\s*[ap]\\.?m\\.?)" + TRENNT)
  ];
  function zeitleiste(w, i) {
    // „46 Menschen“ unter „Zahlen und Fakten“ ist eine Kennzahl, auch wenn die Zahl wie ein Jahr aussieht.
    if (ZAHLENWORT.test(davor(w, i))) return null;
    for (var r = 0; r < ZEITEN.length; r++) {
      var re = ZEITEN[r], l = folge(w.z, i, function (x) { return re.test(x.t.replace(PUNKT, "")); }, 31);
      if (l.length < 3) continue;
      var teile = l.map(function (x) { var p = x.t.match(PUNKT), y = p ? ab(x, p[0].length) : x, m = y.t.match(re); return { zeit: stueck(y, 0, m[1].length), rest: ab(y, m[0].length) }; });
      var kurz = teile.every(function (x) { return x.rest.t.length <= 70 && !/[.!?]$/.test(x.rest.t); });
      var b = eintraege("zeitleiste", w.z[i], ["zeit", "titel", "text"], teile.map(function (x) { return kurz ? { zeit: ohneFett(x.zeit), titel: ohneFett(x.rest) } : { zeit: ohneFett(x.zeit), text: x.rest }; }));
      return b && { art: "zeitleiste", n: l.length, bloecke: [b] };
    }
    return null;
  }
  var ZAHL = "(?:(?:ca\\.|rund|etwa|über|fast|mehr als|bis zu|about|over|up to|environ|plus de|près de|más de|casi)\\s+)?[+−-]?(?:\\d{1,3}(?:[.,\\u00a0\\u202f ]\\d{3})+|\\d+(?:[.,]\\d+)?)\\s*(?:%|‰|€|\\$|£|(?:Mio|Mrd|Tsd)\\.?(?:\\s*€)?|km²?|m²|m³|kg|ha|°C|\\+|×)?";
  var KENNZAHL = new RegExp("^(" + ZAHL + ")\\s+([^\\d\\s].{1,59})$", "i"), KENNZAHL2 = new RegExp("^([^:\\d][^:]{1,49}):\\s+(" + ZAHL + ")$", "i");
  function kennzahlen(w, i) {
    if (!ZAHLENWORT.test(davor(w, i))) return null;
    function teil(x) {
      var p = x.t.match(PUNKT), y = p ? ab(x, p[0].length) : x, m = y.t.match(KENNZAHL), n;
      if (m && !/[.!?:]$/.test(y.t)) return { wert: ohneFett(eng(stueck(y, 0, m[1].length))), text: eng(stueck(y, m[1].length, y.t.length)) };
      n = y.t.match(KENNZAHL2);
      return n ? { wert: ohneFett(stueck(y, y.t.length - n[2].length, y.t.length)), text: ohneFett(stueck(y, 0, n[1].length)) } : null;
    }
    var l = folge(w.z, i, function (x) { return !!teil(x); }, 9);
    if (l.length < 2 || l.length > 8) return null;
    var b = eintraege("kennzahlen", w.z[i], ["wert", "text"], l.map(teil));
    b.daten.spalten = Math.min(4, Math.max(2, l.length));
    return { art: "kennzahlen", n: l.length, bloecke: [b] };
  }
  function frageZeile(x) { return !x.fest && /\?$/.test(x.t) && x.t.length <= 200 && !/^["„“«»–—-]/.test(x.t) && saetze(x.t).length === 1 && !markiert(x); }
  function fragen(w, i) {
    var z = w.z, faq = FRAGENWORT.test(davor(w, i)), l, aus = [], b;
    // „F: …“ und „A: …“
    var fr = /^(?:F|Frage|Q|Question|Pregunta)(?:\s*\d{1,2})?\s*:\s+(?=\S)/i, an = /^(?:A|Antwort|Answer|R|Réponse|Respuesta)(?:\s*\d{1,2})?\s*:\s+(?=\S)/i;
    for (var k = i; z[k + 1] && !z[k].fest && !z[k + 1].fest && fr.test(z[k].t) && an.test(z[k + 1].t); k += 2) aus.push({ frage: ohneFett(ab(z[k], z[k].t.match(fr)[0].length)), antwort: ab(z[k + 1], z[k + 1].t.match(an)[0].length) });
    if (aus.length >= 2) { b = eintraege("fragen", z[i], ["frage", "antwort"], aus); return b && { art: "fragen", n: k - i, bloecke: [b] }; }
    // Frage und Antwort in einem Absatz
    function teil(x) {
      var s = saetze(x.t), p;
      if (s.length < 2 || !/\?$/.test(x.t.slice(0, s[0][1])) || s[0][1] > 200 || /\?$/.test(x.t) || /^["„“«»–—-]/.test(x.t)) return null;
      p = s[0][1];
      return { frage: ohneFett(stueck(x, 0, p)), antwort: ab(x, p) };
    }
    l = folge(z, i, function (x) { return !!teil(x); }, 31);
    if (l.length >= (faq ? 2 : 3)) { b = eintraege("fragen", z[i], ["frage", "antwort"], l.map(teil)); return b && { art: "fragen", n: l.length, bloecke: [b] }; }
    // Frage in einer Zeile, darunter die Antwort: höchstens drei Absätze, die letzte nur einen (dort ist das Ende offen)
    aus = []; k = i;
    while (z[k] && frageZeile(z[k])) {
      var n = 1;
      while (z[k + n] && !z[k + n].fest && !frageZeile(z[k + n]) && !markiert(z[k + n]) && istSatz(z[k + n])) n++;
      if (n === 1) break;
      var weiter = z[k + n] && frageZeile(z[k + n]);
      if (weiter && n > 4) break;
      if (!weiter) n = 2;
      aus.push({ frage: ohneFett(z[k]), antwort: reihe(z.slice(k + 1, k + n), "\n") });
      k += n;
      if (!weiter) break;
    }
    if (aus.length < (faq ? 2 : 3) || aus.some(function (e) { return e.antwort.t.length > 700; })) return null;
    b = eintraege("fragen", z[i], ["frage", "antwort"], aus);
    return b && { art: "fragen", n: k - i, bloecke: [b] };
  }
  function schritte(w, i) {
    var z = w.z, l, nr = 0;
    l = folge(z, i, function (x) { var m = x.t.match(SCHRITT); return !!m && +m[1] === ++nr; });
    if (l.length >= 2) return { art: "schritte", n: l.length, bloecke: [zeilenblock("schritte", z[i], l.map(function (x) { return ab(x, x.t.match(SCHRITT)[0].length); }))] };
    if (!ZUERST.test(z[i].t)) return null;
    // Ein Absatz je Schritt: „Zuerst …“, „Dann …“, „Zum Schluss …“
    l = folge(z, i, function (x, n) { return (n ? DANACH : ZUERST).test(x.t) && x.t.length <= 400 && anleitend(x.t); });
    if (l.length >= 3) return { art: "schritte", n: l.length, bloecke: [zeilenblock("schritte", z[i], l)] };
    // Alles in einem Absatz: ein Satz je Schritt, höchstens einer ohne Signalwort
    var s = saetze(z[i].t).map(function (x) { return stueck(z[i], x[0], x[1]); }), mit = s.filter(function (x, n) { return (n ? DANACH : ZUERST).test(x.t); }).length;
    if (s.length < 3 || s.length > 10 || mit < 2 || mit < s.length - 1 || !s.every(function (x) { return anleitend(x.t); })) return null;
    return { art: "schritte", n: 1, bloecke: [zeilenblock("schritte", z[i], s)] };
  }
  /** Kurze Zeilen unter „So läuft es ab“ oder „Zubereitung“: je Zeile ein Schritt, entweder alle mit Punkt oder keine. */
  function ablauf(w, i) {
    var z = w.z, vor = davor(w, i), punkt = satzende(z[i].t);
    if (w.gedicht || !ANLEITUNG.test(vor) || woerter(vor) > 7 || /[.!?…]$/.test(vor)) return null;
    var l = zeilenliste(w, i, function (x) { return x.t.length <= 140 && satzende(x.t) === punkt && !/[?:…,;]["“”»]*$/.test(x.t) && saetze(x.t).length === 1 && (!punkt || anleitend(x.t)); });
    return l.length < 3 || l.length > 20 ? null : { art: "schritte", n: l.length, bloecke: [zeilenblock("schritte", z[i], l)] };
  }
  /** Zeilen ohne Zeichen davor, die zusammengehören: bis zur nächsten leeren Zeile oder bis zur nächsten Überschrift. */
  function zeilenliste(w, i, passt) {
    var z = w.z, dicht = !!z[i + 1] && z[i + 1].luecke === false;
    // Ohne leere Zeilen im Text endet sie dort, wo sichtlich etwas Neues beginnt: „So läuft es ab“, „Preise“, „Porträt: 180 €“.
    function neu(x, n) { return !dicht && n > 0 && (KOPFWORT.test(x.t) || ABLAUF_KOPF.test(x.t) && kopfartig(x) || ZUTATEN.test(x.t) || ANGABE.test(x.t)); }
    var l = folge(z, i, function (x, n) { return !(n > 1 && dicht && x.luecke) && !neu(x, n) && !KONTAKT.test(x.t) && !GRUSS.test(x.t) && !markiert(x) && !/^["„“«»]/.test(x.t) && passt(x); });
    // Steht die letzte Zeile direkt über Fließtext, ist sie eher die nächste Überschrift, wenn der Text auch sonst welche hat.
    var naechste = z[i + l.length], letzte = l[l.length - 1];
    if (!dicht && l.length >= 3 && naechste && kopfartig(letzte) && !l.slice(0, -1).every(function (x) { return /[,;]$/.test(x.t); }) && ((istSatz(naechste) && w.koepfe || naechste.fest || markiert(naechste) || ANGABE.test(naechste.t)) && !/^(?:\d|[Ee]ine?[nmrs]?\s|[Aa]n?\s|[Uu]ne?\s|[Uu]na?\s)/.test(letzte.t))) l.pop();
    return l;
  }
  function nummeriert(w, i) {
    var nr = 0, l = folge(w.z, i, function (x) { var m = x.t.match(NUMMER); return !!m && !DATUM_VORN.test(x.t) && +(m[1] || m[2]) === ++nr; });
    if (l.length < 2) return null;
    var x = l.map(function (x) { return ab(x, x.t.match(NUMMER)[0].length); });
    if (ANLEITUNG.test(davor(w, i))) return { art: "schritte", n: l.length, bloecke: [zeilenblock("schritte", w.z[i], x)] };
    return { art: "nummeriert", n: l.length, bloecke: l.map(function (z, n) { return block("liste", z, x[n], { nummeriert: true }); }) };
  }
  function punkte(w, i) {
    var l = folge(w.z, i, function (x) { return PUNKT.test(x.t) && !HAKEN.test(x.t); });
    if (l.length < 2) return null;
    // Gedankenstriche am Zeilenanfang können auch Wortwechsel sein („– Kommst du? – Gleich.“).
    if (l.some(function (x) { return /^[–—]/.test(x.t); }) && l.some(function (x) { return /[?!…]["“”»«]*$/.test(x.t) || /["„“«»]/.test(x.t); })) return null;
    if (l.every(function (x) { return /^—/.test(x.t) && /[.]$/.test(x.t); })) return null;
    return { art: "liste", n: l.length, bloecke: l.map(function (z) { return block("liste", z, ab(z, z.t.match(PUNKT)[0].length)); }) };
  }
  var ANGABE = /^([A-ZÄÖÜÉÈÀÇÑÁÍÓÚ][^:.!?\n]{1,34}):\s+(?=\S)/;
  /** „Ort: …“, „Beginn: …“: eine Liste mit fetter Bezeichnung. */
  function angaben(w, i) {
    var namen = {}, l = folge(w.z, i, function (x) {
      var m = x.t.match(ANGABE), k = m && m[1].toLowerCase();
      if (!m || woerter(m[1]) > 4 || x.t.length > 160 || KASTEN.test(x.t) || namen[k]) return false;
      return (namen[k] = true);
    });
    if (l.length < 3) return null;
    return { art: "liste", n: l.length, bloecke: l.map(function (z) {
      var n = z.t.match(ANGABE)[1].length + 1, x = { t: z.t, f: z.f.filter(function (f) { return !(f.art === "fett" && f.von < n); }).concat(z.f.filter(function (f) { return f.art === "fett" && f.bis > n; }).map(function (f) { return Object.assign({}, f, { von: Math.max(n, f.von) }); }), [{ art: "fett", von: 0, bis: n }]) };
      return block("liste", z, x);
    }) };
  }
  /** Kurze Zeilen nach „Mitbringen:“ oder unter „Zutaten“. */
  function aufgezaehlt(w, i) {
    var z = w.z, vor = z[i - 1];
    if (!vor || vor.fest && vor.b.art !== "ueberschrift" || !(/:$/.test(vor.t) && !GRUSS.test(vor.t) || ZUTATEN.test(vor.t))) return null;
    var dicht = z[i + 1] && z[i + 1].luecke === false;
    var l = zeilenliste(w, i, function (x) { return x.t.length <= 80 && !/[.!?:…]["“”»]*$/.test(x.t.replace(/\b(?:etc|usw|Stk|Pck|EL|TL)\.$/, "")); });
    var komma = l.length >= 2 && l.slice(0, -1).every(function (x) { return /[,;]$/.test(x.t); });
    // „…, eine Tasse.“ schließt eine Aufzählung mit Kommas ab.
    var schluss = z[i + l.length];
    if (l.length >= 1 && l.every(function (x) { return /[,;]$/.test(x.t); }) && schluss && !schluss.fest && schluss.t.length <= 80 && /\.$/.test(schluss.t) && !(dicht && schluss.luecke)) { l.push(schluss); komma = true; }
    if (l.length < (komma ? 2 : 3) || (!komma && !dicht && l.filter(function (x) { return /,$/.test(x.t); }).length)) return null;
    return { art: "liste", n: l.length, bloecke: l.map(function (x) { return block("liste", x, x); }) };
  }
  function zitat(w, i) {
    var z = w.z, l = folge(z, i, function (x) { return /^>\s*\S/.test(x.t); }, 40), x, von = null, m;
    if (l.length) {
      var teile = l.map(function (x) { return ab(x, 1); });
      if (teile.length > 1 && (m = teile[teile.length - 1].t.match(/^[–—-]\s*(?=\S)/))) von = ab(teile.pop(), m[0].length);
      x = reihe(teile, "\n");
      return { art: "zitat", n: l.length, bloecke: [zitatBlock(z[i], x, von)] };
    }
    var s = z[i].t, re = /^(["„“«»][^"„“”«»]{12,}["“”»«])(?:,?\s*[–—-]\s*|\s*\()([A-ZÄÖÜÉÈÀÇÑÁÍÓÚ][^()\n]{1,80}?)(\)?)$/;
    if ((m = s.match(re)) && !/[.!?]$/.test(m[2])) return { art: "zitat", n: 1, bloecke: [zitatBlock(z[i], stueck(z[i], 0, m[1].length), eng(stueck(z[i], s.length - m[3].length - m[2].length, s.length - m[3].length)))] };
    // Der Name in der nächsten Zeile: „– Kim Beispiel“
    var n = z[i + 1];
    if (/^["„“«»][^"„“”«»]{12,}["“”»«][.]?$/.test(s) && n && !n.fest && (m = n.t.match(/^[–—-]\s*(?=[A-ZÄÖÜÉÈÀÇÑÁÍÓÚ])/)) && n.t.length <= 80 && !/[.!?]$/.test(n.t) && !(z[i + 2] && PUNKT.test(z[i + 2].t)))
      return { art: "zitat", n: 2, bloecke: [zitatBlock(z[i], z[i], ab(n, m[0].length))] };
    // „…“, sagt eine Besucherin. Steht das allein zwischen Absätzen, ist es ein Zitat; neben weiterer Rede ist es ein Gespräch.
    function rede(x) { return !!x && !x.fest && /^["„“«»–—]/.test(x.t); }
    if (/^["„“«»][^"„“”«»]{25,400}["“”»«],?\s+(?:sagt|erzählt|berichtet|erklärt|meint|says|explains|recalls|dit|raconte|explique|dice|cuenta|explica)\s[^.!?"„“”«»]{2,100}\.?$/.test(s) && !rede(z[i - 1]) && !rede(n)) return { art: "zitat", n: 1, bloecke: [zitatBlock(z[i], z[i])] };
    return null;
  }
  function zitatBlock(z, x, von) {
    var b = block("zitat", z, x);
    if (von) { b.daten.von = von.t; if (von.f.length) { b.daten.formate = b.daten.formate || {}; b.daten.formate.q = von.f; } }
    return b;
  }
  function infokasten(w, i) {
    var z = w.z, x = z[i], n = z[i + 1];
    if (x.t.length <= 700 && (KASTEN.test(x.t) || KASTEN_BITTE.test(x.t))) return { art: "infokasten", n: 1, bloecke: [block("infokasten", x, x)] };
    if (KASTEN_KOPF.test(x.t) && n && istSatz(n) && n.t.length <= 700 && !markiert(n)) return { art: "infokasten", n: 2, bloecke: [block("infokasten", x, reihe([x, n], "\n"))] };
    return null;
  }

  /** Sieht eine Zeile für sich genommen aus wie eine Überschrift? */
  function kopfartig(z) {
    var s = z.t;
    return !z.fest && s.length >= 2 && s.length <= 80 && woerter(s) <= 12 && /^[A-ZÄÖÜÉÈÀÇÑÁÍÓÚ0-9¿¡]/.test(s) && !/[.,;:…]$|^[^:]{1,40}:\s.*[?!]$/.test(s) && !GRUSS.test(s) && !NEBENBEI.test(s) && !KONTAKT.test(s) && !DATUM_VORN.test(s) && !KASTEN_KOPF.test(s)
      && !new RegExp("^[^\\d]{2,30},?\\s(?:den\\s)?\\d{1,2}\\.\\s?(?:" + MONAT + "|\\d{1,2}\\.)", "i").test(s) && saetze(s).length === 1;
  }
  function ueberschrift(w, i) {
    var z = w.z, x = z[i], vor = z[i - 1], nach = z[i + 1], m;
    // Markdown: „## Titel“; die Stufen rücken so, dass die höchste eine Überschrift 2 ist (der Titel steht über dem Text).
    if ((m = x.t.match(/^(#{1,6})\s+(?=\S)/))) return kopf(x, ohneFett(ab({ t: x.t.replace(/\s+#+$/, ""), f: x.f }, m[0].length)), Math.min(4, 2 + m[1].length - w.raute));
    if (nach && /^={3,}$/.test(nach.t) && x.t.length <= 120) { m = kopf(x, ohneFett(x), 2); m.n = 2; return m; }
    if (w.gedicht || !nach) return null;
    var fett = ganzFett(x), y = ohneFett(x), probe = fett && /:$/.test(x.t) && istSatz(nach) ? Object.assign({}, x, { t: x.t.replace(/:$/, "") }) : x;
    if (!kopfartig(probe)) return null;
    if (x.teil && !fett) return null;
    var zahl = x.t.match(NUMMER_KOPF), gross = x.t.length >= 4 && x.t === x.t.toUpperCase() && /[A-ZÄÖÜ]{3}/.test(x.t), kapitel = KAPITEL.test(x.t), wort = KOPFWORT.test(y.t) || EINSTIEG.test(y.t), stark = fett || gross || kapitel || wort || (zahl && (!NUMMER.test(x.t) || istSatz(nach)));
    var nachStruktur = nach.fest ? true : !!struktur(w, i + 1) || markiert(nach), nachGut = istSatz(nach) || nachStruktur || wort || /:$/.test(nach.t) && !!z[i + 2]
      // Eine Zeile ohne Punkt allein unter einer kurzen: ein Satz, dem der Punkt fehlt, wenn der Text sonst Überschriften hat.
      || w.koepfe && x.luecke === true && nach.luecke === false && woerter(nach.t) >= 4 && (!z[i + 2] || z[i + 2].luecke === true);
    var vorGut = !vor || vor.fest || satzende(vor.t) || w.kopf[i - 1] || w.belegt[i - 1] || x.luecke === true;
    if (!stark && !vorGut) return null;
    // Zwei Überschriften hintereinander: nur wenn auf die zweite Text folgt.
    if (!nachGut && !(kopfartig(nach) && z[i + 2] && (istSatz(z[i + 2]) || z[i + 2].fest || struktur(w, i + 2) || markiert(z[i + 2])) && (stark || !vor || x.luecke === true || w.kopf[i - 1] !== true && satzende(vor.t)))) return null;
    var stufe = SCHRITT.test(x.t) ? 3 : 2;
    if (zahl && !/^\d+$/.test(zahl[1])) stufe = Math.min(4, 1 + zahl[1].split(".").length);
    else if (!zahl && !kapitel && vor && (w.kopf[i - 1] || vor.fest && vor.b.art === "ueberschrift")) stufe = Math.min(4, (w.kopf[i - 1] || +(vor.b.daten || {}).ebene || 2) + 1);
    return kopf(x, y, stufe);
  }
  function kopf(z, x, stufe) {
    var b = block("ueberschrift", z, x, { ebene: stufe }), aus = (z.b.daten || {}).ausrichtung;
    if (aus && !z.teil) b.daten.ausrichtung = aus;
    return { art: "ueberschrift", n: 1, bloecke: [b], stufe: stufe };
  }
  /** Die erste Zeile als Titel: wenn der Text noch keinen hat, oder wenn sie ihn nur wiederholt. */
  function titel(w, i, o) {
    var x = w.z[i], m = x.t.match(/^#\s+(?=\S)/), y = ohneFett(m ? ab(x, m[0].length) : x), nach = w.z[1];
    if (i || x.fest || x.teil || y.f.length || !nach || y.t.length > 120) return null;
    if (o.titel && y.t.toLowerCase() === o.titel.trim().toLowerCase()) return { art: "titel", n: 1, bloecke: [], titel: o.titel };
    if (!m && EINSTIEG.test(y.t)) return null;
    // Ein Rundbrief: erst der Titel, dann „Liebe Mitglieder,“. Ein Name über der Anrede ist keiner.
    if (!o.titel && !m && w.koepfe && kopfartig({ t: y.t }) && woerter(y.t) >= 3 && GRUSS.test(nach.t) && /[,!]$/.test(nach.t)) return { art: "titel", n: 1, bloecke: [], titel: y.t };
    if (o.titel || !(m || kopfartig({ t: y.t }) && !w.gedicht && (istSatz(nach) || nach.fest || kopfartig(nach) && !!w.z[2] && (istSatz(w.z[2]) || w.z[2].fest) || struktur(w, 1)))) return null;
    return { art: "titel", n: 1, bloecke: [], titel: y.t };
  }

  // ------------------------------------------------------------ Text, der schon Überschriften hat (ab 1.6.0)
  /** Die Stufe einer sicheren Überschrift, schon gesetzt oder als „## …“ geschrieben; sonst 0. */
  function stufe(w, i) {
    var x = w.z[i], m;
    if (!x) return 0;
    if (x.fest) return x.b.art === "ueberschrift" && x.t.trim() ? +(x.b.daten || {}).ebene || 2 : 0;
    return (m = x.t.match(/^(#{1,6})\s+\S/)) ? Math.min(4, 2 + m[1].length - w.raute) : 0;
  }
  function kopfText(x) { return x.fest ? eng(x) : ohneFett(ab({ t: x.t.replace(/\s+#+$/, ""), f: x.f }, x.t.match(/^#{1,6}\s+/)[0].length)); }
  function absaetze(l) { return l.filter(function (x, n) { return !n || l[n - 1].bi !== x.bi; }).length; }
  function laenge(l) { return l.reduce(function (n, x) { return n + x.t.length; }, 0); }
  /** Die Abschnitte derselben Stufe ab Überschrift i, soweit sie nur schlichten Text tragen: [{kopf, zeilen}]. */
  function geschwister(w, i) {
    var z = w.z, s = stufe(w, i), l = [], k = i;
    while (stufe(w, k) === s) {
      var n = k + 1;
      while (z[n] && !z[n].fest && !stufe(w, n) && !markiert(z[n])) n++;
      if (n === k + 1 || z[n] && !z[n].fest && markiert(z[n])) break;
      l.push({ kopf: kopfText(z[k]), zeilen: z.slice(k + 1, n) }); k = n;
    }
    return { l: l, ende: k };
  }
  /** Aus Abschnitten ein Baustein. Hinter dem letzten ist das Ende offen: Er bekommt höchstens so viele Absätze wie die anderen. */
  function sammlung(z, i, l, art, felder, form) {
    var e = l[l.length - 1], n = Math.max.apply(null, l.slice(0, -1).map(function (x) { return absaetze(x.zeilen); })), bi = [];
    l[l.length - 1] = { kopf: e.kopf, zeilen: e.zeilen.filter(function (x) { if (bi.indexOf(x.bi) < 0) bi.push(x.bi); return bi.length <= n; }) };
    var b = eintraege(art, z[i], felder, l.map(function (e) {
      var x = {}; x[felder[felder.length - 2]] = e.kopf; x[felder[felder.length - 1]] = reihe(e.zeilen, "\n"); return x;
    }));
    if (b && form) b.daten.form = form;
    return b && { art: art, n: l.reduce(function (n, e) { return n + 1 + e.zeilen.length; }, 0), bloecke: [b], probe: l.map(function (e) { return e.kopf.t; }).join(" · ") };
  }
  var ABSCHNITT_NR = /^(?:(Schritt|Step|Étape|Etape|Paso)\s+)?(\d{1,2})\s*[:.)–—-]\s*(?=\S)/i;
  function karteGut(e) {
    return e.kopf.t.length <= 60 && !/^\d/.test(e.kopf.t) && !KOPFWORT.test(e.kopf.t) && absaetze(e.zeilen) <= 2 && laenge(e.zeilen) <= 260 && !e.zeilen.some(function (x) { return KONTAKT.test(x.t); });
  }
  /** Mehrere gleich gebaute kurze Abschnitte: Fragen mit Antworten, nummerierte Schritte oder Karten. */
  function abschnitte(w, i) {
    var z = w.z, s = stufe(w, i), oben = i - 1, g, l, k;
    if (!s) return null;
    while (oben >= 0 && !stufe(w, oben)) oben--;
    var eltern = stufe(w, oben) && stufe(w, oben) < s ? kopfText(z[oben]).t : "";
    g = geschwister(w, i);
    function lauf(passt) { var m = g.l.findIndex(function (e, j) { return !passt(e, j); }); return m < 0 ? g.l.slice() : g.l.slice(0, m); }
    // Fragen und Nummern erkennt man an der Überschrift selbst: Es zählen so viele, wie aufeinander folgen.
    l = lauf(function (e) { return /\?$/.test(e.kopf.t) && laenge(e.zeilen) <= 900; });
    if (l.length >= (FRAGENWORT.test(eltern) ? 2 : 3)) return sammlung(z, i, l, "fragen", ["frage", "antwort"]);
    l = lauf(function (e, j) { var m = e.kopf.t.match(ABSCHNITT_NR); return !!m && +m[2] === j + 1 && (!!m[1] || ANLEITUNG.test(eltern)) && laenge(e.zeilen) <= 500; });
    if (l.length >= 2) return sammlung(z, i, l.map(function (e) { return { kopf: ab(e.kopf, e.kopf.t.match(ABSCHNITT_NR)[0].length), zeilen: e.zeilen }; }), "zeitleiste", ["zeit", "titel", "text"], "schritte");
    // Karten nur, wenn unter der Überschrift darüber alles gleich gebaut ist: Steht dort noch ein anderer Abschnitt, bleibt es Text.
    if (s < 3 || !eltern || g.l.length < 3 || z[g.ende] && z[g.ende].fest && !/^(?:ueberschrift|trennlinie|umbruch|aufruf)$/.test(z[g.ende].b.art)) return null;
    for (k = g.ende; z[k] && !stufe(w, k);) k++;
    if (stufe(w, k) >= s) return null;
    var x = sammlung(z, i, g.l.slice(), "karten", ["titel", "text"]), n = 0;
    return x && g.l.every(function (e, j) { return karteGut(j < g.l.length - 1 ? e : { kopf: e.kopf, zeilen: e.zeilen.slice(0, x.n - 1 - n) }, n += 1 + e.zeilen.length); }) ? x : null;
  }
  /* So beginnt eine eigene Überschrift, kein Name: „Was Open Source bedeutet“, „Unser Weg“. */
  var KEIN_NAME = /^(?:Was|Wie|Warum|Wieso|Weshalb|Wer|Wo|Wann|Wohin|So|Über|Zum|Zur|Mein|Meine|Unser|Unsere|Dein|Deine|Ihr|Ihre|What|How|Why|Who|Where|When|About|My|Our|Your|Que|Qu.est-ce|Quoi|Pourquoi|Comment|Qui|Où|Quand|À propos|Mon|Ma|Notre|Nos|Votre|Qué|Cómo|Por qué|Quién|Dónde|Cuándo|Sobre|Mi|Nuestro|Nuestra|Nuestros|Su)(?![\wäöüßéáíóú])/i;
  /** Dasselbe in schlichtem Text: gleich unter einer Überschrift im Wechsel ein Name und ein kurzer Absatz, mindestens dreimal. */
  function paare(w, i) {
    var z = w.z, l = [], k = i;
    if (w.gedicht || !(w.kopf[i - 1] || stufe(w, i - 1))) return null;
    function satz(x) { return !!x && !x.fest && !x.teil && istSatz(x) && !markiert(x) && !KASTEN.test(x.t) && !/^["„“«»–—-]/.test(x.t); }
    function name(j) { var x = z[j]; return !!x && !x.teil && !stufe(w, j) && kopfartig(x) && woerter(x.t) <= 3 && !/^\d|\?$/.test(x.t) && !KOPFWORT.test(x.t) && !EINSTIEG.test(x.t) && !KEIN_NAME.test(x.t) && !markiert(x) && satz(z[j + 1]); }
    while (name(k)) { l.push({ kopf: ohneFett(z[k]), zeilen: [z[k + 1]] }); k += 2; if (satz(z[k])) break; }
    // Ist der Absatz unter dem letzten deutlich länger als alle davor, beginnt dort der nächste Abschnitt des Texts.
    var n = l.length - 1;
    if (n >= 3 && laenge(l[n].zeilen) > 80 && laenge(l[n].zeilen) > 1.5 * Math.max.apply(null, l.slice(0, n).map(function (e) { return laenge(e.zeilen); }))) { l.pop(); return l.every(karteGut) ? sammlung(z, i, l, "karten", ["titel", "text"]) : null; }
    // Nach einem zweiten Absatz ist Schluss. Folgt danach noch ein Name, sind die Abschnitte nicht gleich gebaut.
    for (var j = k; satz(z[j]);) j++;
    return l.length < 3 || j > k && name(j) || !l.every(karteGut) ? null : sammlung(z, i, l, "karten", ["titel", "text"]);
  }
  /** Der erste kurze Absatz über der ersten Überschrift leitet ein, wenn danach noch weitere Überschriften folgen. Kommt
   *  nach allen anderen Regeln, denn erst dann steht fest, was eine Überschrift ist. */
  function einleitung(w, o) {
    var z = w.z, i = w.titelDa ? 1 : 0, x;
    // In einem Word-Dokument steht der Titel oft als einzige „Überschrift 1“ oben im Text.
    var oben = stufe(w, i) === 1 && z.filter(function (y, k) { return stufe(w, k) === 1; }).length === 1;
    if (oben) i++;
    x = z[i];
    function kopfAn(k) { return !!(w.kopf[k] || stufe(w, k)); }
    if (!w.titelDa && !o.titel && !oben || !x || x.fest || x.teil || w.belegt[i] || !istSatz(x) || x.t.length > 320 || woerter(x.t) < 5 || /[:?]$/.test(x.t)) return null;
    if (/^["„“«»–—-]/.test(x.t) || GRUSS.test(x.t) || NEBENBEI.test(x.t) || KONTAKT.test(x.t) || !kopfAn(i + 1) || !z.some(function (y, k) { return k > i + 1 && kopfAn(k); })) return null;
    // Ein Manuskript mit Kapiteln oder ein Bericht mit eigener „Einleitung“ braucht keine zweite.
    if (z.some(function (y) { return KAPITEL.test(y.t) || EINSTIEG.test(y.t.replace(/^(?:#{1,6}|\d{1,2}[.)]?)\s+/, "")); })) return null;
    return { art: "einleitung", n: 1, von: i, bloecke: [block("infokasten", x, x)] };
  }

  var REGELN = [trennlinie, tabelle, checkliste, kennzahlen, zeitleiste, fragen, schritte, nummeriert, punkte, angaben, ablauf, zitat, infokasten, aufgezaehlt];
  function struktur(w, i) {
    for (var r = 0; r < REGELN.length; r++) { var x = REGELN[r](w, i); if (x) return x; }
    return null;
  }
  function notenZahl(l) { return l.reduce(function (n, x) { return n + x.filter(function (f) { return f.art === "fussnote"; }).length; }, 0); }
  function blockNoten(b) { var f = (b.daten || {}).formate || {}; return notenZahl(Object.keys(f).map(function (k) { return f[k]; })); }
  /** Ein Gedicht, ein Briefkopf: fast nur kurze Zeilen, viele davon ohne Satzende. Dort ist keine davon eine
   *  Überschrift. Kurze Absätze mit Überschriften sehen anders aus: Ohne Satzende steht dort nie mehr als eine
   *  Zeile oder zwei, und sie hat wenige Wörter. */
  function istGedicht(z) {
    var n = z.length, lauf = 0, laengster = 0;
    if (n < 4 || z.some(function (x) { return x.fest || markiert(x) || /:$|^\d/.test(x.t) || KAPITEL.test(x.t); })) return false;
    var ohne = z.filter(function (x) { var o = !/[.!?]["“”»]*$/.test(x.t); lauf = o ? lauf + 1 : 0; laengster = Math.max(laengster, lauf); return o; });
    return z.filter(function (x) { return x.t.length < 60; }).length >= n * 0.85 && ohne.length >= n * 0.5 && (laengster >= 3 || ohne.reduce(function (s, x) { return s + woerter(x.t); }, 0) >= ohne.length * 4);
  }

  /** Liest den Text. o = {titel: der eigene Titel oder "", zeichen: false lässt **fett** und [Links](…) stehen}. */
  function lesen(bloecke, o) {
    o = o || {};
    var geaendert = {}, roh = bloecke, stellen = [];
    if (o.zeichen !== false) bloecke = bloecke.map(function (b, i) {
      if (b.art !== "absatz" || !/[*_\]]/.test(b.text || "")) return b;
      var f = ((b.daten || {}).formate || {}).t || [], x = zeichenLesen({ t: b.text, f: f });
      if (x.t === b.text) return b;
      geaendert[i] = true;
      var dt = Object.assign({}, b.daten); delete dt.formate;
      return Object.assign({}, b, { text: x.t, daten: mitFormaten(dt, { t: x.f }) });
    });
    var z = zeilenVon(bloecke), w = { z: z, kopf: {}, belegt: {}, gedicht: istGedicht(z), koepfe: false, raute: 6 };
    z.forEach(function (x, i) { var m = !x.fest && x.t.match(/^(#{1,6})\s+\S/); if (m && !(i === 0 && m[1].length === 1)) w.raute = Math.min(w.raute, m[1].length); });
    // Hat der Text sichere Überschriften (Fließtext davor und danach)? Das hilft bei mehrdeutigen Listenenden.
    w.koepfe = !w.gedicht && z.some(function (x, i) { return x.fest ? x.b.art === "ueberschrift" : i > 0 && z[i + 1] && kopfartig(x) && !x.teil && (istSatz(z[i - 1]) || z[i - 1].fest) && istSatz(z[i + 1]); });
    function dazu(s, i) {
      s.von = i; s.id = s.art + ":" + (z[i].b.id || z[i].bi) + ":" + i;
      s.probe = s.probe || s.titel || z[i].t.trim();
      return s;
    }
    function gleichVieleNoten(s, i) { return notenZahl(z.slice(i, i + s.n).map(function (x) { return x.f; })) === s.bloecke.reduce(function (n, b) { return n + blockNoten(b); }, 0); }
    for (var i = 0; i < z.length;) {
      var s = z[i].fest ? abschnitte(w, i) : titel(w, i, o) || abschnitte(w, i) || paare(w, i) || struktur(w, i) || ueberschrift(w, i);
      if (!s || !gleichVieleNoten(s, i)) { i++; continue; }
      if (s.art === "ueberschrift") w.kopf[i] = s.stufe;
      if (s.art === "titel") w.titelDa = true;
      for (var k = 0; k < s.n; k++) w.belegt[i + k] = true;
      stellen.push(dazu(s, i)); i += s.n;
    }
    var ein = einleitung(w, o);
    if (ein) stellen.splice(w.titelDa ? 1 : 0, 0, dazu(ein, ein.von));
    if (Object.keys(geaendert).length || o.zeichen === false && roh.some(function (b) { return b.art === "absatz" && zeichenLesen({ t: b.text || "", f: [] }).t !== (b.text || ""); })) stellen.unshift({ art: "zeichen", id: "zeichen", n: 0, von: -1, bloecke: [] });
    return { bloecke: bloecke, zeilen: z, stellen: stellen, geaendert: geaendert };
  }

  /** Setzt die Blöcke zusammen: {bloecke, titel (null: bleibt), orte: je Block die Kennung seiner Stelle oder null}. */
  function anwenden(e, aus) {
    aus = aus || {};
    var deckt = {}, aller = {}, neu = [], orte = [], titel = null, je = {};
    e.stellen.forEach(function (s) {
      for (var k = 0; k < s.n; k++) { aller[s.von + k] = s; if (!aus[s.id]) deckt[s.von + k] = s; }
      if (s.titel && !aus[s.id]) titel = s.titel;
    });
    e.zeilen.forEach(function (z, i) { (je[z.bi] = je[z.bi] || []).push(i); });
    function dazu(b, ort) { neu.push(b); orte.push(ort || null); }
    // Ein leerer Absatz neben einem neuen Baustein hat ausgedient: Den Abstand setzt jetzt der Baustein.
    function nachbar(bi, r) { for (var k = bi + r; k >= 0 && k < e.bloecke.length; k += r) if (je[k]) { var l = je[k]; return !!deckt[l[r < 0 ? l.length - 1 : 0]]; } return false; }
    e.bloecke.forEach(function (b, bi) {
      var l = je[bi];
      if (!l) { if (b.art !== "absatz" || !(nachbar(bi, -1) || nachbar(bi, 1))) dazu(b); return; }
      if (!l.some(function (i) { return deckt[i]; })) { dazu(b, aller[l[0]] ? aller[l[0]].id : e.geaendert[bi] ? "zeichen" : null); return; }
      var rest = [];
      function absatz() {
        if (!rest.length) return;
        var x = reihe(rest, "\n"), dt = (b.daten || {}).ausrichtung ? { ausrichtung: b.daten.ausrichtung } : {};
        dazu({ art: "absatz", text: x.t, daten: mitFormaten(dt, { t: x.f }), id: null }); rest = [];
      }
      l.forEach(function (i) {
        var s = deckt[i];
        if (!s) { rest.push(e.zeilen[i]); return; }
        absatz();
        if (s.von === i) s.bloecke.forEach(function (x) { dazu({ id: x.aus, art: x.art, text: x.text, daten: x.daten }, s.id); });
      });
      absatz();
    });
    return { bloecke: neu, orte: orte, titel: titel };
  }

  // ------------------------------------------------------------ Das Fenster
  P.texte("gst", {
    de: { knopf: "Gestalten", titel: "Text gestalten", oeffnen: "Text gestalten …", tip: "Überschriften, Listen, Karten und andere Bausteine aus dem Text machen",
      eine: "Publisher hat eine Stelle gefunden.", mehrere: "Publisher hat {n} Stellen gefunden.", wortlaut: "Der Wortlaut bleibt. Ohne Häkchen bleibt eine Stelle, wie sie ist.",
      vorschau: "Vorschau", stellen: "Gefundene Stellen", alle: "Alle", uebernehmen: "Übernehmen", fertig: "Text gestaltet",
      nichts: "Hier gibt es nichts zu gestalten.", nichtsText: "Publisher sucht nach klaren Zeichen: eine kurze Zeile über einem Absatz wird zur Überschrift, Zeilen mit „-“ zur Liste, „Hinweis: …“ zum Infokasten, mehrere Fragen mit Antworten zu „Fragen & Antworten“ und mindestens drei kurze Abschnitte unter einer Überschrift zu Karten.", nichtsHand: "Alles andere findest du unter „Einfügen“.",
      a_titel: "Titel", a_einleitung: "Einleitung", a_nummeriert: "Nummerierung", a_zeichen: "Fett, kursiv und Links", zeichenText: "Aus **Sternchen** und [Links](…) wird echte Formatierung" },
    en: { knopf: "Design", titel: "Design text", oeffnen: "Design text …", tip: "Turn the text into headings, lists, cards and other blocks",
      eine: "Publisher found one place.", mehrere: "Publisher found {n} places.", wortlaut: "The wording stays. Without a tick, a place stays as it is.",
      vorschau: "Preview", stellen: "Places found", alle: "All", uebernehmen: "Apply", fertig: "Text designed",
      nichts: "There is nothing to design here.", nichtsText: "Publisher looks for clear signs: a short line above a paragraph becomes a heading, lines with “-” a list, “Note: …” an info box, several questions with answers “Questions & answers”, and at least three short sections under one heading become cards.", nichtsHand: "You will find everything else under “Insert”.",
      a_titel: "Title", a_einleitung: "Introduction", a_nummeriert: "Numbered list", a_zeichen: "Bold, italic and links", zeichenText: "**Asterisks** and [links](…) become real formatting" },
    fr: { knopf: "Mise en forme", titel: "Mettre le texte en forme", oeffnen: "Mettre le texte en forme …", tip: "Transformer le texte en titres, listes, cartes et autres blocs",
      eine: "Publisher a trouvé un passage.", mehrere: "Publisher a trouvé {n} passages.", wortlaut: "Les mots ne changent pas. Sans coche, un passage reste tel quel.",
      vorschau: "Aperçu", stellen: "Passages trouvés", alle: "Tous", uebernehmen: "Appliquer", fertig: "Texte mis en forme",
      nichts: "Il n’y a rien à mettre en forme ici.", nichtsText: "Publisher cherche des signes clairs : une ligne courte au-dessus d’un paragraphe devient un titre, des lignes avec « - » une liste, « Remarque : … » un encadré, plusieurs questions avec réponses « Questions et réponses », et au moins trois courtes sections sous un même titre deviennent des cartes.", nichtsHand: "Tu trouves tout le reste sous « Insérer ».",
      a_titel: "Titre", a_einleitung: "Introduction", a_nummeriert: "Liste numérotée", a_zeichen: "Gras, italique et liens", zeichenText: "Les **astérisques** et les [liens](…) deviennent une vraie mise en forme" },
    es: { knopf: "Diseñar", titel: "Diseñar el texto", oeffnen: "Diseñar el texto …", tip: "Convertir el texto en títulos, listas, tarjetas y otros bloques",
      eine: "Publisher ha encontrado un lugar.", mehrere: "Publisher ha encontrado {n} lugares.", wortlaut: "Las palabras no cambian. Sin marca, un lugar queda como está.",
      vorschau: "Vista previa", stellen: "Lugares encontrados", alle: "Todos", uebernehmen: "Aplicar", fertig: "Texto diseñado",
      nichts: "Aquí no hay nada que diseñar.", nichtsText: "Publisher busca señales claras: una línea corta sobre un párrafo se convierte en título, las líneas con «-» en lista, «Nota: …» en recuadro, varias preguntas con respuestas en «Preguntas y respuestas», y al menos tres secciones cortas bajo un mismo título en tarjetas.", nichtsHand: "Todo lo demás lo encuentras en «Insertar».",
      a_titel: "Título", a_einleitung: "Introducción", a_nummeriert: "Lista numerada", a_zeichen: "Negrita, cursiva y enlaces", zeichenText: "Los **asteriscos** y los [enlaces](…) se convierten en formato real" }
  });
  var SYMBOL = { titel: "article", zeichen: "text-b", ueberschrift: "text-h-one", liste: "list-bullets", nummeriert: "list-numbers", schritte: "list-checks", checkliste: "check-square", infokasten: "info", zitat: "quotes", fragen: "question", kennzahlen: "chart-bar", zeitleiste: "folge", tabelle: "table", trennlinie: "minus", karten: "cards", einleitung: "text-align-left" };
  /* Was das offene Fenster zeigt: {d, e (Ergebnis), aus: {Kennung: true} (abgewählt), zeigen (Stelle, zu der die Vorschau rollt)}. */
  var da = null;
  /** Der eigene Titel; der Platzhalter „Ohne Titel“ zählt nicht. */
  function eigener(d) { var s = (d.titel || "").trim(); return s === t("texte.ohneTitel") || s === t("text.titelLos") ? "" : s; }
  function neuLesen() { da.e = lesen(da.d.bloecke, { titel: eigener(da.d), zeichen: !da.aus.zeichen }); }
  function oeffnen(d) { da = { d: d, aus: {} }; neuLesen(); P.setze({ offen: "tgestalten" }); }
  function schliessen() { da = null; P.setze({ offen: null }); B.fokus("text-gestalten"); }
  function gewaehlt() { return da.e.stellen.filter(function (s) { return !da.aus[s.id]; }); }
  function setzen(ids, an, zeigen) {
    var zeichen = !!da.aus.zeichen;
    ids.forEach(function (id) { if (an) delete da.aus[id]; else da.aus[id] = true; });
    if (zeichen !== !!da.aus.zeichen) neuLesen();
    da.zeigen = zeigen || null; P.planen();
  }
  function uebernehmen() {
    var d = da.d, x = anwenden(da.e, da.aus), vergeben = {};
    da = null;
    P.bereich.beenden(); K.sichern(d);
    d.bloecke = x.bloecke.map(function (b) {
      var n = K.klon(b);
      if (!n.id || vergeben[n.id]) n.id = K.neueId();
      vergeben[n.id] = true;
      return n;
    });
    if (!d.bloecke.length) d.bloecke = [K.neuerBlock("absatz")];
    if (x.titel) d.titel = x.titel;
    d.inlineAuswahl = null; d.fokusBlock = d.bloecke[0].id;
    P.setze({ offen: null }); K.geaendert(d);
    B.toast(t("gst.fertig"), function () { K.rueckgaengig(d); });
    B.fokus("text-gestalten");
  }
  function name(s) {
    if (/^(?:titel|nummeriert|zeichen|einleitung)$/.test(s.art)) return t("gst.a_" + s.art);
    return s.art === "zeitleiste" ? t(s.bloecke[0].daten.form === "schritte" ? "bau.formSchritte" : "bau.formZeit") : P.bau.name(s.art);
  }
  /** Der Anfang der Stelle, ohne die Zeichen der Gliederung, die ohnehin wegfallen. */
  function auszug(s) { s = s.replace(/^(?:#{1,6}\s|>\s*|\|\s*|(?:[-*•]\s+)?\[[ xX✓]?\]\s*|[-–—*•☐☑☒□]\s+)/, "").replace(/\s*\|\s*$/, "").replace(/\s*\|\s*/g, " · ").replace(/\s+/g, " "); return s.length > 70 ? s.slice(0, 68).replace(/\s+\S*$/, "") + " …" : s; }

  /** Der Text, wie er wird: dieselben Zeilen wie im Blatt, nur ohne Bedienung. Neues trägt einen Strich am Rand. */
  function vorschau(d) {
    var x = anwenden(da.e, da.aus), web = P.abschnitte.blatt(d);
    var schau = { id: d.id, kopf: d.kopf, titel: x.titel || d.titel, bloecke: x.bloecke.map(function (b, i) { return Object.assign({}, b, { id: "vorschau" + i }); }) }, nr = K.nummern(schau);
    var ziel = da.zeigen; da.zeigen = null;
    if (ziel) P.danach(function () {
      var n = document.querySelector("[data-k='gst-vorschau'] " + P.auswahl("data-stelle-von", ziel));
      if (n) n.scrollIntoView({ block: "center" });
    }, true);
    var ti = da.e.stellen.find(function (s) { return s.art === "titel"; });
    return h("section", { class: "gst-vorschau", "data-k": "gst-vorschau", "data-scroll": "gst-vorschau", tabindex: "0", "aria-label": t("gst.vorschau") },
      h("div", { class: "ta-blatt-rahmen gst-blatt", "data-website": web || null },
        h("article", { class: "ta-blatt", lang: K.textSprache(d) },
          h("h1", { class: "ta-titel", "data-stelle-von": ti ? ti.id : null, "data-neu": ti && !da.aus[ti.id] ? "1" : null }, schau.titel || t("text.titelLos")),
          schau.bloecke.map(function (b, i) {
            var n = K.zeile(schau, b, i, true, nr[i]), ort = x.orte[i];
            if (ort) { n.setAttribute("data-stelle-von", ort); if (!da.aus[ort]) n.setAttribute("data-neu", "1"); }
            return n;
          }))));
  }
  function auswahl() {
    var l = da.e.stellen, an = gewaehlt().length;
    return h("section", { class: "gst-stellen", "data-scroll": "gst-stellen", "aria-label": t("gst.stellen") },
      l.length < 2 ? null : h("label", { class: "gst-stelle gst-alle" },
        h("input", { type: "checkbox", "data-k": "gst-alle", checked: an === l.length, ref: function (n) { n.indeterminate = an > 0 && an < l.length; }, onChange: function () { setzen(l.map(function (s) { return s.id; }), an < l.length); } }),
        h("span", { class: "gst-name" }, t("gst.alle"))),
      h("ul", { class: "gst-liste" }, l.map(function (s) {
        return h("li", null, h("label", { class: "gst-stelle", "data-art": s.art },
          h("input", { type: "checkbox", "data-k": "gst-" + s.id, checked: !da.aus[s.id], onChange: function (e) { setzen([s.id], e.target.checked, s.id); } }),
          P.bau.symbol(SYMBOL[s.art]),
          h("span", { class: "gst-name" }, name(s)),
          h("span", { class: "gst-auszug" }, s.art === "zeichen" ? t("gst.zeichenText") : auszug(s.probe))));
      })));
  }
  function fenster(d) {
    if (!da || da.d !== d) return null;
    var l = da.e.stellen;
    if (!l.length) return B.fenster({ k: "text-gestalten-fenster", titel: t("gst.titel"), icon: "paint-brush", breite: "520px", onSchliessen: schliessen,
      inhalt: h("div", { class: "gst-leer", "data-k": "gst-leer" }, h("strong", null, t("gst.nichts")), h("p", null, t("gst.nichtsText")), h("p", null, t("gst.nichtsHand"))) });
    return B.fenster({ k: "text-gestalten-fenster", klasse: "gst-fenster", titel: t("gst.titel"), icon: "paint-brush", breite: "1120px", onSchliessen: schliessen,
      inhalt: [vorschau(d), h("div", { class: "gst-seite" }, h("p", { class: "gst-text", role: "status" }, h("strong", null, l.length === 1 ? t("gst.eine") : t("gst.mehrere", { n: l.length })), " " + t("gst.wortlaut")), auswahl())],
      fuss: h("button", { class: "btn btn-primary", type: "button", "data-art": "haupt", "data-k": "gst-uebernehmen", disabled: !gewaehlt().length || null, onClick: uebernehmen }, t("gst.uebernehmen")) });
  }

  P.gestalten = { anbinden: function (kern) { K = kern; }, lesen: lesen, anwenden: anwenden, eingefuegt: eingefuegt, oeffnen: oeffnen, fenster: fenster };
})();
