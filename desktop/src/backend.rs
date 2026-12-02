use crate::protocol::State;
pub trait Backend { fn update(&mut self,state:State)->Result<(),String>; }
struct Diagnostic;
impl Backend for Diagnostic { fn update(&mut self,_:State)->Result<(),String>{Ok(())} }
pub fn create(dry:bool)->Result<Box<dyn Backend>,String>{
    if dry {return Ok(Box::new(Diagnostic));}
    #[cfg(target_os="linux")] {return linux::create();}
    #[cfg(target_os="windows")] {return windows::create();}
    #[cfg(not(any(target_os="linux",target_os="windows")))] {Err("Controle virtual ainda não implementado nesta plataforma. Use --dry-run.".into())}
}
#[cfg(target_os="linux")]
mod linux {
    use super::*;
    use evdev::{AbsInfo,AbsoluteAxisCode as Axis,AttributeSet,EventType,InputEvent,KeyCode,UinputAbsSetup,uinput::VirtualDevice};
    const KEYS:[KeyCode;11]=[KeyCode::BTN_SOUTH,KeyCode::BTN_EAST,KeyCode::BTN_WEST,KeyCode::BTN_NORTH,KeyCode::BTN_TL,KeyCode::BTN_TR,KeyCode::BTN_SELECT,KeyCode::BTN_START,KeyCode::BTN_MODE,KeyCode::BTN_THUMBL,KeyCode::BTN_THUMBR];
    const AXES:[Axis;8]=[Axis::ABS_X,Axis::ABS_Y,Axis::ABS_RX,Axis::ABS_RY,Axis::ABS_Z,Axis::ABS_RZ,Axis::ABS_HAT0X,Axis::ABS_HAT0Y];
    struct Pad { dev:VirtualDevice, last:Option<State> }
    pub fn create()->Result<Box<dyn Backend>,String>{
        let mut keys=AttributeSet::<KeyCode>::new(); for k in KEYS {keys.insert(k);}
        let mut builder=VirtualDevice::builder().map_err(|e|format!("/dev/uinput: {e}"))?.name("HS Pocket Controller").with_keys(&keys).map_err(|e|e.to_string())?;
        for (i,axis) in AXES.iter().enumerate(){let (min,max)=if i<4 {(-32767,32767)}else if i<6{(0,255)}else{(-1,1)};builder=builder.with_absolute_axis(&UinputAbsSetup::new(*axis,AbsInfo::new(0,min,max,0,0,0))).map_err(|e|e.to_string())?;}
        let mut pad=Pad{dev:builder.build().map_err(|e|e.to_string())?,last:None};pad.update(State::default())?;Ok(Box::new(pad))
    }
    impl Backend for Pad {
        fn update(&mut self,s:State)->Result<(),String>{
            if self.last==Some(s){return Ok(());}
            let mut events=Vec::with_capacity(19);
            for (i,k) in KEYS.iter().enumerate(){events.push(InputEvent::new(EventType::KEY.0,k.0,s.pressed(i) as i32));}
            let h=s.hat();let v=[s.axes[0] as i32,s.axes[1] as i32,s.axes[2] as i32,s.axes[3] as i32,s.triggers[0] as i32,s.triggers[1] as i32,h[0],h[1]];
            for (i,a) in AXES.iter().enumerate(){events.push(InputEvent::new(EventType::ABSOLUTE.0,a.0,v[i]));}
            self.dev.emit(&events).map_err(|e|e.to_string())?;self.last=Some(s);Ok(())
        }
    }
    impl Drop for Pad{fn drop(&mut self){let _=self.update(State::default());}}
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
