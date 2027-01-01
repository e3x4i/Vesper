(function vesperLogin(origin,nonce,credentials){
 if(window!==top||location.origin!==origin||location.protocol!=='https:')return;
 const key=Symbol.for('vesper.login');
 function visible(el){
   if(el.disabled||el.readOnly||el.closest('[inert],[aria-hidden=true]'))return false;
   const r=el.getBoundingClientRect();
   return r.width>10&&r.height>8&&r.bottom>0&&r.right>0&&r.top<innerHeight&&r.left<innerWidth&&
     el.checkVisibility({opacityProperty:true,visibilityProperty:true});
 }
 function fields(target){
   if(document.hidden)return;
   for(const p of document.querySelectorAll('input[type=password]')){
     if(!visible(p)||/new-password|one-time-code/i.test(p.autocomplete))continue;
     const form=p.form;
     if(form&&(form.method!=='post'||new URL(form.action||location.href,location.href).origin!==origin))continue;
     const inputs=Array.from(form?form.elements:document.querySelectorAll('input')).filter(e=>e instanceof HTMLInputElement);
     if(inputs.filter(e=>e.type==='password'&&visible(e)).length!==1)continue;
     const users=inputs.slice(0,inputs.indexOf(p)).filter(e=>['text','email','tel'].includes(e.type)&&visible(e)&&!e.autocomplete.includes('one-time-code'));
     const u=users.find(e=>e.autocomplete.includes('username'))||users.at(-1);
     if(u&&(!target||target===u||target===p))return {u,p};
   }
 }
 if(credentials){
   const state=window[key];
   if(!state||state.nonce!==nonce)return;
   const pair=fields(state.p);
   if(!pair||pair.u!==state.u||(pair.p.value&&!state.filled.has(pair.p))||pair.u.value!==state.before)return;
   const {u,p}=pair;
   const set=(el,value)=>{
     Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,value);
     for(const name of ['input','change'])el.dispatchEvent(new Event(name,{bubbles:true}));
   };
   set(u,credentials.username);
   if(fields(p)?.u===u&&u.value===credentials.username&&(!p.value||state.filled.has(p))){
     set(p,credentials.password);
     state.filled.add(p);
   }
   return;
 }
 window[key]?.stop?.();
 const controller=new AbortController(),signal=controller.signal;
 const state=window[key]={nonce,filled:new WeakSet(),stop(){controller.abort()}};
 document.addEventListener('input',e=>state.filled.delete(e.target),{capture:true,signal});
 document.addEventListener('click',e=>{
   if(!e.isTrusted||!(e.target instanceof HTMLInputElement))return;
   const pair=fields(e.target);
   if(!pair||(pair.p.value&&!state.filled.has(pair.p)))return;
   Object.assign(state,pair,{before:pair.u.value});
   const r=e.target.getBoundingClientRect();
   console.debug('__VSP_LOGIN_'+nonce+':'+JSON.stringify([Math.round(r.left),Math.round(r.bottom),true]));
 },{capture:true,signal});
})
