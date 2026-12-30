const logos={"google.com":[["#4285F4","M23 12 L23 10 H12 V14.5 H18.3 Q18 16.6 16 18 L19.7 20.8 Q23.4 17.6 23 12"],["#34A853","M19.7 20.8 Q16.8 23.4 12 23.4 Q4.6 23.4 1.8 17 L5.6 14 Q7.2 19 12 19 Q14.5 19 16 18 Z"],["#FBBC05","M1.8 17 Q-.6 12 1.8 7 L5.6 10 Q5 12 5.6 14 Z"],["#EA4335","M1.8 7 Q4.8 .6 12 .6 Q16.7 .6 20 3.7 L16.7 7 Q14.8 5 12 5 Q7.2 5 5.6 10 Z"]],"youtube.com":[["#FF243C","M0 12 Q0 5 3 4.6 Q12 3.6 21 4.6 Q24 5 24 12 Q24 19 21 19.4 Q12 20.4 3 19.4 Q0 19 0 12"],["White","M10 8 L16 12 L10 16 Z"]],"github.com":[["White","M9 23.5 A11.8 11.8 0 1 1 15 23.5 L15 20 Q15 18 14 17 Q21 16.5 19.5 10 Q19.2 9 18 8 Q18.5 6.8 18 5 Q16.4 5 14.6 6.3 Q12 5.6 9.4 6.3 Q7.3 5 6 5 Q5.5 6.5 6 8 Q3 10.5 5 14.5 Q6 16.6 10 17 L9.3 18.6 Q7 19.6 6 18 Q4 16 3.4 17 Q5 17.6 5.5 19 Q6.5 21 9 20.4 Z"]],"discord.com":[["#7985FF","M.5 17 Q.8 9 5 5 Q7 4 9 4 L10 6 H14 L15 4 Q18 4.4 20 5.5 Q23.6 11 23.6 17 Q21 19.4 17 20 L15.6 18 L18 16.7 Q12 19 6 16.7 L8.4 18 L7 20 Q3.4 19.4 .5 17 Z M6.4 12.5 A2 2.3 0 1 0 10.4 12.5 A2 2.3 0 1 0 6.4 12.5 M13.6 12.5 A2 2.3 0 1 0 17.6 12.5 A2 2.3 0 1 0 13.6 12.5"]],"mail.google.com":[["#5091FA","M1 7 L5 9 V20 H2 Q1 20 1 19 Z"],["#40BD7C","M23 7 L19 9 V20 H22 Q23 20 23 19 Z"],["#FF5753","M1 9 V6 Q1 3 4 4.7 L12 11 L20 4.7 L23 9 L12 16 Z"],["#FFD15C","M19 5.4 L20 4.7 Q23 3 23 6 V9 L19 12 Z"]]},curves=[["pencil",295,218,230,249,247,338,219,398,1,9,1],["pencil",305,217,235,278,267,370,222,438,1,12,1.4],["hairShade",281,265,244,329,291,406,246,495,9,16,1.26],["pencil",281,335,267,394,281,461,237,503,1,12,1.4],["pencil",384,198,441,235,424,277,465,251,1,9,0.2],["pencil",413,271,441,300,424,368,461,399,1,11,0.7],["pearl",1370,186,1516,227,1453,13,1612,-12,3,18,0.1],["glow",1426,209,1511,185,1550,28,1704,64,5,31,0.3],["lilac",1445,212,1548,191,1553,58,1708,48,10,38,0.5],["pearl",1440,209,1555,140,1614,212,1701,103,4,27,0.95],["glow",1217,215,1152,229,1116,312,1083,280,2,12,1.2],["pearl",1180,273,1119,350,1094,420,1039,392,3,16,1.4],["lilac",1512,334,1589,420,1692,279,1700,237,14,33,0.3],["pearl",1493,342,1551,436,1675,307,1698,303,4,26,0.61],["copper",1477,342,1511,435,1619,441,1710,394,4,32,0.82],["violet",1287,333,1370,469,1512,549,1719,430,15,45,1.03],["lilac",1305,366,1431,512,1539,530,1706,441,8,42,1.18],["pearl",1375,403,1484,488,1629,555,1705,442,3,36,1.58],["copper",1455,346,1502,506,1597,540,1711,521,3.6,38,1.42],["violet",1330,429,1423,652,1613,524,1703,581,12,28,0.45],["lilac",1297,637,1376,540,1488,683,1654,500,9,32,1.66],["pearl",1332,614,1446,563,1528,694,1669,491,3,37,1.91],["violet",1276,634,1422,574,1490,848,1703,702,14,35,2.05],["lilac",1270,634,1451,583,1483,871,1707,683,3,32,2.2]];

