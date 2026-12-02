"""Teste de regressão: reconexão e descarte de entrada antiga."""
import pathlib, socket, struct, subprocess, tempfile, hmac, hashlib
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from test_integration import exact, nonce, ROOT, SRC

def handshake(s):
    s.settimeout(10)
    challenge=bytes([2])*32
    s.sendall(b'HPC2'+challenge)
    challenge+=exact(s,32)
    key=lambda d:hmac.new(bytes([1])*32,challenge+b'HPC2/'+d,hashlib.sha256).digest()
    rx=AESGCM(key(b'client'))
    tx=AESGCM(key(b'server'))
    assert rx.decrypt(nonce(0),exact(s,32),None)==bytes(16)
    s.sendall(tx.encrypt(nonce(0),b'\x01',None))
    return rx

def main():
    with tempfile.TemporaryDirectory() as tmp, socket.socket() as listener:
        jar=pathlib.Path(tmp)/'reconnect.jar'
        subprocess.run(['kotlinc',str(SRC/'Protocol.kt'),str(SRC/'Connection.kt'),str(SRC/'InputQueue.kt'),str(ROOT/'tests/ConnectionReconnectTest.kt'),'-include-runtime','-d',str(jar)],check=True)
        listener.bind(('127.0.0.1',0));listener.listen();listener.settimeout(15)
        proc=subprocess.Popen(['java','-jar',str(jar),str(listener.getsockname()[1])])
        try:
            with listener.accept()[0] as s:
                rx=handshake(s)
                seq=1
                while True:
                    state=struct.unpack('>Ihhhhhh',rx.decrypt(nonce(seq),exact(s,32),None));seq+=1
                    if state[0]==1:break
                # Força erro de escrita no cliente.
                s.setsockopt(socket.SOL_SOCKET,socket.SO_LINGER,struct.pack('ii',1,0))
            with listener.accept()[0] as s:
                rx=handshake(s);seq=1;states=[]
                try:
                    while True:
                        states.append(struct.unpack('>Ihhhhhh',rx.decrypt(nonce(seq),exact(s,32),None)));seq+=1
                except EOFError:pass
                assert states and states[0]==(0,0,0,0,0,0,0),states
                assert all(x[0]!=1 for x in states),states
                assert any(x[0]==2 for x in states),states
            assert proc.wait(timeout=5)==0
            print("Reconexão e descarte de entradas antigas: OK")
        finally:
            if proc.poll() is None:proc.kill();proc.wait()
if __name__=='__main__':main()
