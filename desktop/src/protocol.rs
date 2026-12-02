use aes_gcm::{aead::{Aead, KeyInit}, Aes256Gcm, Nonce};
use hmac::{Hmac, Mac};
use sha2::Sha256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State { pub buttons: u32, pub axes: [i16; 4], pub triggers: [u8; 2] }
impl State {
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        if data.len()!=16 { return Err("Estado inválido".into()); }
        let buttons=u32::from_be_bytes(data[0..4].try_into().unwrap());
        let word=|i:usize| i16::from_be_bytes([data[i],data[i+1]]);
        let axes=[word(4),word(6),word(8),word(10)];
        let lt=word(12); let rt=word(14);
        if buttons & !0x7fff != 0 || axes.contains(&i16::MIN) || !(0..=255).contains(&lt) || !(0..=255).contains(&rt) { return Err("Entrada fora dos limites".into()); }
        Ok(Self {buttons,axes,triggers:[lt as u8,rt as u8]})
    }
    pub fn pressed(&self, bit: usize) -> bool { self.buttons & (1<<bit) != 0 }
    pub fn hat(&self) -> [i32;2] { [self.pressed(14) as i32-self.pressed(13) as i32,self.pressed(12) as i32-self.pressed(11) as i32] }
}
pub fn key(token: &[u8;32], challenge:&[u8], direction:&str) -> [u8;32] {
    let mut mac=<Hmac<Sha256> as Mac>::new_from_slice(token).unwrap();
    mac.update(challenge); mac.update(format!("HPC2/{direction}").as_bytes());
    mac.finalize().into_bytes().into()
}
pub fn crypt(key:&[u8;32], seq:u64, data:&[u8], encrypt:bool) -> Result<Vec<u8>,String> {
    let cipher=Aes256Gcm::new_from_slice(key).map_err(|_|"Chave inválida")?;
    let mut nonce=[0u8;12]; nonce[4..].copy_from_slice(&seq.to_be_bytes());
    let n=Nonce::from_slice(&nonce);
    (if encrypt {cipher.encrypt(n,data)} else {cipher.decrypt(n,data)}).map_err(|_|"Autenticação inválida".into())
}
pub fn random() -> Result<[u8;32],String> { let mut bytes=[0;32]; getrandom::getrandom(&mut bytes).map_err(|e|e.to_string())?; Ok(bytes) }
pub fn hex(bytes:&[u8]) -> String { bytes.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("") }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn neutral(){assert_eq!(State::decode(&[0;16]).unwrap(),State::default());}
    #[test] fn invalid(){let mut b=[0;16];b[12]=1;assert!(State::decode(&b).is_err());b[12]=0;b[0]=1;assert!(State::decode(&b).is_err());}
    #[test] fn crypto(){let t=[1;32];let c=[2;64];let k=key(&t,&c,"client");let packet=crypt(&k,1,&[0;16],true).unwrap();assert_eq!(crypt(&k,1,&packet,false).unwrap(),vec![0;16]);assert!(crypt(&k,2,&packet,false).is_err());assert!(crypt(&key(&t,&c,"server"),1,&packet,false).is_err());}
    #[test] fn kotlin_vector(){let k=key(&[1;32],&[2;64],"client");assert_eq!(hex(&k),"728fd5383fc88cce3b4ce6af5dec297c3fd14199c081081213d045df6f2bf008");let s=[0,0,0x40,0x21,0x7f,0xff,0x80,1,0,0x0c,0xff,0xde,0,0xff,0,0x11];assert_eq!(hex(&crypt(&k,1,&s,true).unwrap()),"916e4b38c52aa1aab68b51197a12aa977ccbc8df2480539630cdf846f8e020c2");}
    #[test] fn dpad(){let s=State{buttons:(1<<11)|(1<<14),..Default::default()};assert_eq!(s.hat(),[1,-1]);}
}