'use strict';
const __listeners=[];
window.__vesperRecv=data=>{for(const fn of __listeners)fn({data})};
const api={
 postMessage:msg=>{fetch('https://vesper.internal/ipc',{method:'POST',body:JSON.stringify(msg)}).catch(()=>{})},
 addEventListener:(_,fn)=>__listeners.push(fn)
};
const $=s=>document.querySelector(s),$$=s=>[...document.querySelectorAll(s)];
const send=(action,value,id,extra={})=>api.postMessage({action,value,id,...extra});
const logo='<svg viewBox="12 43 234 175" fill="currentColor"><path d="M12,43 L66,43 L132,169 L106,218 Z M116,218 L202,43 L246,43 L157,218 Z M90,43 L165,43 L131,109 Z"/></svg>';
const esc=s=>String(s??'').replace(/[&<>"]/g,x=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[x]));
const glyph=n=>`<i aria-hidden="true">&#x${n};</i>`;
const engines=['Google','DuckDuckGo','Bing'],walls=['Mist','Ember','Paper','Veil','Custom'];
const wallFiles=['mist.png','ember.jpg','paper.jpg','veil.jpg'];
const addr=$('#address'),query=$('#query'),body=document.body,strip=$('#strip'),sky=$('#sky');
const isPopup=location.search.includes('popup=1');
if(isPopup)body.classList.add('popup-mode');
let state={},prefs={},panel='',category=0,menuId=0,library={},customStamp=0,quickKey='',ready=false,frameId=0,paused=true,lastTime=0,time=0;
let vault={unlocked:false,denied:false,count:0,items:[]},vaultFilter='',vaultEditing=null,vaultShown=new Set();
const icons=new Map(),drafts=new Map();
const brand=host=>{
 const parts=logos[host.replace(/^www\./,'')];
 if(!Array.isArray(parts))return glyph('e774');
 return '<svg viewBox="0 0 24 24">'+parts.map(([c,d])=>`<path fill="${prefs.theme>=2?(host.includes('youtube')&&c=='White'?'var(--bg)':'currentColor'):c}" fill-rule="evenodd" d="${d}"/>`).join('')+'</svg>'
};
const wall=i=>i===4?(prefs.custom?`https://vesper.internal/local/custom.${prefs.custom}?v=${customStamp}`:''):`https://vesper.internal/builtin/${wallFiles[i]||'mist.png'}`;
const action=k=>$('[data-act="'+k+'"]');
$$('.brand').forEach(x=>x.innerHTML=logo);
const svgPaths={
 back:'<path d="M15 18l-6-6 6-6"/>',
 forward:'<path d="M9 18l6-6-6-6"/>',
 reload:'<path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/>',
 stop:'<path d="M18 6L6 18M6 6l12 12"/>',
 home:'<path d="M3 10.5L12 3l9 7.5"/><path d="M5.5 9.5V20h13V9.5"/>',
 bookmark:'<path d="M12 3.5l2.7 5.5 6.1.9-4.4 4.3 1 6-5.4-2.9-5.4 2.9 1-6-4.4-4.3 6.1-.9z"/>',
 shield:'<path d="M12 3l7 3v5c0 4.5-3 8.2-7 10-4-1.8-7-5.5-7-10V6l7-3z"/><path d="M9.5 12l1.8 1.8 3.5-3.6"/>',
 downloads:'<path d="M12 4v11"/><path d="M7.5 11.5L12 16l4.5-4.5"/><path d="M5 20h14"/>',
 favorites:'<path d="M6 4h12a1 1 0 0 1 1 1v15l-7-4-7 4V5a1 1 0 0 1 1-1z"/>',
 history:'<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/>',
 menu:'<path d="M4 7h16M4 12h16M4 17h16"/>',
 add:'<path d="M12 5v14M5 12h14"/>',
 reopen:'<path d="M9 14L4 9l5-5"/><path d="M20 20v-7a4 4 0 0 0-4-4H4"/>',
 full:'<path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3"/>',
 notes:'<path d="M5 4h14v16H5z"/><path d="M9 9h6M9 13h6M9 17h4"/>',
 palette:'<circle cx="12" cy="12" r="8"/><circle cx="9.5" cy="9.5" r="1"/><circle cx="14.5" cy="9.5" r="1"/><circle cx="9.5" cy="14.5" r="1"/>',
 key:'<circle cx="8" cy="15" r="4"/><path d="M10.85 12.15L19 4m-3 3l2 2m-4.5-0.5l2 2"/>',
 spark:'<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>',
 tabs:'<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18M9 5v5"/>',
 kbd:'<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10h.01M11 10h.01M15 10h.01M8 14h8"/>',
 settings:'<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
 quit:'<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="M16 17l5-5-5-5"/><path d="M21 12H9"/>'
};
const svgIcon=k=>`<svg viewBox="0 0 24 24" aria-hidden="true">${svgPaths[k]||''}</svg>`;
const fluentMap={back:'&#xe72b;',forward:'&#xe72a;',reload:'&#xe72c;',stop:'&#xe711;',home:'&#xe80f;',shield:'&#xe83d;',downloads:'&#xe896;',favorites:'&#xe728;',history:'&#xe81c;',menu:'&#xe700;',add:'&#xe710;'};
function applyIcons(loading,saved){
 const pack=prefs.icon_pack??1;
 body.dataset.icons=pack;
 const setBtn=(act,key)=>{const el=action(act);if(el)el.innerHTML=pack===0?fluentMap[key]:svgIcon(key)};
 for(const k of ['back','forward','home','shield','downloads','favorites','history','menu','add'])setBtn(k,k);
 setBtn('reload',loading?'stop':'reload');
 const star=action('bookmark');
 if(star)star.innerHTML=pack===0?(saved?'&#xe735;':'&#xe734;'):svgIcon('bookmark');
}
function theme(){
 body.dataset.theme=prefs.theme;body.dataset.wall=prefs.wallpaper;body.dataset.pos=prefs.search_pos??2;body.dataset.clockPos=prefs.clock_pos??2;body.dataset.icons=prefs.icon_pack??1;
 body.classList.toggle('off',!prefs.transitions||!prefs.motion);
 body.style.setProperty('--accent',prefs.accent);
 let [r,g,b]=prefs.accent.slice(1).match(/../g).map(v=>parseInt(v,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);
 body.style.setProperty('--ink',.2126*r+.7152*g+.0722*b>.18?'#141620':'#fff');
}
function fit(){
 strip.classList.toggle('narrow',strip.clientWidth/Math.max(1,strip.childElementCount)<85);
 $('#strip .active')?.scrollIntoView({block:'nearest',inline:'nearest'});
}
function drawTabs(){
 if(!state.tabs)return;
 const alive=new Set(state.tabs.map(t=>t.id));
 for(let [id] of drafts)if(!alive.has(id))drafts.delete(id);
 for(let [id] of icons)if(!alive.has(id))icons.delete(id);
 for(const el of [...strip.children])if(!alive.has(+el.dataset.id))el.remove();
 for(let i=0;i<state.tabs.length;i++){
   const t=state.tabs[i];
   let x=$('#t'+t.id);
   if(!x){
     x=document.createElement('div');x.id='t'+t.id;x.className='tab';x.dataset.id=t.id;x.role='tab';x.draggable=true;
     x.ondragstart=e=>{e.dataTransfer.setData('text/plain',String(t.id));e.dataTransfer.effectAllowed='move'};
     x.ondragover=e=>{e.preventDefault();x.classList.add('drag-over')};
     x.ondragleave=()=>x.classList.remove('drag-over');
     x.ondrop=e=>{e.preventDefault();x.classList.remove('drag-over');const srcId=+e.dataTransfer.getData('text/plain');const to=[...strip.children].indexOf(x);if(srcId&&to>=0)send('reorder','',srcId,{to})};
   }
   if(strip.children[i]!==x)strip.insertBefore(x,strip.children[i]||null);
   x.classList.toggle('active',t.id===state.id);x.setAttribute('aria-selected',t.id===state.id);
   x.classList.toggle('pinned',!!t.pinned);x.classList.toggle('discarded',!!t.discarded&&prefs.rings!==false);
   x.title=t.title+(t.discarded?' · Memory saved':'');
   const rawIc=icons.get(t.id);
   const icSrc=rawIc?(rawIc.startsWith('http')||rawIc.startsWith('data:')?rawIc:`data:image/png;base64,${rawIc}`):'';
   const icon=t.failed?glyph('e7ba'):t.loading?'<i class="spin">&#xe895;</i>':t.asleep?glyph('e708'):t.title==='New tab'?logo:icSrc?`<img alt="" src="${esc(icSrc)}">`:glyph('e774');
   const aud=(t.audio||t.mute)&&!t.pinned?`<button class="tab-audio${t.mute?' muted':''}" data-mute="${t.id}" title="${t.mute?'Unmute tab':'Mute tab'}">${t.mute?'&#xe74f;':'&#xe767;'}</button>`:'';
   let html=icon+`<span>${esc(t.title)}</span>`+aud+(t.pinned?'':`<button title="Close tab">&#xe711;</button>`);
   if(x.html!==html){x.innerHTML=html;x.html=html}
 }
 fit()
}
function drawBmBar(){
 const bar=$('#bmbar');
 if(!bar)return;
 const on=!!prefs.bookmarks_bar;
 body.classList.toggle('bm-on',on);
 bar.hidden=!on;
 if(!on)return;
 const list=state.bookmarks||[];
 bar.innerHTML=list.length?list.map((l,i)=>`<button data-bm="${i}" title="${esc(l.url)}"><i>&#xe728;</i><span>${esc(l.title||hostOf(l.url))}</span></button>`).join(''):`<span style="font-size:12px;color:var(--muted);padding:0 6px">Press Ctrl+D to add bookmarks to this bar.</span>`;
 bar.querySelectorAll('[data-bm]').forEach(b=>{
   b.onclick=()=>{const l=list[+b.dataset.bm];if(l)send('go',l.url)};
   b.onmousedown=e=>{if(e.button===1){e.preventDefault();const l=list[+b.dataset.bm];if(l)send('new',l.url)}};
 });
}
function render(s){
 const old=state;state=s;prefs=s.prefs;theme();
 const active=s.tabs.find(t=>t.id===s.id);
 if(!active)return;
 const home=!s.url;
 body.classList.toggle('full',s.full);body.classList.toggle('finding',!!s.find);
 $('#findbar').hidden=!s.find;
 drawBmBar();
 $('#incog').hidden=!s.incognito;
 action('downloads')?.classList.toggle('dl-active',!!s.downloading);
 $('#start').hidden=!home;$('#error').hidden=!active.failed||home;
 if(old.id!==s.id||document.activeElement!==addr||old.url!==s.url){addr.value=s.url;addr.scrollLeft=0}
 const badge=$('#pill i');
 if(badge){
   if(!s.url){badge.innerHTML='&#xe721;';badge.className='';badge.title=''}
   else{
     try{
       const u=new URL(s.url);
       if(u.protocol==='https:'){
         badge.innerHTML='&#xe72e;';
         badge.className=u.port?'sec-warn':'sec-ok';
         badge.title=(u.port?'HTTPS on custom port · ':'Secure connection (HTTPS) · ')+u.host;
       }else{
         badge.innerHTML='&#xe7ba;';badge.className='sec-warn';
         badge.title='Not secure (HTTP) · '+u.host;
       }
     }catch{badge.innerHTML='&#xe721;';badge.className='';badge.title=''}
   }
 }
 if(old.id!==s.id||old.url!==s.url){
    if(home){query.value=drafts.get(s.id)||'';animate($('#hero'))}
    else{drafts.delete(s.id);query.value=''}
 }
 action('back').disabled=!s.back;action('forward').disabled=!s.forward;
 action('max').innerHTML=s.max?'&#xe923;':'&#xe922;';
 const star=action('bookmark');star.disabled=home;star.classList.toggle('saved',s.saved);
 applyIcons(active.loading,s.saved);
 drawTabs();
 const key=JSON.stringify([prefs.theme,prefs.engine,s.shortcuts]);
 if(key!==quickKey){
    quickKey=key;$('#engine').innerHTML=(prefs.engine?glyph('e721'):brand('google.com'))+glyph('e70d');
    $('#engine').title=engines[prefs.engine]+' · Choose search engine';
    query.placeholder='Search with '+engines[prefs.engine]+' or enter a web address';
    $('#quick').style.setProperty('--links',s.shortcuts.length+1);
    $('#quick').innerHTML=[...s.shortcuts,null].map((l,i)=>`<button data-link="${i}" title="${esc(l?.url||'Manage shortcuts')}"><div class="tile">${l?brand(new URL(l.url).hostname):glyph('e710')}</div><span>${esc(l?.title||(i<6?'Add':'Edit'))}</span></button>`).join('');
 }
 $('#clock').hidden=!prefs.clock;$('#pause').title=prefs.motion?'Pause animations':'Resume animations';$('#pause').innerHTML=prefs.motion?'&#xe769;':'&#xe768;';
 if(panel==='settings'&&category===0&&old.prefs?.custom!==prefs.custom)page();
 scene()
}
function animate(el){if(prefs.motion&&prefs.transitions)el.animate([{opacity:.35,translate:'0 6px'},{opacity:1,translate:'0 0'}],{duration:175,easing:'ease-out'})}
function clock(){
 let d=new Date();$('#clock div').textContent=d.toTimeString().slice(0,5);$('#clock span').textContent=d.toLocaleDateString('en-US',{weekday:'long',month:'long',day:'numeric'})
}
clock();setInterval(clock,15000);
const canvas=$('#motion'),g=canvas.getContext('2d'),flakes=Array.from({length:86},()=>[Math.random(),Math.random(),Math.random()]);
const points=Array.from({length:160},()=>[Math.random()*Math.PI*2,Math.random()-.5,Math.random(),Math.random()]);
const wrapMod=(n,size)=>((n%size)+size)%size;
function atmosphere(w,h,kind){
 g.save();
 const count=kind===1?160:kind===2?34:56;
 if(kind===3){
  for(let i=0;i<6;i++){
   const cx=w*(.5+.55*Math.sin(time*.12+i*2.1));
   const cy=h*(.3+.11*i+.05*Math.cos(time*.24+i));
   g.save();g.translate(cx,cy);g.scale(w*.55,h*.22);
   const fog=g.createRadialGradient(0,0,0,0,0,1);
   fog.addColorStop(0,'#f6faff88');fog.addColorStop(1,'#f6faff00');
   g.fillStyle=fog;g.fillRect(-1,-1,2,2);g.restore()
  }
  g.strokeStyle='#333b48';g.lineWidth=1.3;g.lineCap='round';
  for(let i=0;i<7;i++){
   const bx=wrapMod(time*19-i*21+w*.33,w*.63+140)-60;
   const by=h*(.29+.015*Math.sin(time+i))+(i%2?1:-1)*i*6;
   const wing=4*Math.sin(time*5+i*2);
   g.globalAlpha=.63*(1-i*.07)*Math.max(0,Math.min(1,(w*.52-bx)/90));
   g.beginPath();g.moveTo(bx-7,by-wing);g.quadraticCurveTo(bx-2,by-3,bx,by);g.quadraticCurveTo(bx+2,by-3,bx+7,by-wing);g.stroke()
  }
 }
 for(let i=0;i<count;i++){
  const [a,b,c,f]=points[i],speed=12+f*32;
  const px=wrapMod(w*c+Math.sin(a+time*.72)*14+time*(kind===2?14:6),w);
  const py=wrapMod(h*(b+.5)+time*speed*(kind===1?1:.44),h);
  const opacity=Math.max(0,Math.min(1,(h-py)/70,py/65,(w*.88-px)/100));
  if(!opacity)continue;
  g.save();g.translate(px,py);g.globalAlpha=opacity*(.32+.5*f);
  if(kind===2){
   g.rotate(time*.8+a);g.scale(.45+f,.4+.55*Math.sin(time+a));
   g.fillStyle=i%3?'#606675':'#b77784';
   g.beginPath();g.moveTo(-6,0);g.bezierCurveTo(-1,-5,5,-4,7,0);g.quadraticCurveTo(0,6,-6,0);g.fill()
  }else{
   g.fillStyle=kind===1&&i%6===0?'#ff9473':'white';
   if(kind===1&&i%6===0){g.shadowBlur=9;g.shadowColor='#ff3b12'}
   g.beginPath();g.arc(0,0,.45+f*f*2.3,0,7);g.fill()
  }
  g.restore()
 }
 g.restore()
}
function scene(){
 cancelAnimationFrame(frameId);
 const visible=!state.url&&!state.min;
 if(!visible){if(sky.hasAttribute('src'))sky.removeAttribute('src');if(canvas.width>1){canvas.width=1;canvas.height=1}return}
 let src=wall(prefs.wallpaper);
 if(!src){
   if(sky.hasAttribute('src'))sky.removeAttribute('src');
   sky.style.visibility='hidden';
 }else{
   if(sky.getAttribute('src')!==src){sky.src=src;return}
   if(!sky.naturalWidth)return;
   sky.style.visibility='visible';
 }
 const w=sky.clientWidth||$('#scene').clientWidth,h=sky.clientHeight||$('#scene').clientHeight;
 if(!w||!h)return;
 if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h}
 g.clearRect(0,0,w,h);
 paused=!!panel||!prefs.motion;
 const gif=prefs.wallpaper===4&&prefs.custom==='gif';
 if(gif&&(paused||!prefs.character)){
    const scale=Math.max(w/sky.naturalWidth,h/sky.naturalHeight);
    const width=scale*sky.naturalWidth,height=scale*sky.naturalHeight;
    g.drawImage(sky,(w-width)/2,(h-height)/2,width,height);
    sky.style.visibility='hidden'
 }
 if(!paused&&(prefs.weather||prefs.character&&prefs.wallpaper===0)){lastTime=performance.now();frameId=requestAnimationFrame(frame)}
}
sky.onload=scene;
function frame(t){
 frameId=requestAnimationFrame(frame);
 if(t-lastTime<32)return;
 time+=Math.min(80,t-lastTime)/1000;lastTime=t;
 const w=canvas.width,h=canvas.height,mist=prefs.wallpaper===0;
 if(prefs.wallpaper===4&&prefs.custom==='gif'&&!prefs.character){if(!prefs.weather)return;g.drawImage(sky,0,0,w,h)}
 else g.clearRect(0,0,w,h);
 if(prefs.wallpaper>=1&&prefs.wallpaper<=3){if(prefs.weather)atmosphere(w,h,prefs.wallpaper);return}
 if(prefs.character&&mist&&sky.naturalWidth){
    let width=sky.naturalWidth,height=sky.naturalHeight,scale=Math.max(w/width,h/height);
    g.save();g.translate((w-width*scale)*.2,(h-height*scale)*.16);g.scale(scale,scale);
    const colors={pencil:'#151518c7',hairShade:'#74757b80'};
    for(let [color,x,y,x1,y1,x2,y2,x3,y3,b,s,p] of curves){
        if(x>=700)continue;
        let wind=s*(Math.sin(time*1.4+p)+.23*Math.sin(time*3.1+p));
        g.beginPath();g.moveTo(x,y);
        g.bezierCurveTo(x1,y1,x2+wind,y2,x3+wind,y3);
        g.bezierCurveTo(x2+wind,y2+b,x1,y1+b,x,y);
        g.fillStyle=colors[color]||'#151518c7';g.fill()
    }
    let u=Math.max(0,1-Math.abs((time%5.3)-3.5)/.135);
    g.save();g.translate(293,170);g.rotate(-.49);g.scale(1,.5);let halo=g.createRadialGradient(0,0,0,0,0,98);
    halo.addColorStop(0,'#eef6ff44');halo.addColorStop(1,'#eef6ff00');g.globalAlpha=.55+.25*Math.sin(time*1.3);g.fillStyle=halo;g.fillRect(-100,-100,200,200);g.restore();
    for(let i=0;i<5;i++){let x=55+i*34,y=719+Math.sin(i*.68)*50,wind=10*Math.sin(time*1.4-i*.3);
      g.beginPath();g.moveTo(x+96,622+i*9);g.bezierCurveTo(x+55,669+i*6,x+46,y+wind-10,x-8,y+wind);g.bezierCurveTo(x+3,y+wind+2,x+44,y-6,x+69,y-38);g.strokeStyle='#111214c0';g.lineWidth=1;g.stroke()}
    if(u>0){
     g.globalAlpha=Math.min(1,u*4);g.beginPath();
     g.moveTo(329,330);g.bezierCurveTo(337,319,351,320,363,325);g.lineTo(355,328+27*u);g.quadraticCurveTo(346,321+41*u,331,335+20*u);
     g.fillStyle='#74767b';g.fill();g.beginPath();
     g.moveTo(329,335+15*u);g.bezierCurveTo(341,323+35*u,352,323+31*u,361,329+17*u);
     g.lineWidth=2.75;g.strokeStyle='#17101d';g.stroke()
    }
    g.restore()
 }
 if(prefs.weather){
    g.save();g.fillStyle=prefs.theme>=2?'#4a5568':'white';
    for(const [a,b,c] of flakes){
      g.beginPath();g.globalAlpha=mist?.14+c*.4:.12+.14*Math.sin(c*200+time);
      g.arc(a*w+(mist?Math.sin(time*.55+b*88)*14:0),mist?(b*h+time*(18+c*24))%h:b*h,.55+c*1.15,0,7);g.fill()
    }
    g.restore()
 }
}
window.onresize=()=>{fit();if(ready)scene()};

const sections=['Appearance','Home','Animations','Tabs & Memory','Passwords','Privacy & Security','Shortcuts'];
const secIcons=['palette','home','spark','tabs','key','shield','kbd'];
const secSubs=[
  'Themes, toolbar icon style, accent color, and start page scenes.',
  'Search engine, start page search alignment, clock, and shortcuts.',
  'Control motion, live wallpaper effects, and interface transitions.',
  'Session restore, system tray behavior, and Memory Saver.',
  'Local DPAPI-encrypted password vault protected by Windows Hello.',
  'Profile encryption, HTTPS-Only, AdBlock, trackers, and permissions.',
  'Global keyboard shortcuts that work in both the UI and web pages.'
];
const terms=['browser theme graphite obsidian cloud alabaster light black white dark toolbar icons fluent minimal line soft bold accent color background wallpaper custom image gif png jpg webp mist ember paper veil','search engine google bing duckduckgo position alignment left center right clock position time date edit shortcuts notes','enable animations individual effects character GIF playback snow weather interface transitions','speed performance preload restore startup sleep memory saver discard freeze pinned exceptions always active sites background tabs tray minutes never','passwords manager vault logins credentials windows hello pin unlock generator dpapi','privacy security https only ssl adblock ads trackers tracking prevention encrypt profile dpapi history memory windows hello lock pin camera microphone geolocation location notifications downloads','keyboard hotkeys keys shortcuts'];
const hotkeys=[['New tab','Ctrl + T'],['New Incognito window','Ctrl + Shift + N'],['Close tab','Ctrl + W / Ctrl + F4'],['Reopen closed tab','Ctrl + Shift + T'],['Find in page','Ctrl + F'],['Next or previous tab','Ctrl + Tab / Ctrl + Shift + Tab'],['Select by number','Ctrl + 1 … 9'],['Address bar','Ctrl + L / Alt + D / F6'],['History','Ctrl + H'],['Downloads','Ctrl + J'],['Bookmark this page','Ctrl + D'],['Bookmarks','Ctrl + Shift + O'],['Reload','Ctrl + R / F5'],['Reload without cache','Ctrl + Shift + R'],['Zoom','Ctrl + plus, minus, 0'],['Back or forward','Alt + ← / Alt + →'],['Home','Alt + Home'],['Full screen','F11'],['Settings','Ctrl + ,'],['Close window','Alt + F4']];
const palette=['#C0CCDE','#AC9AFF','#F3A1C2','#FF976F','#F3C65F','#69CEAE','#6DB5FF'];
const html=(el,txt)=>{el.innerHTML=txt};
const card=(title,items)=>`<div class="card">${title?'<h3>'+title+'</h3>':''}${items}</div>`;
const opt=(k,label,primary=false)=>`<button class="${primary?'primary':'option'}" data-act="${k}">${esc(label)}</button>`;
const choices=(k,labels,vals=[0,1,2])=>`<div class="choices">${labels.map((l,i)=>`<button class="choice ${prefs[k]===vals[i]?'selected':''}" data-pref="${k}" data-val="${vals[i]}">${l}</button>`).join('')}</div>`;
const toggle=(k,l)=>`<div class="row">${l}<button class="toggle ${prefs[k]?'chosen':''}" data-pref="${k}" role="switch" aria-checked="${prefs[k]}" aria-label="${l}"></button></div>`;
const info=t=>'<p>'+esc(t)+'</p>';
function genPassword(){
 const chars='ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*-_';
 const a=new Uint32Array(18);crypto.getRandomValues(a);
 return Array.from(a,v=>chars[v%chars.length]).join('');
}
function set(k,v){
 prefs={...prefs,[k]:v};theme();send('options',prefs);if(panel==='settings')page(false)
}
function page(transition=true){
 const needle=$('#filter').value.trim().toLowerCase();
 let matches=sections.map((s,i)=>[s,terms[i],i===6?hotkeys.flat().join(' '):''].join(' ').toLowerCase().includes(needle));
 if(!matches[category])category=matches.indexOf(true);
 $('#sections').innerHTML=sections.map((s,i)=>matches[i]?`<button class="${category===i?'chosen':''}" data-page="${i}">${svgIcon(secIcons[i])}<span>${s}</span></button>`:'').join('');
 const box=$('#options');$('h2').textContent=sections[category]||'No matching settings';
 let sub=$('.subhead');if(!sub){sub=document.createElement('p');sub.className='subhead';$('h2').after(sub)}
 sub.textContent=secSubs[category]||'';
 if(transition)$('article').scrollTop=0;
 if(category===0){
    const themes=[
      ['Graphite','Dark','#1e2027','#4d5364'],
      ['Obsidian','Dark','#07080b','#2e323d'],
      ['Cloud','Light','#f5f7fb','#b8c2d6'],
      ['Alabaster','Light','#f4f0e8','#c9beae']
    ];
    const wallGrads=[
      '',
      'linear-gradient(135deg,#1f2940,#080a10)',
      'linear-gradient(135deg,#ffffff,#cfd9ec)',
      'linear-gradient(135deg,#fffdf8,#dfd2be)',
      ''
    ];
    const pick=(k,i)=>prefs[k]===i?' picked':'';
    box.innerHTML=card('Browser theme (2 Dark · 2 Light)','<div class="theme-grid">'+themes.map(([name,kind,m,b],i)=>`<button class="choice theme${pick('theme',i)}" data-pref="theme" data-val="${i}"><div class="mini" style="--mini:${m};--bar:${b}"></div><div class="theme-foot"><span>${name}</span><em>${kind}</em></div></button>`).join('')+'</div>')+
    card('Toolbar icons',choices('icon_pack',['Fluent','Minimal Line','Soft Bold'],[0,1,2])+toggle('bookmarks_bar','Show bookmarks bar (Ctrl+Shift+B)')+info('Changes the icon style on the top bar immediately.'))+
    card('Accent color','<div class="choices">'+palette.map(c=>`<button class="color${pick('accent',c)}" style="background:${c}" title="${c}" data-pref="accent" data-val="${c}"></button>`).join('')+`<div id="hex"><input value="${prefs.accent}" maxlength="7" aria-label="Hex color"><button id="hexApply" title="Apply color">&#xe73e;</button></div></div>`)+
    card('','<div class="row" style="margin:-6px 0 10px"><h3>New tab scenes</h3>'+opt('pick','Choose file…')+'</div><div class="wall-grid">'+walls.map((n,i)=>{
      const src=wall(i);
      const inner=src?`<img alt="" src="${src}">`:glyph('e710');
      return `<button class="choice wall${pick('wallpaper',i)}" data-pref="wallpaper" data-val="${i}">${inner}<span>${n}</span></button>`;
    }).join('')+'</div>'+info('2 dark scenes (Mist, Ember) and 2 light scenes (Paper, Veil), plus Custom PNG/JPEG/GIF/WebP.'));
    let input=$('#hex input');
    $('#hexApply').onclick=()=>{let c=input.value.toUpperCase();if(/^#[0-9A-F]{6}$/.test(c))set('accent',c);else{input.select();input.style.color='#ff8477'}};
    input.onkeydown=e=>{if(e.key==='Enter')$('#hexApply').click()}
 }else if(category===1){
    const curPos=prefs.search_pos??2;
    const curClk=prefs.clock_pos??2;
    const posLabels=[['Left','p0'],['Center','p1'],['Right','p2']];
    box.innerHTML=
      card('Search bar alignment','<div class="pos-grid">'+posLabels.map(([lbl,cls],i)=>`<button class="choice pos-card${curPos===i?' picked':''}" data-pref="search_pos" data-val="${i}"><div class="pos-mini ${cls}"></div><span>${lbl}</span></button>`).join('')+'</div>'+info('Move the VESPER wordmark, search box, and shortcuts to the left, center, or right of the start page.'))+
      card('Clock position','<div class="pos-grid">'+posLabels.map(([lbl,cls],i)=>`<button class="choice pos-card${curClk===i?' picked':''}" data-pref="clock_pos" data-val="${i}"><div class="pos-mini clk ${cls}"></div><span>${lbl}</span></button>`).join('')+'</div>'+toggle('clock','Show clock and date'))+
      card('Default search engine',choices('engine',engines))+
      card('Default browser','<div class="row">Make Vesper your default Windows browser for http/https links<button class="option" id="defBrowser">Set as default</button></div>'+info('Registers Vesper in Windows Default Apps so links from Telegram, Discord, and other apps open in Vesper.'))+
      card('Shortcuts & bookmarks','<div class="choices">'+opt('links','Edit shortcuts')+opt('notes','Open notes')+`<button class="option" id="impHome">Import Chrome / Edge bookmarks</button>`+'</div><p id="impMsg"></p>');
      $('#defBrowser').onclick=()=>send('default_browser');
      $('#impHome').onclick=()=>send('import_bookmarks');
 }else if(category===2){
    box.innerHTML=card('',toggle('motion','Enable animations'))+card('Individual effects',toggle('character','Character and GIF playback')+toggle('weather','Snow and ambient particles')+toggle('transitions','Interface transitions'));
 }else if(category===3){
    const modes=['off','freeze','moderate','balanced','maximum'];
    const about={off:'Background tabs stay fully live.',freeze:'Pauses background scripts after the chosen delay. The page stays in memory, so RAM may not drop.',moderate:'Closes the page of a tab unused for 1 hour (15 min under memory pressure). Selecting the tab reloads it.',balanced:'Closes the page of a tab unused for 30 min (5 min under memory pressure). Selecting the tab reloads it.',maximum:'Closes the page of a tab unused for 10 min (1 min under memory pressure). Selecting the tab reloads it.'};
    const list=prefs.exceptions||[];
    box.innerHTML=card('',toggle('restore','Restore tabs on startup')+toggle('preload','Preload a web tab')+toggle('tray','Minimize to system tray on close')+info('Keeps one blank web tab ready on the home page. It is released after 45 seconds of inactivity.'))+
    card('Memory saver',choices('saver',['Off','Freeze','Moderate','Balanced','Maximum'],modes)+info(about[prefs.saver]||about.balanced)+(prefs.saver==='freeze'?choices('sleep',['1 min','5 min','15 min','Never'],[1,5,15,0]):'')+info('Pinned tabs, the current tab and tabs with audio, camera, microphone, screen sharing, downloads, unsent form input or a submitted form are kept.')+toggle('rings','Mark tabs whose page was closed'))+
    card('Always keep these sites active','<div id="hex" class="site"><input id="siteInput" maxlength="253" placeholder="example.com" aria-label="Site to keep active"><button id="siteAdd" title="Add site">&#xe710;</button></div><p id="warning"></p>'+(list.length?list.map(s=>`<div class="row">${esc(s)}<button class="remove" data-site="${esc(s)}" title="Remove ${esc(s)}">&#xe711;</button></div>`).join(''):info('No sites yet. Subdomains are included.')));
    const input=$('#siteInput'),add=()=>{if(input.value.trim())send('exception',input.value.trim())};
    $('#siteAdd').onclick=add;input.onkeydown=e=>{if(e.key==='Enter')add()};
 }else if(category===4){
    if(!vault.unlocked){
      box.innerHTML=card('',
        `<div class="vault-lock">`+
        `<div class="vault-ico">${svgIcon('key')}</div>`+
        `<h3>Password vault is locked</h3>`+
        `<p>${vault.count?vault.count+' saved credential'+(vault.count===1?'':'s')+' encrypted locally with Windows DPAPI.':'Store website logins locally encrypted with Windows DPAPI.'} Verify with Windows Hello to view or manage passwords.</p>`+
        (vault.denied?'<p style="color:var(--danger)">Windows Hello verification was cancelled.</p>':'')+
        `<button class="primary" id="vUnlock">Unlock with Windows Hello</button>`+
        `</div>`
      );
      $('#vUnlock').onclick=()=>send('vault_unlock');
    }else{
      const q=vaultFilter.trim().toLowerCase();
      const rows=vault.items.filter(it=>(it.site+' '+it.username).toLowerCase().includes(q));
      const formHtml=vaultEditing?
        `<div class="vault-form">`+
        `<input id="vSite" placeholder="Website or app (e.g. github.com)" value="${esc(vaultEditing.site||'')}">`+
        `<input id="vUser" placeholder="Username or email" value="${esc(vaultEditing.username||'')}">`+
        `<div class="vault-pass-row"><input id="vPass" placeholder="Password" value="${esc(vaultEditing.password||'')}"><button class="option" type="button" id="vGen" style="flex:none;padding:0 12px">Generate</button></div>`+
        `<div class="vault-form-act"><button class="option" type="button" id="vCancel" style="flex:none">Cancel</button><button class="primary" type="button" id="vSave" style="flex:none">Save</button></div>`+
        `</div>`:'';
      const curHost=(()=>{try{return state.url?new URL(state.url).hostname.replace(/^www\./,''):''}catch{return ''}})();
      const listHtml=rows.length?rows.map(it=>{
        const shown=vaultShown.has(it.id);
        const fillBtn=state.url?`<button data-vact="fill" data-vid="${it.id}" style="background:var(--accent);color:var(--ink);font-weight:600">Fill</button>`:'';
        return `<div class="vitem"><div class="vmeta"><b>${esc(it.site)}</b><span>${esc(it.username||'No username')}</span><code>${shown?esc(it.password):'••••••••••••'}</code></div>`+
          `<div class="vacts">${fillBtn}<button data-vact="show" data-vid="${it.id}">${shown?'Hide':'Show'}</button><button data-vact="copy" data-vid="${it.id}">Copy</button><button data-vact="edit" data-vid="${it.id}">Edit</button><button class="del" data-vact="del" data-vid="${it.id}">Delete</button></div></div>`;
      }).join(''):info(vault.items.length?'No matching credentials.':'No saved passwords yet. Click "+ Add" to save your first login.');
      box.innerHTML=card('',
        `<div class="vault-bar"><input id="vSearch" placeholder="Search saved passwords" value="${esc(vaultFilter)}"><button class="primary" id="vAdd">${curHost?'+ Save '+esc(curHost):'+ Add'}</button><button class="option" id="vLock" style="flex:none">Lock</button></div>`+
        formHtml+listHtml
      );
      $('#vSearch').oninput=e=>{vaultFilter=e.target.value;page(false);const el=$('#vSearch');el.focus();el.selectionStart=el.selectionEnd=el.value.length};
      $('#vAdd').onclick=()=>{vaultEditing={id:0,site:curHost,username:'',password:''};page(false);(curHost?$('#vUser'):$('#vSite'))?.focus()};
      $('#vLock').onclick=()=>{vaultEditing=null;vaultShown.clear();send('vault_lock')};
      if(vaultEditing){
        $('#vGen').onclick=()=>{$('#vPass').value=genPassword()};
        $('#vCancel').onclick=()=>{vaultEditing=null;page(false)};
        $('#vSave').onclick=()=>{
          const site=$('#vSite').value.trim(),username=$('#vUser').value.trim(),password=$('#vPass').value;
          if(!site||!password)return;
          send('vault_save','',vaultEditing.id,{site,username,password});
          vaultEditing=null;
        };
      }
      box.querySelectorAll('[data-vact]').forEach(btn=>{
        btn.onclick=()=>{
          const id=+btn.dataset.vid,act=btn.dataset.vact,item=vault.items.find(x=>x.id===id);
          if(!item)return;
          if(act==='fill'){send('vault_fill','',id)}
          else if(act==='show'){if(vaultShown.has(id))vaultShown.delete(id);else vaultShown.add(id);page(false)}
          else if(act==='copy'){navigator.clipboard?.writeText(item.password).then(()=>{const t=btn.textContent;btn.textContent='Copied';setTimeout(()=>btn.textContent=t,1200)})}
          else if(act==='edit'){vaultEditing={...item};page(false);$('#vSite')?.focus()}
          else if(act==='del'){send('vault_delete','',id)}
        };
      });
    }
 }else if(category===5){
    box.innerHTML=
      card('Data and access',
        toggle('encrypt_profile','Encrypt local profile (history, bookmarks, notes, sessions)')+
        toggle('memory_history','In-memory history only')+
        toggle('hello_lock','Lock browser with Windows Hello')+
        info('Profile encryption uses your Windows account (DPAPI). In-memory history clears saved history immediately.'))+
      card('Network and downloads',
        toggle('https_only','HTTPS-Only mode')+
        toggle('adblock','Block ads (AdBlock)')+
        toggle('trackers','Block trackers')+
        info('Tracking prevention')+choices('tracking_level',['Basic','Balanced','Strict'],[0,1,2])+
        toggle('safe_downloads','Block background and risky executable downloads'))+
      card('Site permissions',
        toggle('block_camera','Block camera access')+
        toggle('block_mic','Block microphone access')+
        toggle('block_geo','Block location (geolocation)')+
        toggle('block_notify','Block notifications')+
        info('When off, websites ask for your permission per session without saving it permanently.'))+
      card('Clear browsing data',
        '<div class="clr-list">'+
        '<label class="clr-item"><input type="checkbox" id="clrHist" checked> Browsing history &amp; recent searches</label>'+
        '<label class="clr-item"><input type="checkbox" id="clrCook" checked> Cookies &amp; site logins</label>'+
        '<label class="clr-item"><input type="checkbox" id="clrCache" checked> Cached images &amp; files</label>'+
        '</div><div class="choices"><button class="primary" id="clrRun" style="flex:none;padding:0 18px">Clear selected data</button></div><p id="clrMsg"></p>');
    $('#clrRun').onclick=()=>send('clear_data','',0,{history:$('#clrHist').checked,cookies:$('#clrCook').checked,cache:$('#clrCache').checked});
 }else if(category===6)box.innerHTML=card('','<div class="hk-grid">'+hotkeys.map(([l,k])=>`<div class="row">${l}<kbd>${k}</kbd></div>`).join('')+'</div>');
 else box.innerHTML='';
 if(transition)animate(box)
}
$('#filter').oninput=()=>page();
$('#filter').onkeydown=e=>{if(e.key==='Enter')$('#sections button')?.click()};
const items=$('#items');
function drawLibrary(){
 let list=library[panel]||[],term=$('#find')?.value.toLowerCase()||'';
 $('#entries').innerHTML=list.map((l,i)=>[l,i]).filter(([l])=>(l.title+' '+l.url).toLowerCase().includes(term)).map(([l,i])=>`<div class="entry"><button class="open" data-open="${i}" title="${esc(l.url)}"><span>${esc(l.title||l.url)}</span><small>${esc(new URL(l.url).hostname)}</small></button><button title="Remove" class="remove" data-remove="${i}">&#xe711;</button></div>`).join('');
 if(!list.length)$('#entries').innerHTML=info(panel==='history'?'No browsing history yet.':'Press Ctrl+D or click the star to add a bookmark.');
 if($('#confirm'))$('#confirm').hidden=!list.length&&!library.closed;
}
function edit(i){
 const l=state.shortcuts[i];$('#heading').textContent=l?'Edit shortcut':'New shortcut';
 items.innerHTML=info('Name')+'<input id="linkName" maxlength="30">'+info('Web address')+'<input id="linkUrl" maxlength="8192"><p id="warning"></p>'+opt('saveLink','Save',true)+(l?opt('deleteLink','Remove shortcut'):'');
 $('#linkName').value=l?.title||'';$('#linkUrl').value=l?.url||'';
 const save=remove=>send('shortcut',$('#linkUrl').value,i,{title:$('#linkName').value,remove});
 action('saveLink').onclick=()=>save(false);if(l)action('deleteLink').onclick=()=>save(true);
 $('#linkUrl').onkeydown=e=>{if(e.key==='Enter')save(false)};$('#linkName').focus()
}
let snapClearTimer=null;
function openPanel(p){
 clearTimeout(snapClearTimer);
 panel=p.name;library=p;
 if(p.category!==undefined&&p.category>=0)category=p.category;
 const snap=$('#snapshot');
 if(!isPopup){
   if(p.snap){
     const url='https://vesper.internal/local/snap.jpg?t='+p.snap;
     const done=()=>requestAnimationFrame(()=>requestAnimationFrame(()=>send('panel_ready')));
     if(snap.src===url&&snap.complete&&snap.naturalWidth){snap.hidden=false;done()}
     else{snap.onload=done;snap.onerror=done;snap.src=url;snap.hidden=false}
   }else if(p.image){snap.src='data:image/jpeg;base64,'+p.image;snap.hidden=false;send('panel_ready')}
   else send('panel_ready');
 }
 $('#mask').hidden=false;
 const isDrop=panel==='menu'||panel==='save_cred';
 $('#mask').classList.toggle('side',panel!=='settings'&&!isDrop);
 $('#mask').classList.toggle('drop',isDrop);
 $('#settings').hidden=panel!=='settings';
 $('#drawer').hidden=panel==='settings'||isDrop;
 $('#menu').hidden=panel!=='menu';
 $('#savecred').hidden=panel!=='save_cred';
 if($('#omnibox'))$('#omnibox').hidden=true;
 if(!isPopup)scene();
 if(panel==='save_cred'){
   $('#savecred').innerHTML=
     `<div class="sc-head"><div class="sc-ico">${svgIcon('key')}</div><div><b>${p.update?'Update password?':'Save password?'}</b><small>${esc(p.site||'')}</small></div><button id="scClose" title="Close">&#xe8bb;</button></div>`+
     `<div class="sc-field"><label>Username</label><input id="scUser" value="${esc(p.username||'')}" placeholder="Username or email"></div>`+
     `<div class="sc-field"><label>Password</label><input value="••••••••••••" readonly style="opacity:.75;font-family:Consolas,monospace"></div>`+
     `<p class="sc-note">Encrypted locally with Windows DPAPI · Unlocked via Windows Hello.</p>`+
     `<div class="sc-acts"><button id="scSave" class="primary">${p.update?'Update':'Save'}</button><button id="scNo" class="option">Not now</button></div>`;
   $('#scSave').onclick=()=>send('cred_save','',0,{username:$('#scUser').value.trim()});
   $('#scNo').onclick=()=>send('cred_dismiss');
   $('#scClose').onclick=()=>send('cred_dismiss');
   if(isPopup)requestAnimationFrame(()=>send('popup_height','',Math.ceil($('#savecred').scrollHeight)+2));
   return;
 }
 if(panel==='menu'){
    const row=(act,ic,label,key='',cls='')=>`<button class="mitem${cls?' '+cls:''}" data-m="${act}">${svgIcon(ic)}<span>${label}</span>${key?'<em>'+key+'</em>':''}</button>`;
    const updRow=state.update?row('update','downloads','Update available · v'+esc(state.update),'','upd')+'<div class="msep"></div>':'';
    $('#menu').innerHTML=
      `<div class="mhead">${logo}<b>VESPER</b><small>0.6.3</small><button data-act="dismiss" title="Close">&#xe8bb;</button></div>`+
      updRow+
      row('add','add','New tab','Ctrl+T')+
      row('incognito','shield','New Incognito window','Ctrl+Shift+N')+
      row('reopen','reopen','Reopen closed tab','Ctrl+Shift+T')+
      row('find','spark','Find in page','Ctrl+F')+
      row('full','full','Full screen','F11')+
      '<div class="msep"></div>'+
      row('favorites','favorites','Bookmarks','Ctrl+Shift+O')+
      row('bookmarks_bar','favorites','Bookmarks bar','Ctrl+Shift+B')+
      row('tabs_search','spark','Search open tabs','Ctrl+Shift+A')+
      row('history','history','History','Ctrl+H')+
      row('downloads','downloads','Downloads','Ctrl+J')+
      row('notes','notes','Notes')+
      '<div class="msep"></div>'+
      row('appearance','palette','Customize')+
      row('passwords','key','Passwords')+
      row('privacy','shield','Privacy & Security')+
      row('settings','settings','Settings','Ctrl+,')+
      row('report_bug','shield','Report a bug')+
      '<div class="msep"></div>'+
      row('quit','quit','Exit VESPER','','danger');
    if(isPopup)requestAnimationFrame(()=>send('popup_height','',Math.ceil($('#menu').scrollHeight)+2));
    return;
 }
 if(panel==='settings'){$('#filter').value='';if(category===4)send('vault_status');page();$('#filter').focus();return}
 $('#heading').textContent=({notes:'Notes',links:'Shortcuts',tab:'Tab',engine:'Search engine',history:'History',favorites:'Bookmarks',downloads:'Downloads',tabs_search:'Open tabs'})[panel];
 items.innerHTML='';items.scrollTop=0;
 if(panel==='tabs_search'){
    items.innerHTML='<input id="tabFind" placeholder="Search open tabs…"><div id="tabList"></div>';
    const draw=()=>{
      const q=$('#tabFind').value.trim().toLowerCase();
      const rows=(state.tabs||[]).filter(t=>(t.title+' '+(t.url||'')).toLowerCase().includes(q));
      $('#tabList').innerHTML=rows.length?rows.map(t=>`<div class="entry"><button class="open" data-tswitch="${t.id}"><span>${esc(t.title)}</span><small>${t.id===state.id?'Current tab':t.discarded?'Memory saved':'Open'}</small></button><button title="Close tab" class="remove" data-tclose="${t.id}">&#xe711;</button></div>`).join(''):info('No matching open tabs.');
      $('#tabList').querySelectorAll('[data-tswitch]').forEach(b=>b.onclick=()=>{send('tab','select',+b.dataset.tswitch);send('dismiss')});
      $('#tabList').querySelectorAll('[data-tclose]').forEach(b=>b.onclick=()=>{send('tab','remove',+b.dataset.tclose);setTimeout(draw,60)});
    };
    $('#tabFind').oninput=draw;
    $('#tabFind').onkeydown=e=>{if(e.key==='Enter')$('#tabList [data-tswitch]')?.click()};
    draw();$('#tabFind').focus();
    return;
 }
 if(panel==='notes'){
    items.innerHTML=info('Notes are saved automatically on this PC.')+'<textarea maxlength="100000" aria-label="Notes"></textarea>';
    const box=$('textarea');box.value=p.notes;box.oninput=()=>send('notesChanged',box.value);box.focus();box.selectionStart=box.selectionEnd=box.value.length
 }else if(panel==='history'||panel==='favorites'){
    items.innerHTML='<input id="find" placeholder="Search by title or address">'+(panel==='history'?'<button class="option" id="confirm">Clear history</button>':'<button class="option" id="impFav">Import from Chrome / Edge</button><p id="impMsg"></p>')+'<div id="entries"></div>';
    if($('#impFav'))$('#impFav').onclick=()=>send('import_bookmarks');
    $('#find').oninput=drawLibrary;$('#find').focus();drawLibrary();
    if($('#confirm'))$('#confirm').onclick=()=>{items.innerHTML=info('Clear browsing history and recently closed tabs? Bookmarks and site data will stay on this device.')+opt('clear','Clear',true)+opt('cancel','Cancel');action('cancel').onclick=()=>openPanel(library)}
 }else if(panel==='links'){
    items.innerHTML=state.shortcuts.map((l,i)=>`<button class="option" data-edit="${i}">${esc(l.title)}</button>`).join('')+(state.shortcuts.length<6?`<button class="option" data-edit="${state.shortcuts.length}">+ Add shortcut</button>`:'');
    if(editIndex!==null){edit(editIndex);editIndex=null}
 }else if(panel==='engine')items.innerHTML=engines.map((n,i)=>`<button class="${prefs.engine===i?'primary':'option'}" data-pref="engine" data-val="${i}">${n}</button>`).join('');
 else if(panel==='tab'){
    const t=state.tabs.find(t=>t.id===menuId);
    if(!t)return send('dismiss');
    const cmd=(k,l)=>`<button class="option" data-tab="${k}">${l}</button>`;
    items.innerHTML=info(t.title)+cmd('pin',t.pinned?'Unpin tab':'Pin tab')+cmd('duplicate','Duplicate tab')+(t.loaded?cmd('mute',t.mute?'Unmute tab':'Mute tab'):'')+(state.tabs.length>1?cmd('others','Close other tabs'):'')+cmd('remove','Close tab')
 }
}
function dismiss(){
 panel='';library={};$('#mask').hidden=true;$('#mask').classList.remove('side','drop');$('#menu').hidden=true;$('#menu').innerHTML='';$('#savecred').hidden=true;$('#savecred').innerHTML='';items.innerHTML='';$('#options').innerHTML='';scene();
 clearTimeout(snapClearTimer);
 snapClearTimer=setTimeout(()=>{if(!panel){$('#snapshot').hidden=true;$('#snapshot').removeAttribute('src')}},180);
}
let editIndex=null;
document.addEventListener('click',e=>{
 if(e.target===$('#mask'))return send('dismiss');
 const tab=e.target.closest('.tab');
 if(tab){
   const muteBtn=e.target.closest('[data-mute]');
   if(muteBtn)return send('tab','mute',+muteBtn.dataset.mute);
   return send('tab',e.target.closest('button')?'remove':'select',+tab.dataset.id);
 }
 const b=e.target.closest('button');if(!b)return;
 const d=b.dataset;
 if(d.pref){
    let v=d.val===undefined?!prefs[d.pref]:d.pref==='accent'||d.pref==='saver'?d.val:+d.val;
    if(d.pref==='wallpaper'&&v===4&&!prefs.custom)return send('pick');
    set(d.pref,v);if(panel==='engine')send('dismiss')
 }else if(d.page!==undefined){category=+d.page;if(category===4)send('vault_status');page()}
 else if(d.link!==undefined){const l=state.shortcuts[+d.link];if(l)send('go',l.url);else send('links')}
 else if(d.edit!==undefined)edit(+d.edit);
 else if(d.tab)send('tab',d.tab,menuId);
 else if(d.site!==undefined)send('exception',d.site,0,{remove:true});
 else if(d.open!==undefined)send('go',library[panel][+d.open].url);
 else if(d.remove!==undefined)send('remove',library[panel][+d.remove].url);
 else if(d.m){
    if(d.m==='appearance'){category=0;send('settings','',0)}
    else if(d.m==='passwords'){category=4;send('settings','',4)}
    else if(d.m==='privacy'){category=5;send('settings','',5)}
    else if(d.m==='update'){send('update_install')}
    else if(d.m==='report_bug'){send('dismiss');send('new','https://e3x4i.cc/crash-logs')}
    else if(d.m==='settings'){send('settings','',-1)}
    else if(d.m==='add'||d.m==='incognito'||d.m==='reopen'||d.m==='find'||d.m==='full'||d.m==='bookmarks_bar'){send('dismiss');send(d.m)}
    else send(d.m);
 }
 else if(d.act==='shield'){category=5;send('settings')}
 else if(d.act&&!['saveLink','deleteLink','cancel'].includes(d.act))send(d.act);
});
document.onauxclick=e=>{
 if(e.button!==1)return;const tab=e.target.closest('.tab'),entry=e.target.closest('[data-open]'),shortcut=e.target.closest('[data-link]');
 if(tab)send('tab','remove',+tab.dataset.id);
 if(entry)send('new',library[panel][+entry.dataset.open].url);
 if(shortcut&&state.shortcuts[+shortcut.dataset.link])send('new',state.shortcuts[+shortcut.dataset.link].url)
};
document.oncontextmenu=e=>{
 const tab=e.target.closest('.tab'),link=e.target.closest('[data-link]');
 if(tab){menuId=+tab.dataset.id;send('tab','menu',menuId)}
 if(link){editIndex=+link.dataset.link<6?+link.dataset.link:null;send('links')}
 e.preventDefault()
};
$('#drag').onmousedown=e=>{if(e.button===0)send(e.detail===2?'max':'drag')};
strip.onwheel=e=>{strip.scrollLeft+=e.deltaY};
strip.onmousedown=e=>{
 if(e.button===1){
   const tab=e.target.closest('.tab');
   if(tab){e.preventDefault();send('tab','remove',+tab.dataset.id)}
 }
};
$('#submit').onclick=()=>{closeSuggest();send('go',query.value)};
$('#pause').onclick=()=>set('motion',!prefs.motion);
let acField=null,acItems=[],acIdx=-1,acGhost='';
const hostOf=u=>{try{return new URL(u).hostname.replace(/^www\./,'')}catch{return u}};
function highlightText(text,q){
 if(!q)return esc(text);
 const lo=text.toLowerCase(),qi=lo.indexOf(q.toLowerCase());
 if(qi<0)return esc(text);
 return esc(text.slice(0,qi))+'<b>'+esc(text.slice(qi,qi+q.length))+'</b>'+esc(text.slice(qi+q.length));
}
function renderSuggestHtml(list,sel,q){
 return list.map((it,i)=>{
   const ico=svgIcon('history');
   const sub=it.sub?`<em>${esc(it.sub)}</em>`:'';
   const tag=(i===0&&q&&sel<0&&it.fill.toLowerCase().startsWith(q.toLowerCase())&&it.fill.length>q.length)?'<span class="stag">Tab</span>':'';
   const del=it.kind==='search'?`<button class="sdel" data-sdel="${esc(it.fill)}" title="Remove">&#xe711;</button>`:'';
   return `<div class="sitem${i===sel?' sel':''}" data-sidx="${i}" data-sgo="${esc(it.go)}"><span class="sico">${ico}</span><span class="stxt">${highlightText(it.label,q)}${sub}</span>${tag}${del}</div>`;
 }).join('');
}
function buildSuggest(raw){
 const q=raw.trim().toLowerCase(),out=[],seen=new Set();
 const push=(it)=>{const k=(it.kind==='search'?'s:'+it.fill:'u:'+it.fill).toLowerCase();if(!seen.has(k)){seen.add(k);out.push(it)}};
 const searches=state.searches||[],sites=state.suggest_sites||[],shorts=state.shortcuts||[];
 if(!q){
   for(const s of searches.slice(0,5))push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:100});
   for(const l of sites){if(out.length>=7)break;const h=hostOf(l.u);push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:80})}
   return out.slice(0,7);
 }
 const cands=[];
 for(const s of searches){
   const lo=s.toLowerCase();
   if(lo.startsWith(q))cands.push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:112});
   else if(lo.includes(q))cands.push({kind:'search',fill:s,go:s,label:s,sub:'Recent search',sc:62});
 }
 for(const l of sites){
   const h=hostOf(l.u),hl=h.toLowerCase(),tl=(l.t||'').toLowerCase();
   if(hl.startsWith(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:l.f?122:118});
   else if(tl.startsWith(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:96});
   else if(hl.includes(q)||tl.includes(q))cands.push({kind:l.f?'fav':'site',fill:h,go:l.u,label:h,sub:l.t||'',sc:56});
 }
 for(const l of shorts){
   const h=hostOf(l.url),hl=h.toLowerCase(),tl=(l.title||'').toLowerCase();
   if(hl.startsWith(q))cands.push({kind:'site',fill:h,go:l.url,label:h,sub:l.title||'',sc:92});
   else if(tl.startsWith(q))cands.push({kind:'site',fill:h,go:l.url,label:h,sub:l.title||'',sc:84});
 }
 cands.sort((a,b)=>b.sc-a.sc);
 for(const c of cands){if(out.length>=7)break;push(c)}
 return out;
}
function setGhost(field,raw,full){
 const el=field===addr?$('#addrGhost'):$('#queryGhost');
 if(!el)return;
 if(raw&&full&&full.toLowerCase().startsWith(raw.toLowerCase())&&full.length>raw.length){
   acGhost=full;
   el.innerHTML=`<span class="g-typed">${esc(raw)}</span><span class="g-rest">${esc(full.slice(raw.length))}</span>`;
 }else{
   acGhost='';
   el.innerHTML='';
 }
}
function syncSuggestUI(field){
 const raw=field.value;
 if(field===query){
   const box=$('#homeSuggest');
   if(!acItems.length){box.hidden=true;box.innerHTML='';return}
   box.innerHTML=renderSuggestHtml(acItems,acIdx,acIdx<0?raw.trim():'');
   box.hidden=false;
   box.querySelectorAll('.sitem').forEach(el=>{
     el.onmousedown=e=>{
       e.preventDefault();
       if(e.target.closest('.sdel'))return;
       const go=el.dataset.sgo;closeSuggest();send('go',go);
     };
   });
   box.querySelectorAll('.sdel').forEach(b=>{
     b.onmousedown=e=>{e.preventDefault();e.stopPropagation();send('omni_del_search',b.dataset.sdel);setTimeout(()=>updateSuggest(field),40)};
   });
 }else if(field===addr){
   if(!acItems.length){send('omni_hide');return}
   const r=$('#pill').getBoundingClientRect();
   const h=acItems.length*40+14;
   send('omni_show','',0,{x:r.left,y:r.bottom+6,w:r.width,h,items:acItems,active:acIdx,query:acIdx<0?raw.trim():''});
 }
}
function updateSuggest(field,emptyMode=false){
 if(acField&&acField!==field)closeSuggest();
 acField=field;
 acIdx=-1;
 const raw=emptyMode?'':field.value;
 acItems=buildSuggest(raw);
 const firstMatch=raw?acItems.find(it=>it.fill.toLowerCase().startsWith(raw.toLowerCase())&&it.fill.length>raw.length):null;
 setGhost(field,raw,firstMatch?firstMatch.fill:'');
 syncSuggestUI(field);
}
function closeSuggest(){
 acField=null;acItems=[];acIdx=-1;acGhost='';
 if($('#addrGhost'))$('#addrGhost').innerHTML='';
 if($('#queryGhost'))$('#queryGhost').innerHTML='';
 if($('#homeSuggest')){$('#homeSuggest').hidden=true;$('#homeSuggest').innerHTML=''}
 if(!isPopup)send('omni_hide');
}
for(const field of [addr,query]){
 field.onfocus=()=>{field.select();updateSuggest(field,field===addr&&!!state.url&&field.value===state.url)};
 field.oninput=()=>{if(field===query)drafts.set(state.id,query.value);if(!state.url&&field.value)send('warm');updateSuggest(field)};
 field.onblur=()=>{
   setTimeout(()=>{
     if(document.activeElement!==field){
       if(acField===field)closeSuggest();
       if(field===addr){addr.value=state.url||'';addr.scrollLeft=0}
     }
   },120);
 };
 field.onkeydown=e=>{
   if(e.isComposing)return;
   if(e.key==='Tab'&&acGhost&&acGhost.length>field.value.length){
     e.preventDefault();
     field.value=acGhost;
     if(field===query)drafts.set(state.id,field.value);
     updateSuggest(field);
     return;
   }
   if(e.key==='ArrowRight'&&acGhost&&field.selectionStart===field.value.length&&field.selectionEnd===field.value.length){
     e.preventDefault();
     field.value=acGhost;
     if(field===query)drafts.set(state.id,field.value);
     updateSuggest(field);
     return;
   }
   if(e.key==='ArrowDown'&&acItems.length){
     e.preventDefault();
     acIdx=(acIdx+1)%acItems.length;
     field.value=acItems[acIdx].fill;
     setGhost(field,'','');
     syncSuggestUI(field);
     return;
   }
   if(e.key==='ArrowUp'&&acItems.length){
     e.preventDefault();
     acIdx=acIdx<=0?acItems.length-1:acIdx-1;
     field.value=acItems[acIdx].fill;
     setGhost(field,'','');
     syncSuggestUI(field);
     return;
   }
   if(e.key==='Escape'&&(acItems.length||acGhost)){
     e.preventDefault();e.stopPropagation();
     closeSuggest();
     return;
   }
   if(e.key==='Enter'){
     const target=(acIdx>=0&&acItems[acIdx])?acItems[acIdx].go:field.value;
     if(target&&target.trim()){closeSuggest();send('go',target)}
   }
 };
}
document.onkeydown=e=>{
 if(e.isComposing)return;
 let k=/^Key[A-Z]$/.test(e.code)?e.code.slice(-1).toLowerCase():e.code==='Comma'?',':e.key.toLowerCase(),cmd;
 if(e.ctrlKey&&!e.altKey){
    if(e.shiftKey)cmd=({t:'reopen',n:'incognito',o:'favorites',a:'tabs_search',b:'bookmarks_bar',r:'hard',tab:'prev','+':'in'})[k];
    else cmd=({t:'add',f:'find',w:'close',f4:'close',l:'address',e:'address',k:'address',r:'reload',d:'bookmark',j:'downloads',h:'history',',':'settings',tab:'next',pageup:'prev',pagedown:'next','=':'in','+':'in','-':'out','0':'reset',f5:'hard'})[k]||(/^[1-9]$/.test(k)?k:'')
 }else if(e.altKey)cmd=({d:'address',arrowleft:'back',arrowright:'forward',home:'home',f4:'exit'})[k];
 else cmd=({f11:'full',escape:'escape',f5:'reload',f6:'address'})[k];
 if(cmd){e.preventDefault();if(cmd==='escape'&&e.target===addr)addr.blur();send(cmd)}
};
api.addEventListener('message',({data:s})=>{
 if(s.kind==='popup_theme'){
   body.dataset.theme=s.theme??0;
   body.dataset.icons=s.icon_pack??1;
   body.classList.toggle('off',!s.transitions);
   const ac=s.accent||'#C0CCDE';
   document.documentElement.style.setProperty('--accent',ac);
   const [r,g,b]=[1,3,5].map(i=>parseInt(ac.slice(i,i+2),16)||0);
   document.documentElement.style.setProperty('--ink',(.299*r+.587*g+.114*b)>150?'#10131a':'#ffffff');
   state.update=s.update||'';
   return;
 }
 if(s.kind==='omni_render'&&isPopup){
   $('#mask').hidden=false;
   $('#settings').hidden=true;$('#drawer').hidden=true;$('#menu').hidden=true;$('#savecred').hidden=true;
   const box=$('#omnibox');box.hidden=false;
   box.innerHTML=renderSuggestHtml(s.items||[],s.active??-1,s.query||'');
   box.querySelectorAll('.sitem').forEach(el=>{
     el.onmousedown=e=>{
       e.preventDefault();
       if(e.target.closest('.sdel'))return;
       send('omni_pick',el.dataset.sgo);
     };
   });
   box.querySelectorAll('.sdel').forEach(b=>{
     b.onmousedown=e=>{e.preventDefault();e.stopPropagation();send('omni_del_search',b.dataset.sdel)};
   });
   return;
 }
 if(s.kind==='state'){
    if(!ready){
       ready=true;render(s);
       const sp=$('#splash');
       if(sp){
          if(!prefs.motion||!prefs.transitions)sp.remove();
          else setTimeout(()=>{sp.classList.add('done');setTimeout(()=>sp.remove(),450)},620);
       }
    }else render(s);
 }
 if(s.kind==='focus'){const f=$('#'+s.field);f?.focus();f?.select()}
 if(s.kind==='icon'){if(s.icon)icons.set(s.id,s.icon);else icons.delete(s.id);drawTabs()}
 if(s.kind==='panel')openPanel(s);
 if(s.kind==='dismiss')dismiss();
 if(s.kind==='custom'){customStamp=Date.now();if(panel==='settings')page(false)}
 if(s.kind==='invalid'&&$('#warning'))$('#warning').textContent='Check the web address';
 if(s.kind==='badSite'&&$('#siteInput')){$('#warning').textContent='Enter a site such as example.com (up to 100 sites)';$('#siteInput').select()}
 if(s.kind==='exceptions'&&panel==='settings'&&category===3){page(false);$('#siteInput')?.focus()}
 if(s.kind==='library'){Object.assign(library,s);if($('#entries'))drawLibrary();else openPanel(library)}
 if(s.kind==='vault'){vault={unlocked:!!s.unlocked,denied:!!s.denied,count:s.count||0,items:s.items||[]};if(!vault.unlocked){vaultEditing=null;vaultShown.clear()}if(panel==='settings'&&category===4)page(false)}
 if(s.kind==='downloads'&&panel==='downloads'){
   items.innerHTML=s.items.length?s.items.map(d=>{
     const done=d.status==='Completed'&&d.path;
     const bar=d.status==='Downloading'?`<div class="dl-bar"><div style="width:${Math.max(4,d.pct||0)}%"></div></div>`:'';
     const acts=done?`<div class="dl-acts"><button data-dlopen="${esc(d.path)}">Open</button><button data-dlfold="${esc(d.path)}">Show in folder</button></div>`:'';
     return `<div class="dl-card"><b>${esc(d.name)}</b><small>${esc(d.status)}${d.status==='Downloading'&&d.pct>=0?' · '+d.pct+'%':''}</small>${bar}${acts}</div>`;
   }).join(''):info('No downloads in this session yet.');
   items.querySelectorAll('[data-dlopen]').forEach(b=>b.onclick=()=>send('dl_open',b.dataset.dlopen));
   items.querySelectorAll('[data-dlfold]').forEach(b=>b.onclick=()=>send('dl_folder',b.dataset.dlfold));
 }
 if(s.kind==='find_open'){$('#findInput').focus();$('#findInput').select()}
 if(s.kind==='find_res'){$('#findCount').textContent=`${s.active||0} / ${s.count||0}`}
 if(s.kind==='imported'&&$('#impMsg')){$('#impMsg').textContent=s.count?`Imported ${s.count} bookmarks from Chrome / Edge.`:'No new bookmarks found in Chrome / Edge.'}
 if(s.kind==='data_cleared'&&$('#clrMsg')){$('#clrMsg').textContent='Selected browsing data cleared.'}
});
const findIn=$('#findInput');
findIn.oninput=()=>send('find',findIn.value,0,{next:false,back:false});
findIn.onkeydown=e=>{
 if(e.key==='Enter'){e.preventDefault();send('find',findIn.value,0,{next:true,back:e.shiftKey})}
 else if(e.key==='Escape'){e.preventDefault();send('find_close')}
};
$('#findPrev').onclick=()=>send('find',findIn.value,0,{next:true,back:true});
$('#findNext').onclick=()=>send('find',findIn.value,0,{next:true,back:false});
$('#findClose').onclick=()=>send('find_close');
send('ready');


