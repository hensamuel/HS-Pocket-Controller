mod protocol;mod backend;mod server;mod identity;mod settings;
use backend::Profile;
use std::{sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread,time::Duration,net::{UdpSocket,SocketAddr}};
fn local_ip()->String{UdpSocket::bind("0.0.0.0:0").and_then(|s|{s.connect("192.0.2.1:9")?;s.local_addr()}).map(|a|a.ip().to_string()).unwrap_or_else(|_|"Verifique com ip -br addr".into())}
struct Receiver {info:server::Shared,stop:Arc<AtomicBool>,worker:Option<thread::JoinHandle<()>>,token:[u8;32],bind:String,dry:bool,ip:String,show_pairing:bool,profile:Profile,diagnostic:String,settings_error:String}
impl Receiver {
    fn new(bind:String,dry:bool,profile:Profile)->Result<Self,String>{Ok(Self{info:Arc::new(Mutex::new(server::Info::default())),stop:Arc::new(AtomicBool::new(false)),worker:None,token:identity::load()?,bind,dry,ip:local_ip(),show_pairing:false,profile,diagnostic:String::new(),settings_error:String::new()})}
    fn start(&mut self){self.show_pairing=false;self.ip=local_ip();self.stop=Arc::new(AtomicBool::new(false));let stop=self.stop.clone();let info=self.info.clone();let bind=self.bind.clone();let dry=self.dry;let token=self.token;let profile=self.profile;self.diagnostic.clear();
        self.worker=Some(thread::spawn(move||{if let Err(e)=server::run(&bind,token,dry,profile,info.clone(),stop){if let Ok(mut i)=info.lock(){i.message=e;i.peer=None;i.state=Default::default();}}}));}
    fn stop(&mut self){self.show_pairing=false;self.stop.store(true,Ordering::Relaxed);if let Some(w)=self.worker.take(){let _=w.join();}}
    fn save_settings(&mut self){self.settings_error=settings::Settings{bind:self.bind.clone(),profile:self.profile}.save().err().unwrap_or_default();}
    fn pair_uri(&self)->Option<String>{let addr:SocketAddr=self.bind.parse().ok()?;let host=if addr.ip().is_unspecified(){self.ip.clone()}else{addr.ip().to_string()};host.parse::<std::net::IpAddr>().ok()?;Some(format!("hpc://pair?host={host}&port={}&key={}",addr.port(),protocol::hex(&self.token)))}
}
impl Drop for Receiver{fn drop(&mut self){self.stop();}}
#[cfg(feature="gui")]
fn qr(ui:&mut eframe::egui::Ui,uri:&str){use eframe::egui::{self,Color32,Rect,Pos2,Vec2};
    match qrcode::QrCode::new(uri.as_bytes()){Ok(code)=>{let n=code.width();let scale=(ui.available_width().min(280.0)/(n+8) as f32).floor().max(1.0);let side=scale*(n+8) as f32;let (rect,_)=ui.allocate_exact_size(Vec2::splat(side),egui::Sense::hover());let p=ui.painter();p.rect_filled(rect,0.0,Color32::WHITE);for y in 0..n{for x in 0..n{if code[(x,y)]==qrcode::Color::Dark{let start=Pos2::new(rect.min.x+(x+4) as f32*scale,rect.min.y+(y+4) as f32*scale);p.rect_filled(Rect::from_min_size(start,Vec2::splat(scale)),0.0,Color32::BLACK);}}}},Err(_)=>{ui.label("Não foi possível gerar o QR Code");}}
}
#[cfg(feature="gui")]
impl eframe::App for Receiver {
    fn update(&mut self,ctx:&eframe::egui::Context,_:&mut eframe::Frame){use eframe::egui;ctx.request_repaint_after(Duration::from_millis(100));let info=self.info.lock().unwrap().clone();let active=self.worker.as_ref().is_some_and(|w|!w.is_finished());
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{
            ui.heading("HS Pocket Controller");ui.label("v0.3.0-dev · Receptor");ui.separator();
            ui.label(format!("Modo: {}",if self.dry{"Diagnóstico (sem injeção)"}else{"Gamepad virtual"}));
            ui.label(format!("Escuta: {} · IP local: {}",self.bind,self.ip));
            ui.horizontal(|ui|{
                if ui.add_enabled(active,egui::Button::new("Parar")).clicked(){self.stop();}
                if ui.add_enabled(!active,egui::Button::new("Iniciar")).clicked(){self.stop();self.start();}
                if ui.button("Ativar Wi-Fi").clicked(){self.stop();self.bind="0.0.0.0:47620".into();self.save_settings();self.start();}
                if ui.button("Somente ADB").clicked(){self.stop();self.bind="127.0.0.1:47620".into();self.save_settings();self.start();}
            });
            #[cfg(target_os="linux")] {
                let mut selected=self.profile;
                egui::ComboBox::from_label("Perfil do gamepad").selected_text(selected.label()).show_ui(ui,|ui|{
                    ui.selectable_value(&mut selected,Profile::Native,Profile::Native.label());
                    ui.selectable_value(&mut selected,Profile::Xbox360,Profile::Xbox360.label());
                });
                if selected!=self.profile {self.stop();self.profile=selected;self.save_settings();if active{self.start();}}
                ui.label("Trocar o perfil recria o gamepad. Reinicie o jogo se necessário.");
            }
            #[cfg(target_os="windows")] ui.label("Perfil Windows: Xbox 360 (ViGEmBus experimental)");
            if !self.settings_error.is_empty(){ui.label(format!("Configuração não salva: {}",self.settings_error));}
            ui.collapsing("Diagnóstico do controle",|ui|{
                if ui.button("Verificar dispositivos").clicked(){self.diagnostic=backend::diagnose(self.profile);}
                ui.label(&self.diagnostic);
            });
            if ui.add_enabled(active,egui::Button::new(if self.show_pairing{"Ocultar pareamento"}else{"Parear celular"})).clicked(){self.show_pairing=!self.show_pairing;}
            if self.show_pairing && info.peer.is_some(){self.show_pairing=false;}
            if self.show_pairing {
                ui.label("Escaneie apenas com um celular de confiança. Não compartilhe o QR.");
                if let Some(uri)=self.pair_uri(){qr(ui,&uri);}else{ui.label("Endereço indisponível; confira a rede.");}
                if self.bind.starts_with("127."){ui.label("ADB: adb reverse tcp:47620 tcp:47620");}
                ui.collapsing("Pareamento manual (avançado)",|ui|{ui.monospace(protocol::hex(&self.token));if ui.button("Copiar chave").clicked(){ctx.copy_text(protocol::hex(&self.token));}});
            }
            ui.collapsing("Segurança",|ui|{ui.label("A chave é persistente. Revogar desconecta o celular e invalida todos os pareamentos anteriores.");if ui.button("Revogar todos os pareamentos").clicked(){self.stop();match identity::rotate(){Ok(key)=>{self.token=key;self.start();},Err(e)=>{self.info.lock().unwrap().message=e;}}}});
            ui.separator();ui.label(&info.message);ui.label(format!("Dispositivo: {}",info.peer.as_deref().unwrap_or("Nenhum")));
            ui.label(format!("Pacotes: {} · Eventos de mouse: {}",info.packets,info.mouse_events));ui.label(format!("Intervalo: {} ms · Máx: {} ms · Pausas: {}",info.gap_ms,info.max_gap_ms,info.failsafes));ui.label(format!("Botões: {:04x}",info.state.buttons));
            for (i,name) in ["LX","LY","RX","RY"].iter().enumerate(){ui.add(egui::ProgressBar::new((info.state.axes[i] as f32/32767.0+1.0)/2.0).text(format!("{name}: {}",info.state.axes[i])));}
            ui.label(format!("LT: {} · RT: {}",info.state.triggers[0],info.state.triggers[1]));
        });});}
}
fn main(){let saved=settings::Settings::load().unwrap_or_else(|e|{eprintln!("Configuração ignorada: {e}");settings::Settings::default()});let mut bind=saved.bind;let mut profile=saved.profile;let mut dry=false;let mut cli=false;let mut args=std::env::args().skip(1);while let Some(a)=args.next(){match a.as_str(){"--bind"=>bind=args.next().expect("Informe IP:porta"),"--profile"=>{profile=Profile::parse(&args.next().unwrap_or_default()).unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(2)});},"--dry-run"=>dry=true,"--cli"=>cli=true,"--help"=>{println!("HPC --bind IP:porta --profile native|xbox360 --dry-run --cli");return},_=>{eprintln!("Opção inválida: {a}");std::process::exit(2)}}}
    let mut receiver=Receiver::new(bind,dry,profile).unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(1)});receiver.start();
    #[cfg(feature="gui")] if !cli {let options=eframe::NativeOptions{viewport:eframe::egui::ViewportBuilder::default().with_inner_size([620.0,640.0]),..Default::default()};if let Err(e)=eframe::run_native("HS Pocket Controller",options,Box::new(move|_|Ok(Box::new(receiver)))){eprintln!("{e}");}return;}
    let _=cli;println!("IP sugerido: {}\nEscuta: {}\nChave (não compartilhe): {}",receiver.ip,receiver.bind,protocol::hex(&receiver.token));let mut last=String::new();loop{thread::sleep(Duration::from_millis(200));let info=receiver.info.lock().unwrap().clone();if info.message!=last{println!("{}",info.message);last=info.message;}if receiver.worker.as_ref().is_some_and(|w|w.is_finished()){std::process::exit(1);}}
}
