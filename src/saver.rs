use super::*;
use windows::core::PCWSTR;
use webview2_com::ExecuteScriptCompletedHandler;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx,MEMORYSTATUSEX};

#[derive(Clone,Copy,PartialEq,Eq,serde::Serialize,Debug,Default)]
#[serde(rename_all="lowercase")]
pub enum Mode{Off,Freeze,Moderate,#[default] Balanced,Maximum}
// An unknown value must not invalidate the whole profile. Fall back to the default.
impl<'de> serde::Deserialize<'de> for Mode{
 fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{
    let v=serde_json::Value::deserialize(d)?;
    Ok(match v.as_str(){
      Some("off")=>Mode::Off,Some("freeze")=>Mode::Freeze,Some("moderate")=>Mode::Moderate,
      Some("maximum")=>Mode::Maximum,_=>Mode::Balanced
    })
 }
}
impl Mode{
 pub fn minutes(self,pressure:bool)->Option<u64>{
    // Vesper thresholds. No attempt to predict Chromium's internal ranking.
    let (regular,high)=match self{
      Mode::Moderate=>(60,15),Mode::Balanced=>(30,5),Mode::Maximum=>(10,1),_=>return None
    };
    Some(if pressure{high}else{regular})
 }
}
pub fn host(input:&str)->Option<String>{
 let s=input.trim().trim_start_matches("[*.]").trim_start_matches("*.");
 if s.is_empty()||s.len()>8192||s.contains(['\\','@','*'])||s.chars().any(char::is_whitespace){return None}
 let url=if s.contains("://"){s.to_string()}else{format!("https://{s}")};
 if !web::is_site(&url){return None}
 let name=url::Url::parse(&url).ok()?.host_str()?.trim_end_matches('.').to_ascii_lowercase();
 if name.is_empty()||name.contains("..")||name.starts_with('.')||name.len()>253{return None}
 Some(name)
}
pub fn matches_site(url:&str,exceptions:&[String])->bool{
 let Some(name)=url::Url::parse(url).ok().and_then(|u|u.host_str().map(|h|h.trim_end_matches('.').to_owned())) else{return true};
 exceptions.iter().any(|e|name==*e||name.strip_suffix(e.as_str()).is_some_and(|p|p.ends_with('.')))
}
fn pressure()->bool{
 let mut m=MEMORYSTATUSEX::default();m.dwLength=std::mem::size_of_val(&m) as _;
 unsafe{GlobalMemoryStatusEx(&mut m)!=0 && m.dwMemoryLoad>=85}
}
#[derive(Default)]
pub struct State{
 pub pinned:bool,
 pub discarded:bool,
 pub scroll:Option<(String,[i32;2])>,
 pub probing:Option<Instant>,
 pub checked:Option<Instant>,
 pub transfers:Vec<ICoreWebView2DownloadOperation>,
 pub unsafe_request:bool,
 pub committed:bool,
}
impl State{
 pub unsafe fn downloading(&self)->bool{
    self.transfers.iter().any(|op|{
       let mut state=COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
       op.State(&mut state).is_err()||state==COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS
    })
 }
}
pub struct Probe{
 pub id:u64,nav:u64,last:Instant,url:String,started:Instant,position:Option<[i32;2]>
}
impl App{
 pub unsafe fn pin(&mut self,i:usize){
   let selected=self.cur().id;
   let mut t=self.tabs.remove(i);
   t.saver.pinned=!t.saver.pinned;
   if t.saver.pinned {t.wake(self.native_sleep);}
   let boundary=self.tabs.iter().take_while(|t|t.saver.pinned).count();
   self.tabs.insert(boundary,t);
   self.at=self.index(selected).unwrap();
   self.dismiss();self.changed();self.refresh()
 }
 unsafe fn eligible(&self,i:usize,high:bool)->bool{
   let Some(delay)=self.p.prefs.saver.minutes(high) else{return false};
   let t=&self.tabs[i];let Some(v)=&t.view else{return false};
   i!=self.at && !t.url.is_empty() && !t.failed&&!t.creating&&!t.loading&&!t.pending&&!t.asleep
     && !t.saver.pinned && !t.saver.discarded && t.saver.committed && !t.saver.unsafe_request
     && t.last.elapsed()>=Duration::from_secs(delay*60)
     && !t.capture&&!t.audio&&!t.saver.downloading()&&t.popup.is_none()
     && t.opener.is_none()&&!self.tabs.iter().any(|child|child.opener==Some(t.id))
     && !matches_site(&t.url,&self.p.prefs.exceptions)&&!v.active()
 }
 pub unsafe fn reduce(&mut self){
    let high=pressure();
    // Cap work per maintenance tick. A renderer that cannot answer stays live.
    let mut order:Vec<usize>=(0..self.tabs.len()).collect();
    order.sort_by_key(|&i|(self.tabs[i].saver.checked,self.tabs[i].last));
    let mut sent=0;
    for i in order{
       if !self.eligible(i,high){continue}
       let t=&mut self.tabs[i];
       if t.saver.probing.is_some_and(|start|start.elapsed()<Duration::from_secs(10)){continue}
       let started=Instant::now();
       let mut probe=Probe{id:t.id,nav:t.nav,last:t.last,url:t.url.clone(),started,position:None};
       let script=wide(include_str!("../ui/eligible.js"));
       let handler=ExecuteScriptCompletedHandler::create(Box::new(move|result,data|{
           if result.is_ok() && data.len()<=64 {probe.position=serde_json::from_str::<[i32;2]>(&data).ok();}
           send(Event::Probed(probe));Ok(())
       }));
       if t.view.as_ref().unwrap().core.ExecuteScript(PCWSTR(script.as_ptr()),&handler).is_ok(){
           t.saver.checked=Some(started);t.saver.probing=Some(started);sent+=1;
           if sent==8{break}
       }
    }
 }
 pub unsafe fn finish_probe(&mut self,p:Probe){
    let Some(i)=self.index(p.id)else{return};
    if self.tabs[i].saver.probing!=Some(p.started){return}
    self.tabs[i].saver.probing=None;
    let Some(pos)=p.position else{return};
    if p.started.elapsed()>Duration::from_secs(5)||!self.eligible(i,pressure()){return}
    let t=&mut self.tabs[i];
    if t.last!=p.last||t.nav!=p.nav||t.url!=p.url{return}
    let Some(v)=&t.view else{return};
    if v.info().is_none_or(|(src,_)|src!=t.url){return}
    // Retire the controller identity before Close. Events already queued for
    // that controller must never reach the subsequently restored page.
    self.seq+=1;t.id=self.seq;
    t.saver.discarded=true;t.saver.committed=false;
    t.saver.scroll=Some((p.url,pos));
    t.view=None;
    let id=t.id;let icon=t.icon.clone();
    self.refresh();
    if !icon.is_empty(){self.post(json!({"kind":"icon","id":id,"icon":icon}));}
 }
 pub unsafe fn restore_scroll(&mut self,i:usize){
   let t=&mut self.tabs[i];
   if let Some((url,[x,y]))=t.saver.scroll.take(){
     if url==t.url&&(x!=0||y!=0){
       if let Some(v)=&t.view{
         let code=wide(&format!("window.scrollTo({x},{y})"));
         let _=v.core.ExecuteScript(PCWSTR(code.as_ptr()), &ExecuteScriptCompletedHandler::create(Box::new(|_,_|Ok(()))));
       }
     }
   }
 }
}
