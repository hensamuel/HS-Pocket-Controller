#!/usr/bin/env python3
"""Gera o wrapper Gradle oficial usando uma distribuição com SHA-256 fixo."""
import hashlib, os, pathlib, shutil, subprocess, tempfile, urllib.request, zipfile
ROOT = pathlib.Path(__file__).resolve().parents[1]
ANDROID = ROOT / 'android'
VERSION = '8.11.1'
SHA = 'f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6'

def main():
    if (ANDROID/'gradle/wrapper/gradle-wrapper.jar').is_file() and (ANDROID/'gradlew').is_file():
        print('Wrapper já disponível.'); return
    env=os.environ.copy()
    jdk=pathlib.Path('/usr/lib/jvm/java-17-openjdk')
    if jdk.exists(): env['JAVA_HOME']=str(jdk);env['PATH']=str(jdk/'bin')+os.pathsep+env['PATH']
    with tempfile.TemporaryDirectory(prefix='hpc-gradle-') as tmp:
        d=pathlib.Path(tmp); archive=d/'gradle.zip'
        print('Baixando Gradle oficial e verificando SHA-256…',flush=True)
        urllib.request.urlretrieve(f'https://services.gradle.org/distributions/gradle-{VERSION}-bin.zip',archive)
        with archive.open('rb') as f: digest=hashlib.file_digest(f,'sha256').hexdigest()
        if digest!=SHA: raise RuntimeError('Checksum incorreto; download rejeitado')
        with zipfile.ZipFile(archive) as z: z.extractall(d)
        gradle=d/f'gradle-{VERSION}'/'bin'/('gradle.bat' if os.name=='nt' else 'gradle')
        if os.name!='nt': gradle.chmod(0o755)
        temp=d/'wrapper-project';temp.mkdir();(temp/'settings.gradle').write_text("rootProject.name = 'hpc-wrapper'\n")
        subprocess.run([str(gradle),'--no-daemon','wrapper','--gradle-version',VERSION,'--distribution-type','bin','--gradle-distribution-sha256-sum',SHA],cwd=temp,env=env,check=True)
        for name in ['gradlew','gradlew.bat','gradle/wrapper/gradle-wrapper.jar']:
            shutil.copy2(temp/name,ANDROID/name)
        if os.name!='nt': (ANDROID/'gradlew').chmod(0o755)
    print('Wrapper pronto. Abra a pasta android no Android Studio.')
if __name__=='__main__': main()
