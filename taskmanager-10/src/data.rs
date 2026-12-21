#[path="perf.rs"] mod perf;
pub use perf::{PerfDetail,Series};
use crate::win::*;
use std::{collections::{HashMap,HashSet},mem::{size_of,zeroed},ptr::{null,null_mut},path::PathBuf,time::Instant,sync::{Arc,atomic::{AtomicU32,Ordering},mpsc::{SyncSender,TrySendError}}};
#[derive(Clone,Default)] pub struct Proc{pub pid:u32,pub name:String,pub path:String,pub user:String,pub session:Option<u32>,pub arch:String,pub cpu:Option<f64>,pub mem:Option<u64>,pub io:Option<f64>,pub threads:Option<u32>,pub app:bool,pub created:u64,pub status:String,pub read:Option<f64>,pub write:Option<f64>,pub gpu:Option<f64>,pub peak:Option<u64>,pub cpu_time:Option<u64>,pub faults:Option<u64>,pub handles:Option<u32>,pub priority:String,pub command:String}
#[derive(Clone,Default)] pub struct Service{pub name:String,pub description:String,pub pid:u32,pub state:u32}
#[derive(Clone,Default)] pub struct Startup{pub name:String,pub command:String,pub icon_path:String,pub root:H,pub approved:String,pub enabled:bool}
#[derive(Clone,Default)] pub struct History{pub name:String,pub path:String,pub cpu:Option<u64>,pub io:Option<u64>}
#[derive(Clone,Default)] pub struct Metric{pub name:String,pub detail:String,pub value:Option<f64>,pub extra:Option<f64>,pub max:f64,pub color:u32}
#[derive(Clone,Default)] pub struct Snapshot{pub processes:Vec<Proc>,pub process_list_valid:bool,pub services:Vec<Service>,pub startup:Vec<Startup>,pub history:Vec<History>,pub cpu:Option<f64>,pub mem_used:Option<u64>,pub mem_total:Option<u64>,pub commit:Option<u64>,pub commit_total:Option<u64>,pub uptime:u64,pub cores:Option<u32>,pub metrics:Vec<Metric>,pub performance:HashMap<String,PerfDetail>,pub cpu_name:String,pub perf_info:Option<PerfInfo>}
struct Previous{created:u64,cpu:u64,sampled:Instant,read:Option<u64>,write:Option<u64>,path:String,user:String,arch:String,command:String}
unsafe extern "system" fn visible(h:H,l:L)->B{if IsWindowVisible(h)!=0&&GetWindow(h,4)==0&&GetWindowTextLengthW(h)>0{let mut p=0;GetWindowThreadProcessId(h,&mut p);(*(l as *mut HashSet<u32>)).insert(p);}1}
unsafe fn owner(h:H)->String{let mut t=0;if OpenProcessToken(h,8,&mut t)==0{return String::new()}let mut n=0;GetTokenInformation(t,1,null_mut(),0,&mut n);let mut b=vec![0usize;(n as usize+size_of::<usize>()-1)/size_of::<usize>()];let mut result=String::new();if n>0&&GetTokenInformation(t,1,b.as_mut_ptr().cast(),n,&mut n)!=0{let u=&*(b.as_ptr() as *const TokenUser);let(mut nn,mut dd,mut k)=(256,256,0);let(mut name,mut domain)=([0u16;256],[0u16;256]);if LookupAccountSidW(null(),u.sid,name.as_mut_ptr(),&mut nn,domain.as_mut_ptr(),&mut dd,&mut k)!=0{result=from_wide(&name);}}CloseHandle(t);result}
// A missing counter or a counter that went backwards is not a measured zero.
fn delta(now:Option<u64>,old:Option<u64>)->Option<u64>{now?.checked_sub(old?)}
fn accumulate(total:&mut Option<u64>,sample:Option<u64>){if let Some(v)=sample{*total=Some(total.unwrap_or(0).saturating_add(v));}}
#[repr(C)] struct UnicodeString{length:u16,maximum:u16,buffer:*const u16}
unsafe fn command_line(h:H)->String{
 let mut n=0;NtQueryInformationProcess(h,60,null_mut(),0,&mut n);
 if n<size_of::<UnicodeString>() as u32||n>262144{return String::new()}
 let mut buf=vec![0usize;(n as usize+size_of::<usize>()-1)/size_of::<usize>()];
 let capacity=(buf.len()*size_of::<usize>()) as u32;
 if NtQueryInformationProcess(h,60,buf.as_mut_ptr().cast(),capacity,&mut n)<0{return String::new()}
 let u=&*buf.as_ptr().cast::<UnicodeString>();let start=buf.as_ptr() as usize;let end=start+capacity as usize;let ptr=u.buffer as usize;let len=u.length as usize;
 if len==0||len%2!=0||ptr%2!=0||ptr<start+size_of::<UnicodeString>()||ptr.checked_add(len).map_or(true,|x|x>end){return String::new()}
 String::from_utf16_lossy(std::slice::from_raw_parts(u.buffer,len/2))
}
// CPU time is in 100 ns units. Normalize to the whole machine, not one core.
fn process_cpu(delta:Option<u64>,seconds:f64,logical:u32)->Option<f64>{
 if !seconds.is_finite()||seconds<=0.0||logical==0{return None}
 Some((delta? as f64/10_000_000.0/seconds/logical as f64*100.0).clamp(0.0,100.0))
}
fn priority_name(v:u32)->String{match v{0x40=>"Idle",0x4000=>"Below normal",0x20=>"Normal",0x8000=>"Above normal",0x80=>"High",0x100=>"Realtime",_=>""}.into()}
unsafe fn processes(prev:&mut HashMap<u32,Previous>,cores:u32,history:&mut HashMap<String,History>,gpu:&HashMap<u32,f64>)->(Vec<Proc>,bool){
 let mut apps:HashSet<u32>=HashSet::new();EnumWindows(Some(visible),&mut apps as *mut HashSet<u32> as L);
 let mut before=FileTime::default();GetSystemTimeAsFileTime(&mut before);
 let snap=CreateToolhelp32Snapshot(2,0);if snap == -1{prev.clear();return (vec![],false)}
 let mut e:ProcessEntry=zeroed();e.size=size_of::<ProcessEntry>() as u32;let mut result=Vec::with_capacity(prev.len()+32);let mut next=HashMap::with_capacity(prev.len()+32);let mut ok=Process32FirstW(snap,&mut e);let mut valid=ok!=0;
 while ok!=0{
  let mut p=Proc{pid:e.pid,name:from_wide(&e.exe),threads:Some(e.threads),app:apps.contains(&e.pid),..Default::default()};
  let mut h=OpenProcess(0x101010,0,p.pid);if h==0{h=OpenProcess(0x1010,0,p.pid)}if h==0{h=OpenProcess(0x1000,0,p.pid)}
  if h!=0{
   let(mut c,mut ex,mut k,mut u)=(FileTime::default(),FileTime::default(),FileTime::default(),FileTime::default());
   let times=GetProcessTimes(h,&mut c,&mut ex,&mut k,&mut u)!=0;let sampled=Instant::now();
   // If the process was born after the snapshot began, its PID may have been recycled.
   if times&&c.value()!=0&&c.value()<=before.value(){
    p.created=c.value();let cpu=k.value().saturating_add(u.value());p.cpu_time=Some(cpu);
    p.status=if ex.value()!=0{"Exited".into()}else if WaitForSingleObject(h,0)==258{"Running".into()}else{String::new()};
    let mut session=0;if ProcessIdToSessionId(p.pid,&mut session)!=0{p.session=Some(session)}
    let mut io=IoCounters::default();let measured=GetProcessIoCounters(h,&mut io)!=0;let read=measured.then_some(io.read_bytes);let write=measured.then_some(io.write_bytes);
    // Use private resident RAM, not total working set or private committed bytes.
    let mut m=ProcessMemoryEx2::default();m.base.size=size_of::<ProcessMemoryEx2>() as u32;m.private_ws=usize::MAX;
    if K32GetProcessMemoryInfo(h,(&mut m as *mut ProcessMemoryEx2).cast(),size_of::<ProcessMemoryEx2>() as u32)!=0&&m.base.size>=size_of::<ProcessMemoryEx2>() as u32&&m.private_ws!=usize::MAX&&m.private_ws<=m.base.ws{
     p.mem=Some(m.private_ws as u64);p.peak=Some(m.base.peak_ws as u64);p.faults=Some(m.base.faults as u64);
    }else{
     let mut legacy=ProcessMemory::default();legacy.size=size_of::<ProcessMemory>() as u32;
     if K32GetProcessMemoryInfo(h,&mut legacy,size_of::<ProcessMemory>() as u32)!=0{p.peak=Some(legacy.peak_ws as u64);p.faults=Some(legacy.faults as u64);}
     // Never silently substitute total working set for private working set.
    }
    let mut count=0;if GetProcessHandleCount(h,&mut count)!=0{p.handles=Some(count)}p.priority=priority_name(GetPriorityClass(h));
    let old=prev.get(&p.pid).filter(|o|o.created==p.created);
    if let Some(o)=old{
     p.path=o.path.clone();p.user=o.user.clone();p.arch=o.arch.clone();p.command=o.command.clone();
     let dt=sampled.saturating_duration_since(o.sampled).as_secs_f64();let d=cpu.checked_sub(o.cpu);let rd=delta(read,o.read);let wr=delta(write,o.write);
     p.cpu=process_cpu(d,dt,cores);
     if dt>0.0{p.read=rd.map(|v|v as f64/dt);p.write=wr.map(|v|v as f64/dt);p.io=p.read.zip(p.write).map(|(a,b)|a+b);}
     p.gpu=gpu.get(&p.pid).copied();
     if matches!(p.session,Some(v) if v!=0){let key=if p.path.is_empty(){p.name.clone()}else{p.path.clone()};let hist=history.entry(key).or_insert_with(||History{name:p.name.clone(),path:p.path.clone(),..Default::default()});accumulate(&mut hist.cpu,d);accumulate(&mut hist.io,rd.zip(wr).map(|(a,b)|a.saturating_add(b)));}
    }else{
     let mut buf=[0u16;1024];let mut n=buf.len() as u32;if QueryFullProcessImageNameW(h,0,buf.as_mut_ptr(),&mut n)!=0{p.path=from_wide(&buf[..n as usize]);}p.user=owner(h);p.command=command_line(h);let(mut machine,mut native)=(0,0);if IsWow64Process2(h,&mut machine,&mut native)!=0{p.arch=match if machine==0{native}else{machine}{0x8664=>"x64",0x14c=>"x86",0xaa64=>"ARM64",_=>"Unknown"}.into();}
    }
    next.insert(p.pid,Previous{created:p.created,cpu,sampled,read,write,path:p.path.clone(),user:p.user.clone(),arch:p.arch.clone(),command:p.command.clone()});
   }else if times&&c.value()>before.value(){p.threads=None;p.app=false;}
   CloseHandle(h);
  }
  result.push(p);ok=Process32NextW(snap,&mut e);if ok==0&&GetLastError()!=18{valid=false;}
 }
 CloseHandle(snap);if valid{*prev=next;}else{prev.clear();}(result,valid)
}
unsafe fn services()->Vec<Service>{let h=OpenSCManagerW(null(),null(),4);if h==0{return vec![]}let(mut needed,mut count,mut resume)=(0,0,0);let mut buf=vec![0usize;256*1024/size_of::<usize>()];let mut result=Vec::new();loop{let ok=EnumServicesStatusExW(h,0,0x30,3,buf.as_mut_ptr().cast(),(buf.len()*size_of::<usize>()) as u32,&mut needed,&mut count,&mut resume,null());let err=GetLastError();for e in std::slice::from_raw_parts(buf.as_ptr().cast::<ServiceEntry>(),count as usize){result.push(Service{name:ptr_string(e.name),description:ptr_string(e.display),pid:e.status.pid,state:e.status.state});}if ok!=0||err!=234||count==0{break}}CloseServiceHandle(h);result.sort_by_key(|s|s.name.to_lowercase());result}
const RUN:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\";
unsafe fn startup_enabled(root:H,sub:&str,name:&str)->bool{let mut k=0;if RegOpenKeyExW(root,wide(sub).as_ptr(),0,1,&mut k)!=0{return true}let mut b=[0u8;32];let(mut n,mut kind)=(b.len() as u32,0);let ok=RegQueryValueExW(k,wide(name).as_ptr(),null_mut(),&mut kind,b.as_mut_ptr(),&mut n)==0;RegCloseKey(k);!ok||!matches!(b[0],3|7)}
unsafe fn startup()->Vec<Startup>{let mut result=vec![];for (root,view,approved) in [(HKCU,0,"Run"),(HKLM,0x100,"Run"),(HKLM,0x200,"Run32")]{let sub=format!("{APPROVED}{approved}");let mut k=0;if RegOpenKeyExW(root,wide(RUN).as_ptr(),0,1|view,&mut k)!=0{continue}let mut index=0;loop{let mut name=[0u16;1024];let mut b=[0u16;16384];let(mut n,mut size,mut kind)=(name.len() as u32,(b.len()*2) as u32,0);let code=RegEnumValueW(k,index,name.as_mut_ptr(),&mut n,null_mut(),&mut kind,b.as_mut_ptr().cast(),&mut size);if code==259{break}index+=1;if code!=0||!matches!(kind,1|2){continue}let name=from_wide(&name);result.push(Startup{icon_path:String::new(),enabled:startup_enabled(root,&sub,&name),name,command:from_wide(&b[..(size as usize/2).min(b.len())]),root,approved:sub.clone()});}RegCloseKey(k);}for (root,base) in [(HKCU,std::env::var_os("APPDATA")),(HKLM,std::env::var_os("ProgramData"))]{if let Some(base)=base{let folder=PathBuf::from(base).join("Microsoft/Windows/Start Menu/Programs/Startup");let sub=format!("{APPROVED}StartupFolder");if let Ok(entries)=std::fs::read_dir(folder){for e in entries.flatten(){if !e.path().is_file(){continue}let name=e.file_name().to_string_lossy().into_owned();if name.eq_ignore_ascii_case("desktop.ini"){continue}result.push(Startup{icon_path:String::new(),enabled:startup_enabled(root,&sub,&name),name,command:e.path().to_string_lossy().into_owned(),root,approved:sub.clone()});}}}}for s in &mut result{s.icon_path=startup_icon(&s.command);}result.sort_by_key(|s|s.name.to_lowercase());result}
pub unsafe fn toggle_start(s:&Startup,enable:bool)->Result<(),u32>{let mut k=0;let code=RegCreateKeyExW(s.root,wide(&s.approved).as_ptr(),0,null_mut(),0,2|0x100,null_mut(),&mut k,null_mut());if code!=0{return Err(code as u32)}let mut b=[0u8;12];b[0]=if enable{2}else{3};if !enable{let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();let ft=(now.as_secs()+11644473600)*10_000_000+now.subsec_nanos() as u64/100;b[4..].copy_from_slice(&ft.to_le_bytes());}let code=RegSetValueExW(k,wide(&s.name).as_ptr(),0,3,b.as_ptr(),12);RegCloseKey(k);if code==0{Ok(())}else{Err(code as u32)}}
pub unsafe fn service_action(name:&str,start:bool)->Result<(),u32>{let h=OpenSCManagerW(null(),null(),1);if h==0{return Err(GetLastError())}let s=OpenServiceW(h,wide(name).as_ptr(),if start{0x10}else{0x20});let result=if s==0{Err(GetLastError())}else{let mut status=ServiceStatus::default();let ok=if start{StartServiceW(s,0,null())}else{ControlService(s,1,&mut status)};let r=if ok==0{Err(GetLastError())}else{Ok(())};CloseServiceHandle(s);r};CloseServiceHandle(h);result}
struct Pdh{q:H,c:Vec<H>,valid:std::cell::Cell<bool>}
impl Pdh{unsafe fn new(paths:&[&str])->Self{let mut q=0;PdhOpenQueryW(null(),0,&mut q);let mut c=vec![];for p in paths{let mut h=0;if q!=0{PdhAddEnglishCounterW(q,wide(p).as_ptr(),0,&mut h);}c.push(h)}Self{q,c,valid:std::cell::Cell::new(false)}}unsafe fn collect(&self){self.valid.set(self.q!=0&&PdhCollectQueryData(self.q)==0);}unsafe fn array(&self,i:usize)->Vec<(String,f64)>{let c=self.c[i];if c==0||!self.valid.get(){return vec![]}let(mut size,mut n)=(0,0);PdhGetFormattedCounterArrayW(c,0x200,&mut size,&mut n,null_mut());if size==0||size>16*1024*1024{return vec![]}let mut buf=vec![0usize;(size as usize+7)/8];if PdhGetFormattedCounterArrayW(c,0x200,&mut size,&mut n,buf.as_mut_ptr().cast())!=0{return vec![]}std::slice::from_raw_parts(buf.as_ptr().cast::<PdhItem>(),n as usize).iter().filter(|v|v.value.status<=1&&v.value.value.is_finite()&&v.value.value>=0.0).map(|v|(ptr_string(v.name),v.value.value)).collect()}}
impl Pdh{
 unsafe fn scalar(&self,i:usize)->Option<f64>{let c=*self.c.get(i)?;if c==0||!self.valid.get(){return None}let mut v=PdhValue{status:0,value:0.0};if PdhGetFormattedCounterValue(c,0x200,null_mut(),&mut v)==0&&v.status<=1&&v.value.is_finite()&&v.value>=0.0{Some(v.value)}else{None}}
}
// All processor groups, using Windows' standard time-based utilization counter.
struct SystemCpu{query:Pdh,previous:Option<(u64,u64)>,ready:bool}
impl SystemCpu{
 unsafe fn new()->Self{Self{query:Pdh::new(&[r"\Processor Information(_Total)\% Processor Time"]),previous:None,ready:false}}
 unsafe fn sample(&mut self,cores:u32)->Option<f64>{
  self.query.collect();let measured=if self.ready{self.query.scalar(0).map(|v|v.clamp(0.0,100.0))}else{None};self.ready=self.query.valid.get();
  // GetSystemTimes is only group-wide on machines with more than 64 CPUs.
  let(mut idle,mut kernel,mut user)=(FileTime::default(),FileTime::default(),FileTime::default());
  let fallback=if cores>0&&cores<=64&&GetSystemTimes(&mut idle,&mut kernel,&mut user)!=0{
   let now=(kernel.value().saturating_add(user.value()),idle.value());let old=self.previous.replace(now);
   old.and_then(|(ot,oi)|{let d=now.0.checked_sub(ot)?;let i=now.1.checked_sub(oi)?;(d>0&&i<=d).then(||100.0*(1.0-i as f64/d as f64))})
  }else{self.previous=None;None};measured.or(fallback)
 }
}
// A single system-wide physical/commit sample shared by all pages.
unsafe fn system_memory()->(Option<PerfInfo>,Option<u64>,Option<u64>,Option<u64>,Option<u64>){
 let mut p=PerfInfo::default();p.size=size_of::<PerfInfo>() as u32;let n=p.size;
 if K32GetPerformanceInfo(&mut p,n)!=0&&p.page>0&&p.physical>0{
  let bytes=|pages:usize|(pages as u64).checked_mul(p.page as u64);
  return (Some(p),p.physical.checked_sub(p.available).and_then(bytes),bytes(p.physical),bytes(p.commit),bytes(p.limit));
 }
 let mut m=MemoryStatus::default();m.size=size_of::<MemoryStatus>() as u32;
 if GlobalMemoryStatusEx(&mut m)!=0&&m.total>0{(None,m.total.checked_sub(m.avail),Some(m.total),None,None)}else{(None,None,None,None,None)}
}
impl Drop for Pdh{fn drop(&mut self){unsafe{if self.q!=0{PdhCloseQuery(self.q);}}}}
fn history_path()->PathBuf{std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("TaskManagerLite10").join("history-v2.tsv")}
fn load_history()->(HashMap<String,History>,String){let mut m=HashMap::new();let mut since=format!("{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs());if let Ok(s)=std::fs::read_to_string(history_path()){for (i,line) in s.lines().enumerate(){if i==0{since=line.to_owned();continue}let v:Vec<_>=line.splitn(4,'\t').collect();if v.len()==4{let cpu=v[0].parse().ok();let io=v[1].parse().ok();m.insert(v[3].into(),History{name:v[2].into(),path:v[3].into(),cpu,io});}}}(m,since)}
fn save_history(m:&HashMap<String,History>,since:&str){let p=history_path();if let Some(d)=p.parent(){let _=std::fs::create_dir_all(d);}let mut s=format!("{since}\n");for(k,v)in m{if !k.chars().any(|c|matches!(c,'\n'|'\t'|'\r'))&&!v.name.chars().any(|c|matches!(c,'\n'|'\t'|'\r')){s.push_str(&format!("{}\t{}\t{}\t{}\n",v.cpu.map(|x|x.to_string()).unwrap_or_else(||"-".into()),v.io.map(|x|x.to_string()).unwrap_or_else(||"-".into()),v.name,k));}}let tmp=p.with_extension("tmp");if std::fs::write(&tmp,s).is_ok(){let _=std::fs::rename(tmp,p);}}
unsafe fn reg_string(root:H,key:&str,name:&str)->String{let mut k=0;let mut result=String::new();if RegOpenKeyExW(root,wide(key).as_ptr(),0,1,&mut k)==0{let mut b=[0u16;512];let mut n=(b.len()*2)as u32;if RegQueryValueExW(k,wide(name).as_ptr(),null_mut(),null_mut(),b.as_mut_ptr().cast(),&mut n)==0{result=from_wide(&b)}RegCloseKey(k);}result}
pub fn worker(tx:SyncSender<Snapshot>,speed:Arc<AtomicU32>,page:Arc<AtomicU32>,reset:Arc<AtomicU32>){unsafe{let mut performance:Option<perf::Collector>=None;let mut gpu_query:Option<Pdh>=None;let mut gpu_previous=false;let mut adapters=Vec::new();let(mut history,mut since)=load_history();let cores=GetActiveProcessorCount(0xffff);let mut prev=HashMap::new();let mut system_cpu=SystemCpu::new();let mut saved=Instant::now();let mut tick=0u32;let mut svc=vec![];let mut starts=vec![];let mut old_page=99;let cpu_name=reg_string(HKLM,"HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0","ProcessorNameString");loop{let current=page.load(Ordering::Relaxed);let cycle_start=Instant::now();if reset.swap(0,Ordering::Relaxed)!=0{history.clear();prev.clear();since=format!("{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs());save_history(&history,&since);}let gpu_needed=matches!(current,0|1|5);let mut gpu_samples=Vec::new();if gpu_needed{if gpu_query.is_none(){gpu_query=Some(Pdh::new(&[r"\GPU Engine(*)\Utilization Percentage"]));adapters=gpu_adapters(current==1);}else if tick%15==0||current==1&&old_page!=1{let mut updated=gpu_adapters(current==1&&old_page!=1);for a in &mut updated{if a.feature.is_empty(){if let Some(old)=adapters.iter().find(|old|old.luid==a.luid){a.feature=old.feature.clone();}}}adapters=updated;}if let Some(gq)=&gpu_query{gq.collect();gpu_samples=gq.array(0);}}else{gpu_query=None;}let gpu_by_pid=if gpu_previous{process_gpu_usage(&adapters,&gpu_samples)}else{HashMap::new()};gpu_previous=gpu_needed&&!gpu_samples.is_empty();let (procs,process_list_valid)=processes(&mut prev,cores,&mut history,&gpu_by_pid);let cpu=system_cpu.sample(cores);let (perf_info,used,mem_total,commit,commit_total)=system_memory();let mem_pct=used.zip(mem_total).filter(|(_,t)|*t>0).map(|(v,t)|v as f64/t as f64*100.0);let metrics=vec![Metric{name:"CPU".into(),detail:cpu_name.clone(),value:cpu,max:100.0,color:rgb(47,166,218),..Default::default()},Metric{name:"Memory".into(),detail:String::new(),value:mem_pct,max:100.0,color:rgb(132,157,226),..Default::default()}];if current==6&&(old_page!=6||tick%3==0){svc=services();}if current==3&&(old_page!=3||tick%3==0){starts=startup();}old_page=current;let mut snap=Snapshot{processes:procs,process_list_valid,services:if current==6{svc.clone()}else{vec![]},startup:if current==3{starts.clone()}else{vec![]},history:if current==2{history.values().cloned().collect()}else{vec![]},cpu,mem_used:used,mem_total,commit,commit_total,perf_info,uptime:GetTickCount64()/1000,cores:(cores>0).then_some(cores),metrics,performance:HashMap::new(),cpu_name:cpu_name.clone()};if current==1{if performance.is_none(){performance=Some(perf::Collector::new());}if let Some(p)=&mut performance{p.fill(&mut snap,&adapters,&gpu_samples);}}else{performance=None;}match tx.try_send(snap){Err(TrySendError::Disconnected(_))=>{save_history(&history,&since);break},_=>{}}if saved.elapsed().as_secs()>=15{save_history(&history,&since);saved=Instant::now();}tick=tick.wrapping_add(1);let ms=speed.load(Ordering::Relaxed);if ms==u32::MAX{save_history(&history,&since);break}std::thread::sleep(std::time::Duration::from_millis(ms.max(250) as u64).saturating_sub(cycle_start.elapsed()).max(std::time::Duration::from_millis(25)));}}}
pub unsafe fn restart_service(name:&str)->Result<(),u32>{service_action(name,false)?;let manager=OpenSCManagerW(null(),null(),1);if manager==0{return Err(GetLastError())}let h=OpenServiceW(manager,wide(name).as_ptr(),4);if h==0{let e=GetLastError();CloseServiceHandle(manager);return Err(e)}let mut status=ServiceStatus::default();let mut result=Err(1460);for _ in 0..60{if QueryServiceStatus(h,&mut status)==0{result=Err(GetLastError());break}if status.state==1{result=Ok(());break}std::thread::sleep(std::time::Duration::from_millis(500));}CloseServiceHandle(h);CloseServiceHandle(manager);result?;service_action(name,true)}

// DXGI provides adapter identity independently of volatile PDH engine instances.
#[derive(Clone,Debug,Default)] struct GpuAdapter { luid:(u32,u32), name:String, dedicated:u64,shared:u64,feature:String }
#[repr(C)] struct Guid { a:u32,b:u16,c:u16,d:[u8;8] }
#[repr(C)] struct AdapterDesc1 { description:[u16;128], vendor:u32,device:u32,subsystem:u32,revision:u32, dedicated_video:usize,dedicated_system:usize,shared_system:usize,luid_low:u32,luid_high:i32,flags:u32 }
#[link(name="dxgi")] extern "system" { fn CreateDXGIFactory1(iid:*const Guid,out:*mut *mut std::ffi::c_void)->i32; }
type ComPtr=*mut std::ffi::c_void;
unsafe fn slot(p:ComPtr,i:usize)->*const std::ffi::c_void { let table=*(p as *const *const *const std::ffi::c_void);*table.add(i) }
unsafe fn release(p:ComPtr){if !p.is_null(){let f:unsafe extern "system" fn(ComPtr)->u32=std::mem::transmute(slot(p,2));f(p);}}
unsafe fn gpu_adapters(detailed:bool)->Vec<GpuAdapter>{
 let iid=Guid{a:0x770aae78,b:0xf26f,c:0x4dba,d:[0xa8,0x29,0x25,0x3c,0x83,0xd1,0xb3,0x87]};let mut factory:ComPtr=null_mut();let mut result=Vec::new();
 if CreateDXGIFactory1(&iid,&mut factory)<0||factory.is_null(){return result}
 let enumerate:unsafe extern "system" fn(ComPtr,u32,*mut ComPtr)->i32=std::mem::transmute(slot(factory,12));
 let mut seen=HashSet::new();for i in 0..64{let mut adapter:ComPtr=null_mut();if enumerate(factory,i,&mut adapter)<0||adapter.is_null(){break}let describe:unsafe extern "system" fn(ComPtr,*mut AdapterDesc1)->i32=std::mem::transmute(slot(adapter,10));let mut desc:AdapterDesc1=zeroed();if describe(adapter,&mut desc)>=0&&desc.flags&3==0{let luid=(desc.luid_high as u32,desc.luid_low);let name=from_wide(&desc.description);if !name.is_empty()&&!name.eq_ignore_ascii_case("Microsoft Basic Render Driver")&&seen.insert(luid){result.push(GpuAdapter{luid,name,dedicated:desc.dedicated_video as u64,shared:desc.shared_system as u64,feature:if detailed{perf::feature_level(adapter)}else{String::new()}});}}release(adapter);}release(factory);result
}
fn engine_identity(n:&str)->Option<((u32,u32),u32,u32)>{let (_,tail)=n.split_once("luid_")?;let mut p=tail.split('_');let hi=u32::from_str_radix(p.next()?.trim_start_matches("0x"),16).ok()?;let lo=u32::from_str_radix(p.next()?.trim_start_matches("0x"),16).ok()?;if p.next()? != "phys"{return None}let phys=p.next()?.parse().ok()?;if p.next()? != "eng"{return None}let engine=p.next()?.parse().ok()?;Some(((hi,lo),phys,engine))}
fn gpu_usage(adapters:&[GpuAdapter],samples:&[(String,f64)])->HashMap<(u32,u32),f64>{let known:HashSet<_>=adapters.iter().map(|a|a.luid).collect();let mut engines=HashMap::<((u32,u32),u32,u32),f64>::new();for(n,v)in samples{if let Some(id)=engine_identity(n){if known.contains(&id.0)&&v.is_finite()&&*v>=0.0{*engines.entry(id).or_default()+=v;}}}let mut out=HashMap::<(u32,u32),f64>::new();for((luid,_,_),v)in engines{let entry=out.entry(luid).or_default();*entry=entry.max(v.min(100.0));}out}
#[cfg(test)] mod gpu_tests{use super::*;#[test]fn no_phantom_adapters(){let a=GpuAdapter{luid:(0,0x1234),name:"Real GPU".into(),..Default::default()};let samples=vec![("pid_1_luid_0x00000000_0x00001234_phys_0_eng_0_engtype_3D".into(),12.0),("pid_2_luid_0x00000000_0x00001234_phys_0_eng_0_engtype_3D".into(),20.0),("pid_1_luid_0x00000000_0x00001234_phys_0_eng_1_engtype_Copy".into(),10.0),("pid_4_luid_0x00000000_0x00009999_phys_0_eng_0_engtype_3D".into(),90.0)];let u=gpu_usage(&[a],&samples);assert_eq!(u.len(),1);assert_eq!(u.get(&(0,0x1234)),Some(&32.0));}#[test]fn invalid_counter(){assert!(engine_identity("garbage").is_none());}#[test]fn adapter_abi(){if size_of::<usize>()==8{assert_eq!(size_of::<AdapterDesc1>(),312);}}}

fn command_image(command:&str)->String{let t=command.trim();if let Some(q)=t.strip_prefix('"'){return q.split('"').next().unwrap_or(q).to_owned()}let lower=t.to_ascii_lowercase();for suffix in [".lnk",".exe",".com",".bat",".cmd",".url"]{if let Some(i)=lower.find(suffix){let end=i+suffix.len();if t.as_bytes().get(end).map(|b|b.is_ascii_whitespace()).unwrap_or(true){return t[..end].to_owned()}}}t.split_whitespace().next().unwrap_or("").to_owned()}
fn startup_icon(command:&str)->String{unsafe{let input=wide(command);let required=ExpandEnvironmentStringsW(input.as_ptr(),null_mut(),0);if required==0||required>32768{return command_image(command)}let mut buf=vec![0u16;required as usize];let n=ExpandEnvironmentStringsW(input.as_ptr(),buf.as_mut_ptr(),buf.len()as u32);if n>0&&(n as usize)<=buf.len(){command_image(&from_wide(&buf))}else{command_image(command)}}}

#[cfg(test)] mod startup_icon_tests{use super::*;#[test]fn paths(){assert_eq!(command_image(r#""C:\Program Files\Demo\demo.exe" --silent"#),r"C:\Program Files\Demo\demo.exe");assert_eq!(command_image(r"C:\Program Files\Demo\demo.exe --silent"),r"C:\Program Files\Demo\demo.exe");assert_eq!(command_image(r"C:\Startup\Demo app.lnk"),r"C:\Startup\Demo app.lnk");}}

// PDH names identify a PID, not a creation time. Only attach to a process whose
// creation identity survived consecutive process scans. No matching sample => None.
fn process_gpu_usage(adapters:&[GpuAdapter],samples:&[(String,f64)])->HashMap<u32,f64>{
 let known:HashSet<_>=adapters.iter().map(|a|a.luid).collect();let mut result=HashMap::<u32,f64>::new();
 for (name,value) in samples{let Some(pid)=name.strip_prefix("pid_").and_then(|v|v.split('_').next()).and_then(|v|v.parse::<u32>().ok())else{continue};let Some((luid,_,_))=engine_identity(name)else{continue};if known.contains(&luid)&&value.is_finite()&&*value>=0.0{let v=result.entry(pid).or_insert(*value);*v=v.max(*value);}}
 result
}
#[cfg(test)] mod measurement_tests{use super::*;#[test]fn missing_not_zero(){assert_eq!(delta(Some(1),None),None);assert_eq!(delta(Some(1),Some(2)),None);assert_eq!(delta(Some(1),Some(1)),Some(0));let mut x=None;accumulate(&mut x,None);assert_eq!(x,None);accumulate(&mut x,Some(0));assert_eq!(x,Some(0));}}

#[cfg(test)] mod process_gpu_tests{use super::*;#[test]fn only_measured_known_samples(){let adapters=[GpuAdapter{luid:(0,1),name:"GPU".into(),..Default::default()}];let samples=vec![("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(),0.0),("pid_11_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(),-1.0),("pid_12_luid_0x0_0x2_phys_0_eng_0_engtype_3D".into(),33.0)];let u=process_gpu_usage(&adapters,&samples);assert_eq!(u.get(&10),Some(&0.0));assert!(!u.contains_key(&11));assert!(!u.contains_key(&12));assert!(!u.contains_key(&13));}}

#[cfg(test)] mod cpu_ram_tests{use super::*;
 #[test]fn normalized_cpu(){assert_eq!(process_cpu(Some(10_000_000),1.0,8),Some(12.5));assert_eq!(process_cpu(Some(80_000_000),1.0,8),Some(100.0));assert_eq!(process_cpu(Some(0),1.0,8),Some(0.0));assert_eq!(process_cpu(None,1.0,8),None);assert_eq!(process_cpu(Some(1),0.0,8),None);assert_eq!(process_cpu(Some(1),1.0,0),None);assert_eq!(process_cpu(Some(20_000_000),2.0,8),Some(12.5));}
 #[test]fn memory_abi(){if size_of::<usize>()==8{assert_eq!(size_of::<ProcessMemoryEx2>(),96);assert_eq!(size_of::<PerfInfo>(),104);assert_eq!(std::mem::offset_of!(ProcessMemoryEx2,private_ws),80);}}
 #[test]fn native_memory_snapshot(){unsafe{let (_,used,total,commit,limit)=system_memory();assert!(used.zip(total).is_some_and(|(u,t)|t>0&&u<=t));if let Some((c,l))=commit.zip(limit){assert!(c<=l);}}}
}
