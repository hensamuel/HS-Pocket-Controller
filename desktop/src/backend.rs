use crate::protocol::State;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum Profile { #[default] Native, Xbox360 }
impl Profile {
    pub fn parse(s:&str)->Result<Self,String>{match s{"native"=>Ok(Self::Native),"xbox360"=>Ok(Self::Xbox360),_=>Err("Perfil inválido: use native ou xbox360".into())}}
    pub fn id(self)->&'static str{match self{Self::Native=>"native",Self::Xbox360=>"xbox360"}}
    pub fn label(self)->&'static str{match self{Self::Native=>"HS Pocket Controller",Self::Xbox360=>"Compatibilidade Xbox 360"}}
    pub fn device_name(self)->&'static str{match self{Self::Native=>"HS Pocket Controller",Self::Xbox360=>"Microsoft X-Box 360 pad"}}
}
pub fn diagnose(profile:Profile)->String {
    #[cfg(target_os="linux")] {
        use std::{fs,path::Path};
        let access=fs::OpenOptions::new().write(true).open("/dev/uinput").is_ok();
        let mut result=format!("/dev/uinput: {}",if access{"gravável"}else{"sem acesso"});
        if let Ok(entries)=fs::read_dir("/sys/class/input") {
            for entry in entries.flatten() {
                let name=entry.file_name();
                if !name.to_string_lossy().starts_with("event"){continue;}
                if fs::read_to_string(entry.path().join("device/name")).ok().is_some_and(|n|n.trim()==profile.device_name()){
                    let path=Path::new("/dev/input").join(name);
                    let readable=fs::File::open(&path).is_ok();
                    let dev=fs::read_to_string(entry.path().join("dev")).unwrap_or_default();
                    let properties=fs::read_to_string(format!("/run/udev/data/c{}",dev.trim())).unwrap_or_default();
                    let joystick=properties.lines().any(|l|l=="E:ID_INPUT_JOYSTICK=1");
                    result.push_str(&format!("\n{}: {} · udev joystick: {}",path.display(),if readable{"legível"}else{"sem acesso"},if joystick{"sim"}else{"não confirmado"}));
                }
            }
        }
        if !result.contains('\n'){result.push_str("\nGamepad não encontrado; inicie o receptor sem --dry-run.");}
        result
    }
    #[cfg(not(target_os="linux"))] {let _=profile; "Diagnóstico de dispositivos disponível no Linux; no Windows, confira o controle em joy.cpl.".into()}
}

