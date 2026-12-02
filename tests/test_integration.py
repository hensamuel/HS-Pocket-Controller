"""Servidor de referência independente para validar o cliente Kotlin real.
Requer kotlinc, java e python-cryptography. Não substitui o teste Rust/Android."""
import socket, subprocess, tempfile, pathlib, hmac, hashlib, struct
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
ROOT=pathlib.Path(__file__).resolve().parents[1]
SRC=ROOT/'android/app/src/main/java/br/com/hspocketcontroller'
def exact(sock,n):
    data=b''
    while len(data)<n:
        chunk=sock.recv(n-len(data))
        if not chunk: raise EOFError()
        data+=chunk
    return data
def nonce(i): return bytes(4)+i.to_bytes(8,'big')
def main():
    with tempfile.TemporaryDirectory() as tmp, socket.socket() as listener:
        jar=pathlib.Path(tmp)/'test.jar'
        subprocess.run(['kotlinc',str(SRC/'Protocol.kt'),str(SRC/'Connection.kt'),str(SRC/'InputQueue.kt'),str(ROOT/'tests/ConnectionTest.kt'),'-include-runtime','-d',str(jar)],check=True)
        listener.bind(('127.0.0.1',0));listener.listen();listener.settimeout(8)
        proc=subprocess.Popen(['java','-jar',str(jar),str(listener.getsockname()[1])])
        try:
            with listener.accept()[0] as s:
                s.settimeout(5);challenge=bytes([2])*32;s.sendall(b'HPC2'+challenge);challenge+=exact(s,32)
                key=lambda d:hmac.new(bytes([1])*32,challenge+b'HPC2/'+d,hashlib.sha256).digest()
                rx=AESGCM(key(b'client'));tx=AESGCM(key(b'server'))
                assert rx.decrypt(nonce(0),exact(s,32),None)==bytes(16)
                s.sendall(tx.encrypt(nonce(0),b'\x01',None));seq=1;states=[]
                try:
                    while True:
                        states.append(struct.unpack('>Ihhhhhh',rx.decrypt(nonce(seq),exact(s,32),None)));seq+=1
                except EOFError: pass
                pressed=(1,2000,0,0,0,0,0);neutral=(0,0,0,0,0,0,0)
                assert pressed in states and neutral in states[states.index(pressed)+1:], states
                assert len(states)>=3
                motion=[v for v in states if v[0]&0x8000]
                assert motion and sum(v[3] for v in motion)==15 and sum(v[4] for v in motion)==-6,motion
                assert all(v[0]==0x8001 and v[1]==2000 for v in motion),motion
                assert states[-1]==neutral,states
                print("Mouse relativo: deslocamento único, sem repetição no heartbeat")
            assert proc.wait(timeout=5)==0
            print(f'Integração: autenticação, {len(states)} pacotes, pressão/soltura e heartbeat OK')
        finally:
            if proc.poll() is None: proc.kill();proc.wait()
if __name__=='__main__':main()
