use crate::{backend,protocol::{self,State}};
use std::{io::{Read,Write},net::{TcpListener,TcpStream},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::{Duration,Instant}};
#[derive(Clone,Debug)]
pub struct Info {pub message:String,pub peer:Option<String>,pub state:State,pub packets:u64}
impl Default for Info{fn default()->Self{Self{message:"Iniciando…".into(),peer:None,state:State::default(),packets:0}}}
pub type Shared=Arc<Mutex<Info>>;
fn set(shared:&Shared,message:String,peer:Option<String>){if let Ok(mut x)=shared.lock(){x.message=message;x.peer=peer;x.state=State::default();}}
fn read_deadline(s:&mut TcpStream, buf:&mut [u8],timeout:Duration,stop:&AtomicBool)->Result<(),String>{
    let deadline=Instant::now()+timeout;let mut n=0;
    while n<buf.len(){if stop.load(Ordering::Relaxed) || Instant::now()>=deadline{return Err("Tempo de comunicação excedido".into());}
        s.set_read_timeout(Some(deadline.saturating_duration_since(Instant::now()).min(Duration::from_millis(100)).max(Duration::from_millis(1)))).map_err(|e|e.to_string())?;
        match s.read(&mut buf[n..]){Ok(0)=>return Err("Celular desconectado".into()),Ok(k)=>n+=k,Err(e) if matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut|std::io::ErrorKind::Interrupted)=>{},Err(e)=>return Err(e.to_string())}
    }Ok(())
}
fn session(mut s:TcpStream,token:&[u8;32],shared:&Shared,stop:&AtomicBool,pad:&mut dyn backend::Backend)->Result<(),String>{
    s.set_nodelay(true).map_err(|e|e.to_string())?;s.set_write_timeout(Some(Duration::from_secs(1))).map_err(|e|e.to_string())?;
    let challenge=protocol::random()?;let mut hello=b"HPC2".to_vec();hello.extend(challenge);s.write_all(&hello).map_err(|e|e.to_string())?;
    let mut client_random=[0;32];read_deadline(&mut s,&mut client_random,Duration::from_secs(3),stop)?;
    let mut challenge=challenge.to_vec();challenge.extend(client_random);
    let rx=protocol::key(token,&challenge,"client");let tx=protocol::key(token,&challenge,"server");let mut packet=[0;32];
    read_deadline(&mut s,&mut packet,Duration::from_secs(3),stop)?;
    if protocol::crypt(&rx,0,&packet,false)?!=vec![0;16]{return Err("Handshake inválido".into());}
    s.write_all(&protocol::crypt(&tx,0,&[1],true)?).map_err(|e|e.to_string())?;
    set(shared,"Controle conectado".into(),s.peer_addr().ok().map(|a|a.to_string()));let mut seq=1u64;
    while !stop.load(Ordering::Relaxed){read_deadline(&mut s,&mut packet,Duration::from_millis(2000),stop)?;
        let state=State::decode(&protocol::crypt(&rx,seq,&packet,false)?)?;seq=seq.checked_add(1).ok_or("Contador esgotado")?;
        pad.update(state)?;if let Ok(mut x)=shared.lock(){x.state=state;x.packets+=1;}
    }Ok(())
}
pub fn run(bind:&str, token:[u8;32],dry:bool,shared:Shared,stop:Arc<AtomicBool>)->Result<(),String>{
    let listener=TcpListener::bind(bind).map_err(|e|format!("Falha ao abrir {bind}: {e}"))?;listener.set_nonblocking(true).map_err(|e|e.to_string())?;
    let mut pad=backend::create(dry)?;set(&shared,format!("Aguardando celular em {bind}"),None);
    while !stop.load(Ordering::Relaxed){match listener.accept(){
        Ok((s,_))=>{let res=session(s,&token,&shared,&stop,&mut *pad);pad.update(State::default())?;set(&shared,format!("Aguardando · {}",res.err().unwrap_or_else(||"Sessão encerrada".into())),None);}
        Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(30)),Err(e)=>return Err(e.to_string())}}
    pad.update(State::default())?;set(&shared,"Receptor parado".into(),None);Ok(())
}
