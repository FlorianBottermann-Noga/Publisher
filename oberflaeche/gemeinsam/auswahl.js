/* Native Werte und Formulare bleiben erhalten; die sichtbare Auswahl folgt dem App-Menü. */
(function(){
 "use strict";
 var offen=null,folge=0,wiederherstellen=false;
 function kennung(el){var k=el.getAttribute("data-k");if(k)return "k:"+k;if(el.id)return "i:"+el.id;return "n:"+Array.from(document.querySelectorAll("select")).indexOf(el);}
 function finden(k){return Array.from(document.querySelectorAll("select")).find(function(el){return kennung(el)===k&&!el.disabled;});}
 function nachZeichnen(){if(!offen||wiederherstellen)return;wiederherstellen=true;P.danach(function(){wiederherstellen=false;var x=offen;if(!x||x.el.isConnected)return;var el=finden(x.kennung),index=x.fokus==null?x.knoepfe.indexOf(document.activeElement):x.fokus;if(el)zeigen(el,0,index<0?null:index);else zu(false);});}
 function zu(fokus){if(!offen)return;var x=offen;offen=null;x.el.setAttribute("aria-expanded","false");if(x.liste.hidePopover)try{x.liste.hidePopover();}catch(e){}x.liste.remove();if(fokus&&x.el.isConnected)x.el.focus({preventScroll:true});}
 function zeigen(el,richtung,fokusIndex){
  if(el.disabled)return;zu(false);
  var liste=P.h("div",{class:"pb-auswahlliste",role:"listbox",id:"pb-auswahl-"+(++folge),"aria-label":el.getAttribute("aria-label")||el.title||P.t("b.auswahl"),onClick:P.stopp,onMousedown:function(e){e.preventDefault();}});
  var knoepfe=[];
  Array.from(el.children).forEach(function(gruppe){
   if(gruppe.tagName==="OPTGROUP")liste.appendChild(P.h("span",{class:"pb-auswahlgruppe"},gruppe.label));
   (gruppe.tagName==="OPTGROUP"?Array.from(gruppe.children):[gruppe]).forEach(function(o){
    if(o.hidden)return;var k=P.h("button",{type:"button",role:"option","aria-selected":String(o.selected),disabled:o.disabled||(o.parentElement.tagName==="OPTGROUP"&&o.parentElement.disabled),onClick:function(e){e.preventDefault();e.stopPropagation();zu(true);el.value=o.value;el.dispatchEvent(new Event("input",{bubbles:true}));el.dispatchEvent(new Event("change",{bubbles:true}));}},(o.selected?P.icon("check"):P.h("i",{class:"pb-symbol","aria-hidden":"true"})),o.textContent);
    var index=knoepfe.length;k.addEventListener("focus",function(){if(offen&&offen.liste===liste)offen.fokus=index;});
    liste.appendChild(k);knoepfe.push(k);
   });
  });
  el.parentElement.appendChild(liste);offen={el:el,liste:liste,knoepfe:knoepfe,kennung:kennung(el)};el.setAttribute("aria-expanded","true");el.setAttribute("aria-controls",liste.id);
  B.verankern(liste,el,{links:true});liste.style.minWidth=Math.min(el.getBoundingClientRect().width,window.innerWidth-16)+"px";
  var aktiv=knoepfe.findIndex(function(k){return k.getAttribute("aria-selected")==="true";});if(fokusIndex!=null)aktiv=fokusIndex;if(aktiv<0)aktiv=0;if(richtung)aktiv=Math.max(0,Math.min(knoepfe.length-1,aktiv+richtung));if(knoepfe[aktiv])knoepfe[aktiv].focus({preventScroll:true});
  var wort="",timer;
  liste.addEventListener("keydown",function(e){
   var l=knoepfe.filter(function(k){return !k.disabled;}),i=l.indexOf(document.activeElement),n=i;
   if(e.key==="Escape"){e.preventDefault();e.stopPropagation();zu(true);return;}
   if(e.key==="Tab"){zu(true);return;}
   if(e.key==="ArrowDown")n=(i+1)%l.length;else if(e.key==="ArrowUp")n=(i-1+l.length)%l.length;else if(e.key==="Home")n=0;else if(e.key==="End")n=l.length-1;
   else if(e.key.length===1&&!e.ctrlKey&&!e.metaKey&&e.key!==" "){clearTimeout(timer);wort+=e.key.toLocaleLowerCase();timer=setTimeout(function(){wort="";},700);n=l.findIndex(function(k){return k.textContent.trim().toLocaleLowerCase().startsWith(wort);});}else return;
   e.preventDefault();e.stopPropagation();if(l[n]){l[n].focus({preventScroll:true});l[n].scrollIntoView({block:"nearest"});}
  });
 }
 P.auswahlEinrichten=function(el){
  nachZeichnen();
  if(el.multiple||el.size>1||!HTMLElement.prototype.showPopover)return;
  el.setAttribute("aria-haspopup","listbox");el.setAttribute("aria-expanded","false");
  el.addEventListener("mousedown",function(e){if(e.button!==0)return;e.preventDefault();});
  el.addEventListener("click",function(e){e.preventDefault();if(offen&&offen.el===el)zu(true);else zeigen(el,0);});
  el.addEventListener("keydown",function(e){if(["ArrowDown","ArrowUp"," ","Enter","F4"].indexOf(e.key)>=0){e.preventDefault();zeigen(el,0);}});
 };
 document.addEventListener("pointerdown",function(e){if(offen&&!offen.liste.contains(e.target)&&e.target!==offen.el)zu(false);},true);
 // Asynchrone Aktualisierungen dürfen keine verwaiste Auswahl im Top-Layer lassen.
 new MutationObserver(function(){if(offen&&!offen.el.isConnected){var el=finden(offen.kennung);if(el)zeigen(el,0);else zu(false);}}).observe(document.documentElement,{childList:true,subtree:true});
})();
