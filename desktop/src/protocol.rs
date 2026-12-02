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
// HPC2 extension: bit 15 marks one-shot relative mouse deltas in the RX/RY slots.
pub fn decode_frame(data:&[u8])->Result<(State,[i16;2]),String>{
    if data.len()!=16{return Err("Estado inválido".into());}
    if data[2]&0x80==0{return Ok((State::decode(data)?,[0,0]));}
    let mut normal:[u8;16]=data.try_into().unwrap();
    normal[2]&=0x7f;
    let dx=i16::from_be_bytes([normal[8],normal[9]]);
    let dy=i16::from_be_bytes([normal[10],normal[11]]);
    if dx==i16::MIN || dy==i16::MIN{return Err("Deslocamento de mouse inválido".into());}
    normal[8..12].fill(0);
    Ok((State::decode(&normal)?,[dx,dy]))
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
    #[test] fn relative_mouse(){
        let mut b=[0;16];b[2]=0x80;b[3]=1;
        b[8..10].copy_from_slice(&123i16.to_be_bytes());b[10..12].copy_from_slice(&(-45i16).to_be_bytes());
        let (s,m)=decode_frame(&b).unwrap();assert_eq!(s.buttons,1);assert_eq!(s.axes,[0;4]);assert_eq!(m,[123,-45]);
        assert!(State::decode(&b).is_err());b[8..10].copy_from_slice(&i16::MIN.to_be_bytes());assert!(decode_frame(&b).is_err());
        assert_eq!(decode_frame(&[0;16]).unwrap(),(State::default(),[0,0]));
    }
    #[test] fn dpad(){let s=State{buttons:(1<<11)|(1<<14),..Default::default()};assert_eq!(s.hat(),[1,-1]);}
}
