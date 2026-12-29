// Runs only on a candidate background page. No form data leaves the document.
// Fail closed for inaccessible frames, active media, editable regions or errors.
(() => {
 try {
   if(!document.hidden || document.readyState !== 'complete' || window.opener || window.onbeforeunload) return null;
   if(window.Notification && Notification.permission==='granted') return null;
   let budget=30000;
   function unsafe(root) {
     if(root.pictureInPictureElement || root.fullscreenElement || root.designMode==='on')return true;
     for(const el of root.querySelectorAll('*')){
       if(--budget<0)return true;
       if(el.shadowRoot && unsafe(el.shadowRoot))return true;
       if(el.isContentEditable)return true;
       switch(el.localName){
         case 'iframe': case 'frame':
           if(!el.contentDocument || unsafe(el.contentDocument))return true;
           break;
         case 'embed': case 'object':return true;
         case 'video': case 'audio':
           if((!el.paused&&!el.ended)||el.srcObject)return true;
           break;
         case 'select':
           if([...el.options].some(o=>o.defaultSelected!==o.selected) &&
              (el.selectedIndex!==0 || [...el.options].some(o=>o.defaultSelected)))return true;
           break;
         case 'textarea':
           if(el.value || el.value!==el.defaultValue)return true;
           break;
         case 'input':
           if(['hidden','submit','button','reset','image'].includes(el.type))break;
           if(['radio','checkbox'].includes(el.type)){
             if(el.checked!==el.defaultChecked)return true;
           }else if(el.value!==el.defaultValue || (el.value && ['text','password','email','search','tel','url','file'].includes(el.type)))return true;
       }
     }
     return false;
   }
   return unsafe(document)?null:[Math.round(scrollX),Math.round(scrollY)];
 } catch {return null}
})()