pub trait Backend {
    fn update(&mut self,state:State)->Result<(),String>;
    fn mouse(&mut self,_dx:i16,_dy:i16)->Result<(),String>{Err("Mouse relativo ainda não disponível nesta plataforma".into())}
}
struct Diagnostic;
impl Backend for Diagnostic { fn update(&mut self,_:State)->Result<(),String>{Ok(())} fn mouse(&mut self,_:i16,_:i16)->Result<(),String>{Ok(())} }
pub fn create(dry:bool,profile:Profile)->Result<Box<dyn Backend>,String>{
    if dry {return Ok(Box::new(Diagnostic));}
    #[cfg(target_os="linux")] {return linux::create(profile);}
    #[cfg(target_os="windows")] {let _=profile;return windows::create();}
    #[cfg(not(any(target_os="linux",target_os="windows")))] {Err("Controle virtual ainda não implementado nesta plataforma. Use --dry-run.".into())}
}
#[cfg(target_os="linux")]
mod linux {
    use super::*;
    use evdev::{InputId,BusType,AbsInfo,AbsoluteAxisCode as Axis,AttributeSet,EventType,InputEvent,KeyCode,RelativeAxisCode,UinputAbsSetup,uinput::VirtualDevice};
    const NATIVE_KEYS:[KeyCode;11]=[KeyCode::BTN_SOUTH,KeyCode::BTN_EAST,KeyCode::BTN_WEST,KeyCode::BTN_NORTH,KeyCode::BTN_TL,KeyCode::BTN_TR,KeyCode::BTN_SELECT,KeyCode::BTN_START,KeyCode::BTN_MODE,KeyCode::BTN_THUMBL,KeyCode::BTN_THUMBR];
    fn keys(profile:Profile)->[KeyCode;11]{
        let mut keys=NATIVE_KEYS;
        // O xpad usa os aliases BTN_X (NORTH) e BTN_Y (WEST) por compatibilidade histórica.
        if profile==Profile::Xbox360{keys.swap(2,3);}
        keys
    }
    const AXES:[Axis;8]=[Axis::ABS_X,Axis::ABS_Y,Axis::ABS_RX,Axis::ABS_RY,Axis::ABS_Z,Axis::ABS_RZ,Axis::ABS_HAT0X,Axis::ABS_HAT0Y];
    struct Pad { dev:VirtualDevice, last:Option<State>, keys:[KeyCode;11], mouse:Result<VirtualDevice,String> }
    fn create_mouse()->Result<VirtualDevice,String>{
        let mut axes=AttributeSet::<RelativeAxisCode>::new();axes.insert(RelativeAxisCode::REL_X);axes.insert(RelativeAxisCode::REL_Y);
        let mut keys=AttributeSet::<KeyCode>::new();keys.insert(KeyCode::BTN_LEFT);keys.insert(KeyCode::BTN_RIGHT);
        VirtualDevice::builder().and_then(|b|b.name("HS Pocket Controller Mouse")
            .input_id(InputId::new(BusType::BUS_VIRTUAL,0x1234,0x5679,0x0111))
            .with_keys(&keys)).and_then(|b|b.with_relative_axes(&axes)).and_then(|b|b.build())
            .map_err(|e|format!("Mouse virtual: {e}"))
    }
    pub fn create(profile:Profile)->Result<Box<dyn Backend>,String>{
        let codes=keys(profile);
        let mut keys=AttributeSet::<KeyCode>::new(); for k in codes {keys.insert(k);}
        let id=match profile{
            Profile::Native=>InputId::new(BusType::BUS_USB,0x1234,0x5678,0x0111),
            Profile::Xbox360=>InputId::new(BusType::BUS_USB,0x045e,0x028e,0x0114),
        };
        let mut builder=VirtualDevice::builder().map_err(|e|format!("/dev/uinput: {e}"))?.name(profile.device_name()).input_id(id).with_keys(&keys).map_err(|e|e.to_string())?;
        for (i,axis) in AXES.iter().enumerate(){let (min,max)=if i<4 {(-32767,32767)}else if i<6{(0,255)}else{(-1,1)};builder=builder.with_absolute_axis(&UinputAbsSetup::new(*axis,AbsInfo::new(0,min,max,0,0,0))).map_err(|e|e.to_string())?;}
        let mut pad=Pad{dev:builder.build().map_err(|e|e.to_string())?,last:None,keys:codes,mouse:create_mouse()};pad.update(State::default())?;Ok(Box::new(pad))
    }
    impl Backend for Pad {
        fn mouse(&mut self,dx:i16,dy:i16)->Result<(),String>{
            let dev=self.mouse.as_mut().map_err(|e|e.clone())?;
            dev.emit(&[InputEvent::new(EventType::RELATIVE.0,RelativeAxisCode::REL_X.0,dx as i32),
                InputEvent::new(EventType::RELATIVE.0,RelativeAxisCode::REL_Y.0,dy as i32)]).map_err(|e|e.to_string())
        }
        fn update(&mut self,s:State)->Result<(),String>{
            if self.last==Some(s){return Ok(());}
            let mut events=Vec::with_capacity(19);
            for (i,k) in self.keys.iter().enumerate(){events.push(InputEvent::new(EventType::KEY.0,k.0,s.pressed(i) as i32));}
            let h=s.hat();let v=[s.axes[0] as i32,s.axes[1] as i32,s.axes[2] as i32,s.axes[3] as i32,s.triggers[0] as i32,s.triggers[1] as i32,h[0],h[1]];
            for (i,a) in AXES.iter().enumerate(){events.push(InputEvent::new(EventType::ABSOLUTE.0,a.0,v[i]));}
            self.dev.emit(&events).map_err(|e|e.to_string())?;self.last=Some(s);Ok(())
        }
    }
    impl Drop for Pad{fn drop(&mut self){let _=self.update(State::default());}}
    #[cfg(test)] mod tests {
        use super::*;
        #[test] fn xbox_layout(){
            let native=keys(Profile::Native);let xbox=keys(Profile::Xbox360);
            assert_eq!(native[2],KeyCode::BTN_WEST);
            assert_eq!(xbox[2],KeyCode::BTN_NORTH);
            assert_eq!(xbox[3],KeyCode::BTN_WEST);
            for i in [0,1,4,5,6,7,8,9,10]{assert_eq!(native[i],xbox[i]);}
        }
    }
}

// Backend legado experimental. Nenhum driver é instalado pelo HPC.
#[cfg(target_os="windows")]
mod windows {
    use super::*;
    use vigem_client::{Client,Xbox360Wired,TargetId,XGamepad,XButtons};
    struct Pad {target:Xbox360Wired<Client>}
    pub fn create()->Result<Box<dyn Backend>,String>{
        let client=Client::connect().map_err(|e|format!("ViGEmBus indisponível: {e:?}; use --dry-run"))?;
        let mut target=Xbox360Wired::new(client,TargetId::XBOX360_WIRED);
        target.plugin().map_err(|e|format!("ViGEm: {e:?}"))?;
        target.wait_ready().map_err(|e|format!("ViGEm: {e:?}"))?;
        Ok(Box::new(Pad{target}))
    }
    impl Backend for Pad {
        fn update(&mut self,s:State)->Result<(),String>{
            let map:[u16;11]=[0x1000,0x2000,0x4000,0x8000,0x0100,0x0200,0x0020,0x0010,0x0400,0x0040,0x0080];
            let mut bits=0u16;for (i,b) in map.iter().enumerate(){if s.pressed(i){bits|=*b;}}
            let h=s.hat();if h[0]<0{bits|=4;}if h[0]>0{bits|=8;}if h[1]<0{bits|=1;}if h[1]>0{bits|=2;}
            self.target.update(&XGamepad{buttons:XButtons{raw:bits},left_trigger:s.triggers[0],right_trigger:s.triggers[1],thumb_lx:s.axes[0],thumb_ly:-s.axes[1],thumb_rx:s.axes[2],thumb_ry:-s.axes[3]}).map_err(|e|format!("ViGEm: {e:?}"))
        }
    }
    impl Drop for Pad{fn drop(&mut self){let _=self.update(State::default());}}
}
