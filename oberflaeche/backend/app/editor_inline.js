/* Zeichenbereiche statt ausführbarem HTML. Text, Auswahl und Revision bleiben die Grundlage. */
(function () {
  "use strict";
  var h = P.h, t = P.t, dialog = null;
  P.texte("zeichen", {
    de: { adresse:"Linkadresse", notiz:"Fußnotentext", uebernehmen:"Übernehmen", entfernen:"Entfernen", markieren:"Markiere zuerst den Text für einen Link oder eine Fußnote.", ungueltig:"Gib eine vollständige Adresse mit https://, http:// oder einen Websitepfad mit / ein.", leer:"Trage einen Fußnotentext ein.", anmerkungen:"Anmerkungen" },
    en: { adresse:"Link address", notiz:"Footnote text", uebernehmen:"Apply", entfernen:"Remove", markieren:"Select the text for a link or footnote first.", ungueltig:"Enter an https:// or http:// address, or a website path starting with /.", leer:"Enter a footnote text.", anmerkungen:"Notes" },
    fr: { adresse:"Adresse du lien", notiz:"Texte de la note", uebernehmen:"Appliquer", entfernen:"Supprimer", markieren:"Sélectionne d’abord le texte du lien ou de la note.", ungueltig:"Saisis une adresse https:// ou http://, ou un chemin commençant par /.", leer:"Saisis une note.", anmerkungen:"Notes" },
    es: { adresse:"Dirección del enlace", notiz:"Texto de la nota", uebernehmen:"Aplicar", entfernen:"Eliminar", markieren:"Selecciona primero el texto del enlace o de la nota.", ungueltig:"Introduce una dirección https:// o http://, o una ruta que empiece por /.", leer:"Escribe una nota.", anmerkungen:"Notas" }
  });
  function bezug(d, key) { var p = key.indexOf(":"), id = key.slice(0, p), feld = key.slice(p + 1), b = d.bloecke.find(function (b) { return b.id === id; }); return p < 0 || !b ? null : { b:b, feld:feld }; }
  function liste(b, feld) { return ((b.daten || {}).formate || {})[feld] || []; }
  function schreiben(b, feld, l) {
    b.daten = b.daten || {}; b.daten.formate = b.daten.formate || {};
    if (l.length) b.daten.formate[feld] = l.sort(function (a,b) { return a.von-b.von || a.bis-b.bis; }); else delete b.daten.formate[feld];
    if (!Object.keys(b.daten.formate).length) delete b.daten.formate;
  }
  function bereichSetzen(b, feld, a, e, art, wert, entfernen) {
    var neu = [];
    liste(b, feld).forEach(function (x) {
      if(x.art===art && x.von===a && x.bis===e)return;
      if (x.art !== art || x.bis <= a || x.von >= e) neu.push(x);
      else { if (x.von < a) neu.push(Object.assign({},x,{bis:a})); if (x.bis > e) neu.push(Object.assign({},x,{von:e})); }
    });
    if (!entfernen && (e>a || art==="fussnote")) neu.push(Object.assign({von:a,bis:e,art:art},wert ? {wert:wert}:{}));
    // Aneinander anschließende gleichartige Bereiche zusammenführen.
    neu.sort(function(a,b){return a.von-b.von;});
    var aus=[];
    neu.forEach(function(x){var alt=aus.find(function(y){return y.art===x.art&&y.wert===x.wert&&y.bis>=x.von;});if(alt)alt.bis=Math.max(alt.bis,x.bis);else aus.push(Object.assign({},x));});
    schreiben(b,feld,aus);
  }
  /** Die Formate folgen einer Eingabe. `marke` ist die Schreibmarke danach: Sie sagt, welches von zwei gleichen
   *  Zeichen nebeneinander dazukam oder ging. */
  function aendern(d,key,vor,nach,marke) {
    var z=bezug(d,key); if(!z)return;
    var hinter=d.inlineNotenDavor&&d.inlineNotenDavor.key===key?d.inlineNotenDavor.werte:[];d.inlineNotenDavor=null;
    var weg=d.inlineNotenWeg;
    if(weg&&weg.key===key){schreiben(z.b,z.feld,liste(z.b,z.feld).filter(function(x){return weg.werte.indexOf(JSON.stringify(x))<0;}));d.inlineNotenWeg=null;}
    if(vor===nach)return;
    var a=0,ende=0;
    while(a<vor.length&&a<nach.length&&vor[a]===nach[a])a++;
    while(ende<vor.length-a&&ende<nach.length-a&&vor[vor.length-1-ende]===nach[nach.length-1-ende])ende++;
    if(a>0 && /[\uD800-\uDBFF]/.test(vor[a-1]) && /[\uDC00-\uDFFF]/.test(vor[a]||""))a--;
    var altBis=vor.length-ende,neuBis=nach.length-ende,delta=neuBis-altBis;
    if(marke!=null){
      var von0=delta>0?marke-delta:marke,bis0=von0+Math.max(0,-delta);
      if(von0>=0&&(a===altBis||neuBis===a)&&vor.slice(0,von0)===nach.slice(0,von0)&&vor.slice(bis0)===nach.slice(Math.max(von0,marke))){a=von0;altBis=bis0;neuBis=altBis+delta;}
    }
    var rein=a===altBis;
    var neu=liste(z.b,z.feld).map(function(x){
      var steht=x.art==="fussnote"&&hinter.indexOf(JSON.stringify(x))>=0;
      // Eine Fußnote bleibt an ihrem Wort: Was hinter ihr geschrieben wird, steht hinter ihr.
      if(x.von===x.bis){var p=x.von<a||x.von===a&&(!rein||steht)?x.von:x.von>=altBis?x.von+delta:a;return Object.assign({},x,{von:p,bis:p});}
      var von=x.von>=altBis?x.von+delta:Math.min(x.von,a),bis=x.bis<a?x.bis:x.bis>=altBis?x.bis+delta:neuBis;
      // Wie in Word: Neuer Text nimmt das Format des Zeichens davor an, am Anfang des Absatzes das des Zeichens
      // danach. Ein Link endet an seinem Ende.
      if(rein&&x.von===a)von=a===0&&x.art!=="link"?0:x.von+delta;
      if(rein&&x.bis===a&&(x.art==="link"||steht))bis=x.bis;
      return Object.assign({},x,{von:Math.max(0,von),bis:Math.min(nach.length,bis)});
    }).filter(function(x){return x.bis>x.von || x.art==="fussnote";});
    schreiben(z.b,z.feld,neu);
    var vormerk=d.inlineVormerk;if(vormerk&&vormerk.key===key&&neuBis>a)Object.keys(vormerk.werte).forEach(function(art){bereichSetzen(z.b,z.feld,a,neuBis,art,null,!vormerk.werte[art]);});
  }
  function teile(text,l) {
    var grenzen=new Set([0,text.length]);l.forEach(function(x){grenzen.add(Math.max(0,Math.min(text.length,x.von)));grenzen.add(Math.max(0,Math.min(text.length,x.bis)));});
    var g=Array.from(grenzen).sort(function(a,b){return a-b;});
    var aus=[];
    function punkt(n){l.filter(function(x){return x.art==="fussnote"&&x.von===n&&x.bis===n;}).forEach(function(x){aus.push({text:"",bis:n,formate:[x]});});}
    punkt(0);g.slice(0,-1).forEach(function(a,i){aus.push({text:text.slice(a,g[i+1]),bis:g[i+1],formate:l.filter(function(x){return x.von<=a&&x.bis>=g[i+1]&&x.bis>x.von;})});punkt(g[i+1]);});return aus;
  }
  function noten(b) { var f=(b.daten||{}).formate||{},l=[];Object.keys(f).sort(function(a,b){return a===b?0:a==="t"?-1:b==="t"?1:a.localeCompare(b,"en",{numeric:true});}).forEach(function(k){f[k].forEach(function(x){if(x.art==="fussnote")l.push(x);});});return l; }
  /* Meist zeigt das Feld nach einer Eingabe schon, was das Modell sagt: Die Engine hat den Buchstaben selbst
   * gesetzt. Dann bleibt alles stehen. Neu aufgebaut würde sonst bei jedem Tastendruck der ganze Absatz, und
   * das Setzen der Schreibmarke danach kostet in langen Texten ein Vielfaches des Tippens. Verglichen werden
   * Läufe: zusammenhängender Text mit denselben Formaten, dazwischen die Fußnoten. */
  var FORMATTAG={STRONG:"fett",EM:"kursiv",U:"unterstrichen",S:"durchgestrichen"};
  function lauf(l,text,form){var v=l[l.length-1];if(v&&v[1]===form&&form!=="#")v[0]+=text;else if(text||form==="#")l.push([text,form]);}
  function laeufeImFeld(el){
    var l=[],gut=true;
    (function geh(k,formen){for(var n=k.firstChild;n&&gut;n=n.nextSibling){
      if(n.nodeType===3){lauf(l,n.data,formen.slice().sort().join("\u0001"));continue;}
      var art=n.nodeType===1&&FORMATTAG[n.tagName];
      if(art)geh(n,formen.concat(art));
      else if(n.nodeType===1&&n.className==="ta-inline-link")geh(n,formen.concat("link:"+n.title));
      else if(n.nodeType===1&&n.className==="ta-inline-fussnote")lauf(l,n.getAttribute("data-notiz")+n.getAttribute("data-notiz-wert"),"#");
      else gut=false;
    }})(el,[]);
    return gut?JSON.stringify(l):null;
  }
  function laeufeImModell(b,text,l){
    var aus=[];
    teile(text,l).forEach(function(s){
      lauf(aus,s.text,s.formate.filter(function(x){return x.art!=="fussnote";}).map(function(x){return x.art==="link"?"link:"+x.wert:x.art;}).sort().join("\u0001"));
      s.formate.forEach(function(x){if(x.art==="fussnote"&&x.bis===s.bis)lauf(aus,(noten(b).indexOf(x)+1)+JSON.stringify(x),"#");});
    });
    return JSON.stringify(aus);
  }
  function zeichnen(el,d,key,text) {
    var z=bezug(d,key), l=z?liste(z.b,z.feld):[];
    if(laeufeImFeld(el)===laeufeImModell(z&&z.b,text,l))return;
    var sel=document.activeElement===el&&el._inlineOptionen&&el._inlineOptionen.lesen(el);
    el.replaceChildren.apply(el,teile(text,l).map(function(s){
      var n=document.createTextNode(s.text);
      s.formate.forEach(function(x){var tag={fett:"strong",kursiv:"em",unterstrichen:"u",durchgestrichen:"s"}[x.art],a;
        if(tag)a=h(tag,null,n);
        else if(x.art==="link")a=h("span",{class:"ta-inline-link",title:x.wert},n);
        if(a)n=a;
      });
      return [n].concat(s.formate.filter(function(x){return x.art==="fussnote"&&x.bis===s.bis;}).map(function(x){
        var nr=String(noten(z.b).indexOf(x)+1);
        return h("span",{class:"ta-inline-fussnote",contenteditable:"false",title:x.wert,"data-notiz":nr,"data-notiz-wert":JSON.stringify(x),"aria-label":t("text.fussnote")+" "+nr+": "+x.wert});
      }));
    }).flat());if(sel)el._inlineOptionen.setzen(el,sel.a,sel.e,sel.notiz);
  }
  function markePunkt(el,ort){if(!ort)return null;var n=Array.from(el.querySelectorAll("[data-notiz-wert]")).find(function(n){return n.getAttribute("data-notiz-wert")===ort.wert;});return n?[n.parentNode,Array.prototype.indexOf.call(n.parentNode.childNodes,n)+(ort.nach?1:0)]:null;}
  function markeOrt(el,r,pos){
    if(!r.collapsed)return null;
    var aus=null;
    el.querySelectorAll("[data-notiz-wert]").forEach(function(n){var x=JSON.parse(n.getAttribute("data-notiz-wert"));if(x.bis!==pos)return;var vor=document.createRange();vor.setStartBefore(n);vor.collapse(true);aus={wert:n.getAttribute("data-notiz-wert"),nach:r.compareBoundaryPoints(Range.START_TO_START,vor)>0};});return aus;
  }
  function vorEingabe(el){
    var s=window.getSelection();if(!s||!s.rangeCount)return;
    if(s.isCollapsed){
      // Die Fußnoten, hinter denen die Schreibmarke steht (aendern): An derselben Stelle im Text steht sie auch davor.
      var r=s.getRangeAt(0),davor=Array.from(el.querySelectorAll("[data-notiz-wert]")).filter(function(n){return r.comparePoint(n,0)<0;});
      el._d.inlineNotenDavor=davor.length?{key:el._key,werte:davor.map(function(n){return n.getAttribute("data-notiz-wert");})}:null;return;
    }
    var werte=Array.from(el.querySelectorAll("[data-notiz-wert]")).filter(function(n){return s.containsNode(n,true);}).map(function(n){return n.getAttribute("data-notiz-wert");});
    if(werte.length)el._d.inlineNotenWeg={key:el._key,werte:werte};
  }
  function loeschen(el,taste,sichern,geaendert){
    var d=el._d,z=bezug(d,el._key),s=window.getSelection();if(!z||!s||!s.rangeCount)return false;
    var r=s.getRangeAt(0),a=el._inlineOptionen.lesen(el);if(!a||a.a!==a.e)return false;
    var kandidat=Array.from(el.querySelectorAll("[data-notiz-wert]")).find(function(n){
      var x=JSON.parse(n.getAttribute("data-notiz-wert"));if(x.bis!==a.a)return false;
      if(!r.collapsed)return s.containsNode(n,true);
      var grenze=document.createRange();if(taste==="Delete")grenze.setStartAfter(n);else grenze.setStartBefore(n);grenze.collapse(true);
      var lage=r.compareBoundaryPoints(Range.START_TO_START,grenze);return taste==="Delete"?lage<0:lage>0;
    });
    if(!kandidat)return false;
    sichern();var wert=kandidat.getAttribute("data-notiz-wert");schreiben(z.b,z.feld,liste(z.b,z.feld).filter(function(x){return JSON.stringify(x)!==wert;}));
    zeichnen(el,d,el._key,el.textContent);el._inlineOptionen.setzen(el,a.a,a.a);geaendert();return true;
  }
  function auswahlMerken(el) {
    if(!el||!el._inlineOptionen||!el._d)return;
    var s=el._inlineOptionen.lesen(el);if(!s)return;
    var d=el._d,alt=d.inlineAuswahl;
    if(alt&&(alt.key!==el._key||alt.a!==s.a||alt.e!==s.e))d.inlineVormerk=null;
    d.inlineAuswahl={key:el._key,a:s.a,e:s.e};
    ["fett","kursiv","unterstrichen","durchgestrichen"].forEach(function(art){var k=document.querySelector(P.auswahl("data-k","text-band-"+art));if(k&&k.hasAttribute("aria-pressed"))k.setAttribute("aria-pressed",String(aktiv(d,art)));});
  }
  document.addEventListener("selectionchange",function(){auswahlMerken(document.activeElement);});
  function feld(el,d,key,o,statisch) {
    el._inlineOptionen=o;
    if(!statisch&&!el._inlineFokus){el._inlineFokus=true;el.addEventListener("focus",function(){
      // Der Kern fokussiert zuerst und stellt danach die Auswahl wieder her. Der kurzzeitige
      // Offset 0 darf eine vor dem Tippen eingeschaltete Zeichenformatierung nicht verwerfen.
      Promise.resolve().then(function(){if(document.activeElement===el)auswahlMerken(el);});
    });}
    zeichnen(el,d,key,o.text||"");
  }
  function aktiv(d,art) { var s=d.inlineAuswahl,z=s&&bezug(d,s.key);if(!z)return false;var v=d.inlineVormerk;if(v&&v.key===s.key&&art in v.werte)return v.werte[art];return liste(z.b,z.feld).some(function(x){return x.art===art&&(s.a===s.e&&s.a?x.von<s.a:x.von<=s.a)&&x.bis>=s.e;}); }
  function setzen(d,art,sichern,geaendert,fokus) {
    // selectionchange kommt asynchron; schnelle Tastenkürzel lesen die wirkliche Auswahl.
    if(document.activeElement&&document.activeElement._d===d)auswahlMerken(document.activeElement);
    var s=d.inlineAuswahl,z=s&&bezug(d,s.key);if(!z){var el=document.querySelector('[data-blatt] .ta-ed[contenteditable]:not(.ta-titel)');if(el){el.focus();auswahlMerken(el);s=d.inlineAuswahl;z=s&&bezug(d,s.key);}}
    if(!z)return;
    var rueck=function(){fokus(z.b.id,s.key,s.a,s.e);};
    if(art==="link"||art==="fussnote"){
      var alt=liste(z.b,z.feld).find(function(x){return x.art===art&&x.von<=s.a&&x.bis>=s.e;});
      if(s.a===s.e&&alt)s=Object.assign({},s,{a:alt.von,e:alt.bis});
      if(s.a===s.e&&art==="link"){B.toast(t("zeichen.markieren"));rueck();return;}
      if(art==="fussnote"&&!alt)s=Object.assign({},s,{a:s.e});
      dialog={d:d,art:art,wert:alt?alt.wert:"",vorhanden:!!alt,fehler:null,anwenden:function(weg){
        if(weg&&(!dialog.vorhanden||!dialog.wert.trim()))return;
        var wert=dialog.wert.trim();if(!weg&&(!wert||(art==="link"&&!/^https?:\/\/[^\s\\@]+$|^\/(?!\/)[^\s\\]*$/i.test(wert)))){dialog.fehler=t(art==="link"?"zeichen.ungueltig":"zeichen.leer");P.planen();return;}
        sichern();bereichSetzen(z.b,z.feld,s.a,s.e,art,wert,weg);dialog=null;geaendert();rueck();
      },zu:function(){dialog=null;rueck();P.planen();}};P.planen();B.fokus("text-inline-wert");return;
    }
    var entfernen=aktiv(d,art);
    if(s.a===s.e){var v=d.inlineVormerk&&d.inlineVormerk.key===s.key?d.inlineVormerk:{key:s.key,werte:{}};v.werte[art]=!entfernen;d.inlineVormerk=v;rueck();P.planen();return;}
    sichern();bereichSetzen(z.b,z.feld,s.a,s.e,art,null,entfernen);geaendert();rueck();
  }
  function fenster() {if(!dialog)return null;var w=dialog;return B.fenster({k:"text-inline",titel:t(w.art==="link"?"text.link":"text.fussnote"),icon:w.art==="link"?"link-simple":"number-square-one",onSchliessen:w.zu,
    inhalt:[h("label",{class:"ta-inline-formular"},t(w.art==="link"?"zeichen.adresse":"zeichen.notiz"),h(w.art==="link"?"input":"textarea",{class:"input","data-k":"text-inline-wert",value:w.wert,maxlength:2000,onInput:function(e){w.wert=e.target.value;var weg=document.querySelector('[data-k="text-inline-entfernen"]');if(weg)weg.disabled=!w.vorhanden||!w.wert.trim();},onKeydown:function(e){if(e.key==="Enter"&&w.art==="link"){e.preventDefault();w.anwenden(false);}}})),w.fehler?B.fehler({text:w.fehler}):null],
    /* Ein Hauptknopf; „Entfernen“ steht ruhig daneben und nur, wenn es etwas zu entfernen gibt. */
    fuss:[w.vorhanden?B.knopf({text:t("zeichen.entfernen"),art:"ruhig",aus:!w.wert.trim(),k:"text-inline-entfernen",onClick:function(){w.anwenden(true);}}):null,h("button",{class:"btn btn-primary",type:"button","data-art":"haupt","data-k":"text-inline-uebernehmen",onClick:function(){w.anwenden(false);}},t("zeichen.uebernehmen"))]});}
  function teilen(b,n,feld,a,e) { var l=liste(b,feld),rechts=l.filter(function(x){return x.bis>e;}).map(function(x){return Object.assign({},x,{von:Math.max(0,x.von-e),bis:x.bis-e});});schreiben(b,feld,l.filter(function(x){return x.von<a||(x.art==="fussnote"&&x.von===x.bis&&x.von===a);}).map(function(x){return Object.assign({},x,{bis:Math.min(a,x.bis)});}));schreiben(n,"t",rechts); }
  /** Im Feld [a, e) durch `n` Zeichen mit den Formaten `l` (ab 0 gezählt) ersetzen: Was links und rechts davon steht, behält seine. */
  function ersetzen(d,key,a,e,n,l) {
    var z=bezug(d,key);if(!z)return;
    var nach=a+n-e;d.inlineNotenWeg=null;
    var neu=liste(z.b,z.feld).reduce(function(aus,x){
      if(x.von===x.bis){if(x.von<=a)aus.push(x);else if(x.von>=e)aus.push(Object.assign({},x,{von:x.von+nach,bis:x.bis+nach}));return aus;}
      // Ohne eigene Formate des Eingefügten läuft ein Format darüber hinweg wie beim Tippen.
      if(!l.length&&x.von<a&&x.bis>=e){aus.push(Object.assign({},x,{bis:x.bis+nach}));return aus;}
      if(x.von<a)aus.push(Object.assign({},x,{bis:Math.min(x.bis,a)}));
      if(x.bis>e)aus.push(Object.assign({},x,{von:Math.max(x.von,e)+nach,bis:x.bis+nach}));
      return aus;
    },[]);
    schreiben(z.b,z.feld,neu);
    l.forEach(function(x){if(x.art==="fussnote")schreiben(z.b,z.feld,liste(z.b,z.feld).concat(Object.assign({},x,{von:x.von+a,bis:x.bis+a})));else if(x.bis>x.von)bereichSetzen(z.b,z.feld,x.von+a,x.bis+a,x.art,x.wert,false);});
  }
  function verbinden(b,n,pos) {schreiben(b,"t",liste(b,"t").concat(liste(n,"t").map(function(x){return Object.assign({},x,{von:x.von+pos,bis:x.bis+pos});})));}
  function notizen(b){var l=noten(b);return l.length?h("ol",{class:"ta-fussnoten","aria-label":t("zeichen.anmerkungen")},l.map(function(x){return h("li",null,x.wert);})):null;}
  function listeEntfernen(b,praefix,index){var f=(b.daten||{}).formate;if(!f)return;var neu={},muster=new RegExp("^"+praefix+"(\\d+)(.*)$");Object.keys(f).forEach(function(k){var m=k.match(muster);if(!m)neu[k]=f[k];else if(+m[1]!==index)neu[praefix+(+m[1]>index?+m[1]-1:+m[1])+m[2]]=f[k];});b.daten.formate=neu;}
  function schrittTeilen(b,i,a,e){var f=(b.daten||{}).formate||{},l=liste(b,"s"+i),neu={};Object.keys(f).forEach(function(k){var m=k.match(/^s(\d+)$/);if(!m)neu[k]=f[k];else if(+m[1]!==i)neu["s"+(+m[1]>i?+m[1]+1:+m[1])]=f[k];});b.daten=b.daten||{};b.daten.formate=neu;schreiben(b,"s"+i,l.filter(function(x){return x.von<a||(x.art==="fussnote"&&x.von===x.bis&&x.von===a);}).map(function(x){return Object.assign({},x,{bis:Math.min(a,x.bis)});}));schreiben(b,"s"+(i+1),l.filter(function(x){return x.bis>e;}).map(function(x){return Object.assign({},x,{von:Math.max(0,x.von-e),bis:x.bis-e});}));}
  function begrenzen(b,praefix,n){var f=(b.daten||{}).formate;if(!f)return;var re=new RegExp("^"+praefix+"(\\d+)$");Object.keys(f).forEach(function(k){var m=k.match(re);if(m&&+m[1]>=n)delete f[k];});}
  function hatNotiz(b,feld){return liste(b,feld).some(function(x){return x.art==="fussnote";});}
  P.inline={fussnoten:noten,liste:liste,teile:teile,bereichSetzen:bereichSetzen,ersetzen:ersetzen,markeOrt:markeOrt,markePunkt:markePunkt,vorEingabe:vorEingabe,loeschen:loeschen,schrittTeilen:schrittTeilen,begrenzen:begrenzen,hatNotiz:hatNotiz,listeEntfernen:listeEntfernen,feld:feld,aendern:aendern,setzen:setzen,aktiv:aktiv,fenster:fenster,teilen:teilen,verbinden:verbinden,notizen:notizen,zeichnen:zeichnen};
})();
