/* Ordner der Bibliothek: über Kennungen verbunden, mit Farbe, eigenem Bild und Elternordner.
 * Ziehen und die Tastaturaktion nutzen denselben Befehl. Das Ordnerbild ist die Datei des
 * Betreibers (bis 1 MB), die der Server ohne Metadaten ablegt; verkleinert und zugeschnitten
 * zeigt sie nur CSS (object-fit). Eine gewählte Datei zeigt das Fenster bis zur Prüfung durch den
 * Server nur mit ihrem Namen, nie als Bild. */
(function(){
 "use strict";
 var h=P.h,t=P.t,dialog=null,gezogen=null;
 P.texte("ord",{
  de:{einstellungen:"Ordnereinstellungen",farbe:"Ordnerfarbe",bild:"Eigenes Ordnerbild",bildWeg:"Ordnerbild entfernen",speichern:"Speichern",entfernen:"Ordner entfernen",entfernenFrage:"Ordner „{n}“ entfernen?",entfernenText:"Der Ordner wird entfernt. Seine Dateien und Unterordner bleiben erhalten und werden eine Ebene nach oben verschoben.",wurzel:"Alle Dateien",fehlerBild:"Wähle ein Bild bis 1 MB.",ziel:"Übergeordneter Ordner",filter:"Filter"},
  en:{einstellungen:"Folder settings",farbe:"Folder colour",bild:"Custom folder image",bildWeg:"Remove folder image",speichern:"Save",entfernen:"Remove folder",entfernenFrage:"Remove folder “{n}”?",entfernenText:"The folder will be removed. Its files and subfolders are kept and moved up one level.",wurzel:"All files",fehlerBild:"Choose an image up to 1 MB.",ziel:"Parent folder",filter:"Filters"},
  fr:{einstellungen:"Réglages du dossier",farbe:"Couleur du dossier",bild:"Image du dossier",bildWeg:"Retirer l’image",speichern:"Enregistrer",entfernen:"Retirer le dossier",entfernenFrage:"Retirer le dossier « {n} » ?",entfernenText:"Le dossier sera retiré. Ses fichiers et sous-dossiers seront conservés et déplacés au niveau supérieur.",wurzel:"Tous les fichiers",fehlerBild:"Choisis une image de 1 Mo maximum.",ziel:"Dossier parent",filter:"Filtres"},
  es:{einstellungen:"Ajustes de carpeta",farbe:"Color de carpeta",bild:"Imagen de carpeta",bildWeg:"Quitar imagen",speichern:"Guardar",entfernen:"Quitar carpeta",entfernenFrage:"¿Quitar la carpeta «{n}»?",entfernenText:"Se quitará la carpeta. Sus archivos y subcarpetas se conservan y se mueven un nivel arriba.",wurzel:"Todos los archivos",fehlerBild:"Elige una imagen de hasta 1 MB.",ziel:"Carpeta superior",filter:"Filtros"}
 });
 function liste(){var e=B.daten("bib-ordner","bibliothek_ordner");return e.status==="ok"?(e.wert||[]).filter(function(x){return x&&typeof x==="object";}):[];}
 function meta(o){if(o&&typeof o==="object")o=o.id||o.name;var l=liste();return l.find(function(x){return x.id===o;})||l.find(function(x){return x.name===o;})||{name:o,id:null,farbe:"#007783",eltern:null};}
 function neu(){if(P.bibliothek&&P.bibliothek.neuLaden)P.bibliothek.neuLaden();else B.neuLaden("bib-ordner");P.planen();}
 function befehl(name,a){return Verbindung.befehl(name,a).then(function(x){neu();return x;},function(f){B.fehlerToast(f);throw f;});}
 function zyklus(id,ziel){var gesehen={};while(ziel&&!gesehen[ziel]){if(ziel===id)return true;gesehen[ziel]=true;ziel=meta(ziel).eltern;}return false;}
 function bewegen(o,ziel){if(!o.id||zyklus(o.id,ziel))return Promise.resolve(false);return befehl("bibliothek_ordner_verschieben",{id:o.id,eltern:ziel||null});}
 function attribute(o){
  o=meta(o);return {draggable:o.id?"true":null,"data-ordner":o.id,
   onDragstart:function(e){if(e.target.closest("button")){e.preventDefault();return;}gezogen=o.id;e.dataTransfer.setData("application/x-publisher-ordner",o.id);e.dataTransfer.effectAllowed="move";e.stopPropagation();},
   onDragend:function(){gezogen=null;},
   onDragover:function(e){var quelle=gezogen&&meta(gezogen);if(quelle&&zyklus(quelle.id,o.id)){e.dataTransfer.dropEffect="none";return;}if(Array.from(e.dataTransfer.types).indexOf("application/x-publisher-ordner")<0||!o.id)return;e.preventDefault();e.stopPropagation();e.dataTransfer.dropEffect="move";e.currentTarget.setAttribute("data-drop","1");},
   onDragleave:function(e){if(!e.currentTarget.contains(e.relatedTarget))e.currentTarget.removeAttribute("data-drop");},
   onDrop:function(e){var id=e.dataTransfer.getData("application/x-publisher-ordner");if(!id)return;e.preventDefault();e.stopPropagation();e.currentTarget.removeAttribute("data-drop");bewegen(meta(id),o.id).catch(function(){});}
  };
 }
 function symbol(o){o=meta(o);return o.bild?h("img",{class:"bib-ordner-bild",src:o.bild,alt:"",loading:"lazy"}):h("span",{class:"bib-ordner-symbol",style:{color:P.farbe(o.farbe)}},P.icon("folder-simple"));}
 function oeffnen(o){o=meta(o);B.schliessen();dialog={o:o,name:o.name,farbe:o.farbe||"#007783",bild:undefined,eltern:o.eltern||"",fehler:null,loeschen:false,laeuft:false};P.planen();B.fokus("ord-name");}
 /** Das Menü „⋯“ eines Ordners, wie das einer Datei (B.zeilenMenue). */
 function knopf(o){o=meta(o);if(!o.id)return null;
  return B.zeilenMenue({id:"bib:ord:"+o.id,k:"ord-menue-"+o.id,name:t("b.mehr")+": "+o.name,eintraege:[
   {icon:"folder-open",text:t("bib.oeffnen"),k:"ord-oeffnen-"+o.id,onClick:function(){P.navigiere("bibliothek","ordner",o.id);}},
   {icon:"sliders-horizontal",text:t("ord.einstellungen")+" …",k:"ord-einstellungen-"+o.id,onClick:function(){oeffnen(o);}},
   "-",
   {icon:"folder-minus",text:t("ord.entfernen"),k:"ord-entfernen-"+o.id,onClick:function(){oeffnen(o);dialog.loeschen=true;P.planen();}}
  ]});
 }
 function zu(){dialog=null;P.planen();}
 function fenster(){if(!dialog)return null;var d=dialog,o=d.o;
  // Entfernen: die eine Rückfrage (B.rueckfrage). Die Dateien bleiben, nur der Ordner geht.
  if(d.loeschen)return B.rueckfrage({k:"ord-fenster",titel:t("ord.entfernenFrage",{n:o.name}),text:t("ord.entfernenText"),icon:"folder-minus",knopf:t("ord.entfernen"),laeuft:!!d.laeuft,onSchliessen:zu,
   onJa:function(){d.laeuft=true;P.planen();befehl("bibliothek_ordner_loeschen",{id:o.id}).then(function(){zu();P.navigiere("bibliothek");},function(){d.laeuft=false;P.planen();});}});
  function speichern(){if(d.laeuft||!d.name.trim())return;d.laeuft=true;P.planen();var a={id:o.id,name:d.name,farbe:d.farbe};if(d.bild!==undefined)a.bild=d.bild;
   befehl("bibliothek_ordner_aendern",a).then(function(){return d.eltern!==(o.eltern||"")?bewegen(o,d.eltern):null;}).then(function(){zu();var weg=P.zustand.weg;if(weg&&weg.name==="bibliothek"&&weg.teile[0]==="ordner"&&(weg.teile[1]===o.name||weg.teile[1]===o.id))P.navigiere("bibliothek","ordner",o.id);},function(){d.laeuft=false;P.planen();});
  }
  return B.fenster({k:"ord-fenster",titel:t("ord.einstellungen"),icon:"folder-simple",breite:"540px",onSchliessen:zu,inhalt:[
   h("label",{class:"pb-feld"},t("bib.ordnerName"),h("input",{class:"input",value:d.name,"data-k":"ord-name",maxlength:120,onInput:function(e){d.name=e.target.value;}})),
   h("label",{class:"pb-feld"},t("ord.farbe"),h("input",{type:"color",value:d.farbe,"data-k":"ord-farbe",onInput:function(e){d.farbe=e.target.value;}})),
   h("label",{class:"pb-feld"},t("ord.ziel"),h("select",{class:"input","data-k":"ord-eltern",onChange:function(e){d.eltern=e.target.value;}},h("option",{value:"",selected:!d.eltern},t("ord.wurzel")),liste().filter(function(x){return !zyklus(o.id,x.id);}).map(function(x){return h("option",{value:x.id,selected:x.id===d.eltern},x.name);}))),
   h("label",{class:"pb-feld"},t("ord.bild"),h("input",{type:"file",accept:"image/png,image/jpeg,image/webp,image/gif","data-k":"ord-bild",onChange:function(e){var f=e.target.files[0];if(!f)return;if(f.size>1024*1024){B.fehlerToast(t("ord.fehlerBild"));return;}var r=new FileReader();r.onload=function(){d.bild=String(r.result).split(",")[1];d.dateiname=f.name;P.planen();};r.readAsDataURL(f);}})),
   d.bild?h("p",{"data-k":"ord-bild-datei"},P.icon("image")," ",d.dateiname):o.bild&&d.bild!==null?h("img",{src:o.bild,class:"bib-ordner-bild",alt:""}):null,
   (o.bild||d.bild)?B.knopf({text:t("ord.bildWeg"),icon:"image-broken",klasse:"pb-warnung-sanft",onClick:function(){d.bild=null;P.planen();}}):null
  ],fuss:[B.knopf({text:t("ord.speichern"),icon:"check",klasse:"pb-erfolg-sanft",aus:d.laeuft,k:"ord-uebernehmen",onClick:speichern})]});
 }
 function pfad(id){var l=[],gesehen={};while(id&&!gesehen[id]){gesehen[id]=true;var o=meta(id);if(!o.id)break;l.unshift(o);id=o.eltern;}return l;}
 P.bibOrdner={liste:liste,meta:meta,symbol:symbol,attribute:attribute,knopf:knopf,fenster:fenster,pfad:pfad,enthaelt:function(id,kind){return pfad(kind).some(function(x){return x.id===id;});},bewegen:bewegen};
})();
