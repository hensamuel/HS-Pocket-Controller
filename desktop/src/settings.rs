use crate::{backend::Profile,identity};
use std::{fs,net::SocketAddr,path::PathBuf,io::Write};
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Settings {pub bind:String,pub profile:Profile}
impl Default for Settings{fn default()->Self{Self{bind:"127.0.0.1:47620".into(),profile:Profile::Native}}}
fn path()->Result<PathBuf,String>{Ok(identity::path()?.with_file_name("receiver.conf"))}
impl Settings {
    fn parse(raw:&str)->Result<Self,String>{
        let mut s=Self::default();
        for line in raw.lines(){match line.split_once('='){
            Some(("bind",v))=>{v.parse::<SocketAddr>().map_err(|_|"Endereço de escuta inválido")?;s.bind=v.into();},
            Some(("profile",v))=>s.profile=Profile::parse(v)?,
            _=>{}
        }}Ok(s)
    }
    pub fn load()->Result<Self,String>{match fs::read_to_string(path()?){Ok(raw)=>Self::parse(&raw),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(Self::default()),Err(e)=>Err(e.to_string())}}
    pub fn save(&self)->Result<(),String>{
        let path=path()?;fs::create_dir_all(path.parent().unwrap()).map_err(|e|e.to_string())?;
        let temp=path.with_extension(format!("{}.tmp",crate::protocol::hex(&crate::protocol::random()?[..8])));
        let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e|e.to_string())?;
        let res=write!(f,"bind={}\nprofile={}\n",self.bind,self.profile.id()).and_then(|_|f.sync_all());
        drop(f);
        if let Err(e)=res.and_then(|_|fs::rename(&temp,&path)){let _=fs::remove_file(&temp);return Err(e.to_string());}Ok(())
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test] fn defaults_local(){assert_eq!(Settings::default().bind,"127.0.0.1:47620");}
    #[test] fn parse_config(){let s=Settings::parse("bind=0.0.0.0:47620\nprofile=xbox360\n").unwrap();assert_eq!(s.profile,Profile::Xbox360);assert_eq!(s.bind,"0.0.0.0:47620");assert!(Settings::parse("bind=invalido").is_err());}
}
