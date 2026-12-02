use std::{fs::{self,OpenOptions},io::{Read,Write},path::PathBuf};
use crate::protocol;
pub(crate) fn path()->Result<PathBuf,String>{
    let base=if cfg!(windows){std::env::var_os("APPDATA").map(PathBuf::from)}else{std::env::var_os("XDG_CONFIG_HOME").filter(|v|!v.is_empty()).map(PathBuf::from).or_else(||std::env::var_os("HOME").map(|h|PathBuf::from(h).join(".config")))};
    Ok(base.ok_or("Diretório de configuração indisponível")?.join("hs-pocket-controller").join("pairing.key"))
}
fn read(path:&std::path::Path)->Result<[u8;32],String>{
    let mut f=fs::File::open(path).map_err(|e|e.to_string())?;
    #[cfg(unix)] {use std::os::unix::fs::PermissionsExt;if f.metadata().map_err(|e|e.to_string())?.permissions().mode()&0o077!=0{return Err("Permissões inseguras da chave; use chmod 600 no arquivo de pareamento".into());}}
    let mut key=[0;32];f.read_exact(&mut key).map_err(|e|e.to_string())?;
    let mut extra=[0];if f.read(&mut extra).map_err(|e|e.to_string())?!=0{return Err("Arquivo de pareamento inválido".into());}Ok(key)
}
fn write_new(path:&std::path::Path,key:&[u8;32])->Result<(),String>{
    let mut opts=OpenOptions::new();opts.write(true).create_new(true);
    #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt;opts.mode(0o600);}
    let mut f=opts.open(path).map_err(|e|e.to_string())?;
    if let Err(e)=f.write_all(key).and_then(|_|f.sync_all()){drop(f);let _=fs::remove_file(path);return Err(e.to_string());}Ok(())
}
pub fn load()->Result<[u8;32],String>{
    let path=path()?;fs::create_dir_all(path.parent().unwrap()).map_err(|e|e.to_string())?;
    if path.exists(){return read(&path)}
    let key=protocol::random()?;write_new(&path,&key)?;Ok(key)
}
pub fn rotate()->Result<[u8;32],String>{
    let path=path()?;let key=protocol::random()?;
    let tmp=path.with_extension(format!("{}.tmp",protocol::hex(&protocol::random()?[..8])));
    write_new(&tmp,&key)?;
    if let Err(e)=fs::rename(&tmp,&path){let _=fs::remove_file(&tmp);return Err(e.to_string());}Ok(key)
}
