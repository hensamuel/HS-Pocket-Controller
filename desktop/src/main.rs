mod protocol;mod backend;mod server;
use std::{sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::Duration,net::UdpSocket};
fn local_ip()->String{UdpSocket::bind("0.0.0.0:0").and_then(|s|{s.connect("192.0.2.1:9")?;s.local_addr()}).map(|a|a.ip().to_string()).unwrap_or_else(|_|"Verifique com ip -br addr".into())}
struct Receiver {info:server::Shared,stop:Arc<AtomicBool>,worker:Option<thread::JoinHandle<()>>,token:String,bind:String,dry:bool}
impl Receiver {
    fn new(bind:String,dry:bool)->Self{Self{info:Arc::new(Mutex::new(server::Info::default())),stop:Arc::new(AtomicBool::new(false)),worker:None,token:String::new(),bind,dry}}
    fn start(&mut self)->Result<(),String>{let token=protocol::random()?;self.token=protocol::hex(&token);self.stop=Arc::new(AtomicBool::new(false));let stop=self.stop.clone();let info=self.info.clone();let bind=self.bind.clone();let dry=self.dry;
        self.worker=Some(thread::spawn(move||{if let Err(e)=server::run(&bind,token,dry,info.clone(),stop){if let Ok(mut i)=info.lock(){i.message=e;i.peer=None;i.state=Default::default();}}}));Ok(())}
    fn stop(&mut self){self.stop.store(true,Ordering::Relaxed);if let Some(w)=self.worker.take(){let _=w.join();}}
}
impl Drop for Receiver{fn drop(&mut self){self.stop();}}
#[cfg(feature="gui")]
impl eframe::App for Receiver {
    fn update(&mut self,ctx:&eframe::egui::Context,_:&mut eframe::Frame){use eframe::egui;ctx.request_repaint_after(Duration::from_millis(50));let info=self.info.lock().unwrap().clone();let active=self.worker.as_ref().is_some_and(|w|!w.is_finished());
        egui::CentralPanel::default().show(ctx,|ui|{ui.heading("HS Pocket Controller");ui.label("v0.2.1-dev · Receptor");ui.separator();ui.label(format!("Modo: {}",if self.dry{"Diagnóstico (sem injeção)"}else{"Gamepad virtual"}));ui.label(format!("IP sugerido: {}",local_ip()));ui.label(format!("Escuta: {}",self.bind));ui.label("Chave de conexão (mantenha em segredo):");ui.monospace(&self.token);if ui.button("Copiar chave").clicked(){ctx.copy_text(self.token.clone());}
            ui.horizontal(|ui|{if ui.add_enabled(active,egui::Button::new("Parar receptor")).clicked(){self.stop();}if ui.add_enabled(!active,egui::Button::new("Iniciar / nova chave")).clicked(){self.stop();if let Err(e)=self.start(){self.info.lock().unwrap().message=e;}}});
            ui.separator();ui.label(&info.message);ui.label(format!("Dispositivo: {}",info.peer.as_deref().unwrap_or("Nenhum")));ui.label(format!("Pacotes: {}",info.packets));ui.label(format!("Intervalo: {} ms · Máx: {} ms · Pausas: {}",info.gap_ms,info.max_gap_ms,info.failsafes));ui.label(format!("Botões: {:04x}",info.state.buttons));
            for (i,name) in ["LX","LY","RX","RY"].iter().enumerate(){ui.add(egui::ProgressBar::new((info.state.axes[i] as f32/32767.0+1.0)/2.0).text(format!("{name}: {}",info.state.axes[i])));}
            ui.label(format!("LT: {} · RT: {}",info.state.triggers[0],info.state.triggers[1]));ui.separator();ui.label("USB: adb reverse tcp:47620 tcp:47620; IP 127.0.0.1 no celular.");
        });}
}
fn main(){let mut bind="127.0.0.1:47620".to_string();let mut dry=false;let mut cli=false;let mut args=std::env::args().skip(1);while let Some(a)=args.next(){match a.as_str(){"--bind"=>bind=args.next().expect("Informe IP:porta"),"--dry-run"=>dry=true,"--cli"=>cli=true,"--help"=>{println!("HPC --bind IP:porta --dry-run --cli\nPara Wi-Fi: --bind 0.0.0.0:47620");return},_=>{eprintln!("Opção inválida: {a}");std::process::exit(2)}}}
    let mut receiver=Receiver::new(bind,dry);receiver.start().unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(1)});
    #[cfg(feature="gui")] if !cli {let options=eframe::NativeOptions{viewport:eframe::egui::ViewportBuilder::default().with_inner_size([560.0,590.0]),..Default::default()};if let Err(e)=eframe::run_native("HS Pocket Controller",options,Box::new(move|_|Ok(Box::new(receiver)))){eprintln!("{e}");}return;}
    let _=cli;println!("IP sugerido: {}\nEscuta: {}\nChave: {}",local_ip(),receiver.bind,receiver.token);let mut last=String::new();loop{thread::sleep(Duration::from_millis(200));let info=receiver.info.lock().unwrap().clone();if info.message!=last{println!("{}",info.message);last=info.message;}if receiver.worker.as_ref().is_some_and(|w|w.is_finished()){std::process::exit(1);}}
}
