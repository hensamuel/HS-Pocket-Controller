use crate::{backend,protocol::{self,State}};
use std::{io::{Read,Write},net::{TcpListener,TcpStream},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::{Duration,Instant}};
const FAILSAFE:Duration=Duration::from_millis(350);
const DISCONNECT:Duration=Duration::from_secs(5);
const POLL:Duration=Duration::from_millis(25);
#[derive(Clone,Debug)]
pub struct Info {pub message:String,pub peer:Option<String>,pub state:State,pub packets:u64,pub gap_ms:u64,pub max_gap_ms:u64,pub failsafes:u64,pub mouse_events:u64}
impl Default for Info{fn default()->Self{Self{message:"Iniciando…".into(),peer:None,state:State::default(),packets:0,gap_ms:0,max_gap_ms:0,failsafes:0,mouse_events:0}}}
pub type Shared=Arc<Mutex<Info>>;
fn set(shared:&Shared,message:String,peer:Option<String>){if let Ok(mut x)=shared.lock(){x.message=message;x.peer=peer;x.state=State::default();}}
fn transient(e:&std::io::Error)->bool{matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut|std::io::ErrorKind::Interrupted)}
fn read_deadline(s:&mut TcpStream, buf:&mut [u8],timeout:Duration,stop:&AtomicBool)->Result<(),String>{
    let deadline=Instant::now()+timeout;let mut n=0;
    while n<buf.len(){if stop.load(Ordering::Relaxed) || Instant::now()>=deadline{return Err("Tempo de autenticação excedido".into());}
        match s.read(&mut buf[n..]){Ok(0)=>return Err("Celular desconectado".into()),Ok(k)=>n+=k,Err(e) if transient(&e)=>{},Err(e)=>return Err(e.to_string())}
    }Ok(())
}
// Preserva bytes parciais entre timeouts; só um pacote autenticado renova a atividade.
fn receive(s:&mut TcpStream,rx:&[u8;32],shared:&Shared,stop:&AtomicBool,pad:&mut dyn backend::Backend)->Result<(),String>{
    let mut seq=1u64;let mut packet=[0;32];let mut filled=0;
    let mut last=Instant::now();let mut neutralized=false;
    // Depois de uma pausa, exige estado neutro antes de voltar a injetar entradas.
    let mut require_neutral=false;
    while !stop.load(Ordering::Relaxed){
        let elapsed=last.elapsed();
        if elapsed>=DISCONNECT{return Err(format!("Tempo de comunicação excedido ({} ms)",elapsed.as_millis()));}
        if elapsed>=FAILSAFE && !neutralized{
            pad.update(State::default())?;neutralized=true;require_neutral=true;
            if let Ok(mut x)=shared.lock(){x.state=State::default();x.failsafes+=1;x.message="Comunicação interrompida · entradas liberadas".into();}
            eprintln!("[HPC] Pausa de {} ms; entradas neutralizadas",elapsed.as_millis());
        }
        match s.read(&mut packet[filled..]){
            Ok(0)=>return Err("Celular desconectado".into()),
            Ok(n)=>filled+=n,
            Err(e) if transient(&e)=>continue,
            Err(e)=>return Err(e.to_string()),
        }
        if filled!=packet.len(){continue;}
        let (state,motion)=protocol::decode_frame(&protocol::crypt(rx,seq,&packet,false)?)?;
        seq=seq.checked_add(1).ok_or("Contador esgotado")?;filled=0;
        let gap=last.elapsed().as_millis() as u64;last=Instant::now();
        // Não reaplicar estados antigos enfileirados pelo transporte após uma pausa.
        if require_neutral && state==State::default() && motion==[0,0]{require_neutral=false;}
        let applied=if require_neutral{State::default()}else{state};
        pad.update(applied)?;
        let moving=!require_neutral && motion!=[0,0];
        if moving{pad.mouse(motion[0],motion[1])?;}
        neutralized=false;
        if let Ok(mut x)=shared.lock(){x.state=applied;x.packets+=1;if moving{x.mouse_events+=1;}x.gap_ms=gap;x.max_gap_ms=x.max_gap_ms.max(gap);x.message=if require_neutral{"Solte os controles para retomar".into()}else{"Controle conectado".into()};}
    }Ok(())
}
fn session(mut s:TcpStream,token:&[u8;32],shared:&Shared,stop:&AtomicBool,pad:&mut dyn backend::Backend)->Result<(),String>{
    s.set_nodelay(true).map_err(|e|e.to_string())?;s.set_read_timeout(Some(POLL)).map_err(|e|e.to_string())?;
    s.set_write_timeout(Some(Duration::from_secs(1))).map_err(|e|e.to_string())?;
    let challenge=protocol::random()?;let mut hello=b"HPC2".to_vec();hello.extend(challenge);s.write_all(&hello).map_err(|e|e.to_string())?;
    let mut client_random=[0;32];read_deadline(&mut s,&mut client_random,Duration::from_secs(3),stop)?;
    let mut challenge=challenge.to_vec();challenge.extend(client_random);
    let rx=protocol::key(token,&challenge,"client");let tx=protocol::key(token,&challenge,"server");let mut packet=[0;32];
    read_deadline(&mut s,&mut packet,Duration::from_secs(3),stop)?;
    if protocol::crypt(&rx,0,&packet,false)?!=vec![0;16]{return Err("Handshake inválido".into());}
    s.write_all(&protocol::crypt(&tx,0,&[1],true)?).map_err(|e|e.to_string())?;
    set(shared,"Controle conectado".into(),s.peer_addr().ok().map(|a|a.to_string()));
    receive(&mut s,&rx,shared,stop,pad)
}
pub fn run(bind:&str, token:[u8;32],dry:bool,profile:backend::Profile,shared:Shared,stop:Arc<AtomicBool>)->Result<(),String>{
    let listener=TcpListener::bind(bind).map_err(|e|format!("Falha ao abrir {bind}: {e}"))?;listener.set_nonblocking(true).map_err(|e|e.to_string())?;
    let mut pad=backend::create(dry,profile)?;set(&shared,format!("Aguardando celular em {bind}"),None);
    while !stop.load(Ordering::Relaxed){match listener.accept(){
        Ok((s,addr))=>{let res=session(s,&token,&shared,&stop,&mut *pad);pad.update(State::default())?;let reason=res.err().unwrap_or_else(||"Sessão encerrada".into());eprintln!("[HPC] {addr}: {reason}");set(&shared,format!("Aguardando · {reason}"),None);}
        Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(30)),Err(e)=>return Err(e.to_string())}}
    pad.update(State::default())?;set(&shared,"Receptor parado".into(),None);Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Mock;
    impl backend::Backend for Mock {fn update(&mut self,_:State)->Result<(),String>{Ok(())}}
    fn wait_until(mut test:impl FnMut()->bool){let deadline=Instant::now()+Duration::from_secs(3);while !test(){assert!(Instant::now()<deadline,"Estado esperado não chegou");thread::sleep(Duration::from_millis(10));}}
    #[test]
    fn mouse_once_then_heartbeat(){
        struct MouseMock(Arc<Mutex<Vec<[i16;2]>>>);
        impl backend::Backend for MouseMock{
            fn update(&mut self,_:State)->Result<(),String>{Ok(())}
            fn mouse(&mut self,x:i16,y:i16)->Result<(),String>{self.0.lock().unwrap().push([x,y]);Ok(())}
        }
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();
        let shared:Shared=Arc::new(Mutex::new(Info::default()));let stop=Arc::new(AtomicBool::new(false));
        let motions=Arc::new(Mutex::new(Vec::new()));let received=motions.clone();
        let info=shared.clone();let end=stop.clone();let key=[3;32];
        let worker=thread::spawn(move||{let(mut s,_)=listener.accept().unwrap();s.set_read_timeout(Some(POLL)).unwrap();receive(&mut s,&key,&info,&end,&mut MouseMock(received))});
        let mut client=TcpStream::connect(addr).unwrap();let mut frame=[0;16];frame[2]=0x80;frame[3]=1;
        frame[8..10].copy_from_slice(&12i16.to_be_bytes());frame[10..12].copy_from_slice(&(-8i16).to_be_bytes());
        client.write_all(&protocol::crypt(&key,1,&frame,true).unwrap()).unwrap();
        frame[2]=0;frame[8..12].fill(0);
        for seq in 2..=4{client.write_all(&protocol::crypt(&key,seq,&frame,true).unwrap()).unwrap();}
        wait_until(||shared.lock().unwrap().packets==4);
        assert_eq!(*motions.lock().unwrap(),vec![[12,-8]]);
        assert_eq!(shared.lock().unwrap().state.axes,[0;4]);assert_eq!(shared.lock().unwrap().state.buttons,1);
        stop.store(true,Ordering::Relaxed);assert!(worker.join().unwrap().is_ok());
    }
    #[test]
    fn partial_frame_failsafe_and_recovery(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();
        let shared:Shared=Arc::new(Mutex::new(Info::default()));let stop=Arc::new(AtomicBool::new(false));
        let info=shared.clone();let end=stop.clone();let key=[3;32];
        let worker=thread::spawn(move||{let(mut s,_)=listener.accept().unwrap();s.set_read_timeout(Some(POLL)).unwrap();receive(&mut s,&key,&info,&end,&mut Mock)});
        let mut client=TcpStream::connect(addr).unwrap();
        let mut pressed=[0;16];pressed[3]=1;
        let frame=protocol::crypt(&key,1,&pressed,true).unwrap();client.write_all(&frame).unwrap();
        wait_until(||shared.lock().unwrap().state.buttons==1);
        let frame=protocol::crypt(&key,2,&pressed,true).unwrap();client.write_all(&frame[..7]).unwrap();
        wait_until(||shared.lock().unwrap().failsafes==1);
        assert_eq!(shared.lock().unwrap().state,State::default());
        client.write_all(&frame[7..]).unwrap();wait_until(||shared.lock().unwrap().packets==2);
        assert_eq!(shared.lock().unwrap().state,State::default());
        client.write_all(&protocol::crypt(&key,3,&[0;16],true).unwrap()).unwrap();
        client.write_all(&protocol::crypt(&key,4,&pressed,true).unwrap()).unwrap();
        wait_until(||shared.lock().unwrap().state.buttons==1);
        stop.store(true,Ordering::Relaxed);assert!(worker.join().unwrap().is_ok());
    }
}
