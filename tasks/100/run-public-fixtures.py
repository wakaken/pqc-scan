"""Fixed owned middleware fixtures. Never executes scan inputs or KB commands."""
from pathlib import Path
import datetime
import hashlib
import json
import subprocess
import sys
import time
import uuid

ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / 'tasks/100/fixtures-public-guidance'
OUT = ROOT / 'tasks/100/evidence/20261208-public-guidance-01'
ENVS = {r['id']: r for r in json.loads((OUT/'environments.json').read_text())}
SHA = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()


class Lab:
    def __init__(self, family, tag):
        self.family, self.tag = family, tag
        self.name = 'pqc-public-example-' + uuid.uuid4().hex[:12]
        self.commands, self.extra = [], []
        self.inputs = {str(p.relative_to(ROOT)): SHA(p) for p in sorted(FIX.rglob('*')) if p.is_file()}
        self.inputs[str(Path(__file__).relative_to(ROOT))] = SHA(Path(__file__))
        for p in [OUT/'environments.json',OUT/'comparison-environments.json',OUT/'source-index-v3.json',OUT/'fixture-contracts.json',ROOT/'target/task099-environment/haproxy-3.2.6.tar.gz',ROOT/'target/task099-environment/openssh-9.2p1.tar.gz']:
            self.inputs[str(p.relative_to(ROOT))]=SHA(p)
        self.started = datetime.datetime.now(datetime.timezone.utc).isoformat()

    def host(self, argv, expected=0, input=None, timeout=20):
        try:
            r = subprocess.run(argv, input=input, capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired as exc:
            r = subprocess.CompletedProcess(argv,124,exc.stdout or b'',exc.stderr or b'')
        self.commands.append(dict(argv=argv, case=getattr(self,'case','setup'),exit=r.returncode, expected=expected,
                                  stdin=None if input is None else input.decode(),
                                  stdinSha256=None if input is None else hashlib.sha256(input).hexdigest(),
                                  stdout=r.stdout.decode(errors='replace'), stderr=r.stderr.decode(errors='replace')))
        assert r.returncode == expected, f'{argv[:3]}: expected {expected}, got {r.returncode}: {r.stderr.decode()[:1500]}'
        return r

    def start(self):
        args = ['docker','run','-d','--pull=never','--name',self.name,'--network=none',
                '--cpus=1','--memory=384m','--pids-limit=128','--cap-drop=ALL',
                '--security-opt=no-new-privileges','--user=0','--tmpfs','/tmp:rw,exec,size=64m',
                '--tmpfs','/run:rw,size=4m','--label','pqc.task=100',
                '-v',str(FIX)+':/fixtures:ro','--entrypoint','sh']
        if self.family != 'openssh':
            args += ['--read-only']
        if self.family in ['nginx','apache','openssh']:
            args += ['--cap-add=SETUID','--cap-add=SETGID','--cap-add=CHOWN']
        if self.family == 'openssh':
            args += ['--cap-add=SYS_CHROOT','--tmpfs','/root:rw,size=4m,mode=0700']
        self.host(args+[ENVS[self.family]['imageId'],'-c','exec sleep 600'])

    def cmd(self, *argv, expected=0, input=None, timeout=20):
        return self.host(['docker','exec','-i',self.name,*argv], expected, input, timeout)

    def peer_cmd(self, *argv, expected=0, input=None, timeout=20):
        return self.host(['docker','exec','-i',self.peer,*argv], expected, input, timeout)

    def start_peer(self):
        self.peer=self.name+'-peer';self.extra.append(self.peer)
        self.host(['docker','run','-d','--pull=never','--name',self.peer,
                   '--network=container:'+self.name,'--read-only','--cpus=1','--memory=128m',
                   '--pids-limit=32','--cap-drop=ALL','--security-opt=no-new-privileges',
                   '--tmpfs','/tmp:rw,size=16m','--label','pqc.task=100','--entrypoint','sh',
                   ENVS['nginx']['imageId'],'-c','exec sleep 600'])
        for name in ['peer','wrong']:
            self.peer_cmd('openssl','req','-x509','-newkey','rsa:2048','-nodes','-keyout',f'/tmp/{name}.key',
                          '-out',f'/tmp/{name}.pem','-days','1','-subj','/CN=localhost',
                          '-addext','subjectAltName=DNS:localhost',timeout=30)
        # Only public CA material crosses containers; private keys never leave tmpfs.
        origin_ca=self.peer_cmd('cat','/tmp/peer.pem').stdout.decode()
        self.put('/tmp/origin-ca.pem',origin_ca)
        front_ca=self.cmd('cat','/tmp/peer.pem').stdout
        self.peer_cmd('sh','-c','cat > /tmp/frontend-ca.pem',input=front_ca)
        self.peer_cmd('sh','-c','printf "PQC example response\\n" > /tmp/index.html')

    def origin(self,group):
        self.peer_cmd('sh','-c','cd /tmp; openssl s_server -accept 127.0.0.1:14444 -cert /tmp/peer.pem -key /tmp/peer.key -tls1_3 -groups "$1" -WWW -brief > /tmp/origin.log 2>&1 & echo $! > /tmp/origin.pid','pqc-example',group)
        time.sleep(.2)
        # Prove the exact origin is alive and serves the expected application
        # before any proxy rejection is attributed to trust/name/group policy.
        r=self.peer_cmd('openssl','s_client','-connect','127.0.0.1:14444','-servername','localhost','-CAfile','/tmp/peer.pem','-verify_hostname','localhost','-verify_return_error','-tls1_3','-groups',group,'-ign_eof','-brief',input=b'GET /index.html HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n',timeout=10)
        assert b'Verification: OK' in r.stderr and b'PQC example response' in r.stdout and group.lower().encode() in r.stderr.lower()

    def stop_origin(self):
        self.peer_cmd('sh','-c','kill "$(cat /tmp/origin.pid)"; sleep 0.1')

    def envoy_stats(self):
        return self.peer_cmd('bash','-c','exec 3<>/dev/tcp/127.0.0.1/19001; printf "GET /stats?filter=cluster.origin.ssl HTTP/1.1\\r\\nHost: localhost\\r\\nConnection: close\\r\\n\\r\\n" >&3; cat <&3',timeout=10).stdout.decode()

    def put(self, path, value):
        assert path.startswith('/tmp/')
        self.cmd('sh','-c','umask 077; cat > "$1"','pqc-example',path,input=value.encode())

    def background(self, argv, label):
        # Arguments are fixed owned commands, never scan/KB strings.
        self.cmd('sh','-c','"$@" > /tmp/'+label+'.log 2>&1 & echo $! > /tmp/'+label+'.pid', 'pqc-example',*argv)
        time.sleep(.2)

    def stop(self, label):
        self.cmd('sh','-c','kill "$(cat /tmp/'+label+'.pid)"; sleep 0.1')

    def provision_tls(self):
        if self.family!='envoy':
            self.cmd('openssl','list','-providers')
        for name in ['peer','wrong']:
            self.cmd('openssl','req','-x509','-newkey','rsa:2048','-nodes','-keyout',f'/tmp/{name}.key',
                     '-out',f'/tmp/{name}.pem','-days','1','-subj','/CN=localhost',
                     '-addext','subjectAltName=DNS:localhost',timeout=30)

    def tls_client(self, group, ca='peer', host='localhost', positive=True, needle=None, body_required=True):
        capath='/tmp/frontend-ca.pem' if hasattr(self,'peer') and ca=='peer' else '/tmp/'+ca+'.pem'
        argv=['openssl','s_client','-connect','127.0.0.1:14443','-servername','localhost',
              '-CAfile',capath,'-verify_hostname',host,'-verify_return_error',
              '-tls1_3','-groups',group,'-ign_eof','-brief']
        run=self.peer_cmd if hasattr(self,'peer') else self.cmd
        r=run(*argv,expected=0 if positive else 1,input=b'GET /index.html HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n',timeout=10)
        text=(r.stdout+r.stderr).decode()
        if positive:
            assert 'TLSv1.3' in text and 'Verification: OK' in text
            if body_required: assert 'PQC example response' in text
            assert group.lower() in text.lower(), 'No negotiated peer group observation'
        elif needle:
            assert needle.lower() in text.lower(), text
        return text

    def finish(self, error=None):
        cleanup_errors=[]
        for name in self.extra+[self.name]:
            try:
                self.host(['docker','rm','-f',name])
            except Exception as exc:
                cleanup_errors.append(str(exc))
        stable=all(SHA(ROOT/p)==h for p,h in self.inputs.items())
        result=dict(family=self.family,tag=self.tag,startedAt=self.started,
                    finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    environment=ENVS[self.family],inputs=self.inputs,inputsUnchanged=stable,
                    passed=error is None and stable and not cleanup_errors,error=error,
                    cleanupErrors=cleanup_errors,commands=self.commands)
        p=OUT/(self.tag+'.json')
        with p.open('x') as f: json.dump(result,f,indent=2); f.write('\n')
        print(self.tag, 'PASS' if result['passed'] else 'FAIL',flush=True)
        return result['passed']


def nginx(lab):
    lab.provision_tls()
    identity=lab.cmd('sh','-c','nginx -V 2>&1; openssl version; sha256sum /usr/sbin/nginx /usr/lib/aarch64-linux-gnu/libssl.so.3 /usr/lib/aarch64-linux-gnu/libcrypto.so.3').stdout
    assert b'nginx/1.28.1' in identity and b'OpenSSL 3.5.4' in identity
    for stage,group in [('before','X25519'),('after','X25519MLKEM768')]:
        lab.case='nginx-'+stage
        conf=(FIX/f'nginx-{stage}.conf').read_text()
        lab.put('/tmp/nginx.conf',conf)
        lab.cmd('nginx','-t','-c','/tmp/nginx.conf')
        lab.cmd('nginx','-T','-c','/tmp/nginx.conf')
        lab.background(['nginx','-c','/tmp/nginx.conf','-g','daemon off;'],'server')
        lab.tls_client(group)
        lab.tls_client('X25519' if stage=='after' else 'X25519MLKEM768',positive=False,needle='handshake failure')
        lab.tls_client(group,ca='wrong',positive=False,needle='self-signed certificate')
        lab.tls_client(group,host='wrong.invalid',positive=False,needle='hostname mismatch')
        lab.stop('server')
        for value in ['INVALID_GROUP','X25519Kyber768Draft00']:
            lab.put('/tmp/nginx.conf',conf.replace('Groups '+group,'Groups '+value))
            lab.cmd('nginx','-t','-c','/tmp/nginx.conf',expected=1)
        lab.put('/tmp/nginx.conf',conf.replace('ssl_conf_command','invalid_ssl_conf_command'))
        lab.cmd('nginx','-t','-c','/tmp/nginx.conf',expected=1)
    lab.case='nginx-inheritance-override'
    conf=(FIX/'nginx-after.conf').read_text().replace('http {','http {\n  ssl_conf_command Groups X25519MLKEM768;').replace('    ssl_conf_command Groups X25519MLKEM768;','    ssl_conf_command Groups X25519;')
    lab.put('/tmp/nginx.conf',conf);lab.cmd('nginx','-t','-c','/tmp/nginx.conf')
    lab.background(['nginx','-c','/tmp/nginx.conf','-g','daemon off;'],'server')
    lab.tls_client('X25519');lab.tls_client('X25519MLKEM768',positive=False,needle='handshake failure');lab.stop('server')
    lab.put('/tmp/nginx.conf',conf.replace('events {','events {\nssl_conf_command Groups X25519MLKEM768;'))
    lab.cmd('nginx','-t','-c','/tmp/nginx.conf',expected=1)
    lab.case='nginx-old-backend'
    old=json.loads((OUT/'comparison-environments.json').read_text())[0]
    name=lab.name+'-old';lab.extra.append(name)
    script='''set -eu
umask 077
nginx -V 2>&1
openssl version
openssl req -x509 -newkey rsa:2048 -nodes -keyout /tmp/peer.key -out /tmp/peer.pem -days 1 -subj /CN=localhost -addext subjectAltName=DNS:localhost
nginx -t -c /fixtures/nginx-after.conf
'''
    r=lab.host(['docker','run','-i','--pull=never','--name',name,'--network=none','--read-only','--cpus=1','--memory=128m','--pids-limit=32','--cap-drop=ALL','--tmpfs','/tmp:rw,size=16m','-v',str(FIX)+':/fixtures:ro','--entrypoint','sh',old['imageId'],'-s'],expected=1,input=script.encode(),timeout=30)
    assert b'SSL_CONF_cmd' in r.stderr and b'bad value' in r.stderr
    lab.cmd('sh','-c','sha256sum /usr/sbin/nginx /usr/lib/aarch64-linux-gnu/libssl.so.3 /usr/lib/aarch64-linux-gnu/libcrypto.so.3')


def ssh(lab):
    prefix='/opt/task091/openssh/'
    ssh,sshd,keygen=prefix+'bin/ssh',prefix+'sbin/sshd',prefix+'bin/ssh-keygen'
    lab.cmd(ssh,'-V');lab.cmd(sshd,'-V')
    lab.cmd('sh','-c','sha256sum /opt/task091/openssh/bin/ssh /opt/task091/openssh/sbin/sshd /opt/task091/openssh/libexec/sshd-session /opt/task091/openssh/libexec/sshd-auth; mkdir -p /run/sshd')
    # Only this disposable no-network container is changed. Password and empty-password
    # login stay disabled; public-key authentication needs an unlocked account.
    lab.cmd('passwd','-d','root');lab.cmd('passwd','-S','root')
    for name in ['host','user','stranger']:
        lab.cmd(keygen,'-q','-t','ed25519','-N','','-f','/tmp/'+name)
    lab.cmd('sh','-c','printf "[127.0.0.1]:12222 " > /tmp/known_hosts; cat /tmp/host.pub >> /tmp/known_hosts; mkdir -m 700 /root/.ssh; cp /tmp/user.pub /root/.ssh/authorized_keys; chmod 600 /root/.ssh/authorized_keys')
    def connect(config, success, kex=None, needle=None):
        r=lab.cmd(ssh,'-F',config,'pqc-example','printf pqc-example-authenticated-session',expected=0 if success else 255,timeout=10)
        if success:
            assert r.stdout==b'pqc-example-authenticated-session'
            assert ('kex: algorithm: '+kex).encode() in r.stderr
            assert b'Authenticated to' in r.stderr
        if needle: assert needle.encode() in r.stderr
    for role in ['client','server']:
        for stage,kex in [('before','curve25519-sha256'),('after','mlkem768x25519-sha256')]:
            lab.case='openssh-'+role+'-'+stage
            client=(FIX/f'ssh-client-{stage}.conf').read_text()
            server=(FIX/f'ssh-server-{stage}.conf').read_text()
            # The dedicated counterpart offers both; only the tested role is restricted.
            if role=='client':server=server.replace('KexAlgorithms '+kex,'KexAlgorithms curve25519-sha256,mlkem768x25519-sha256')
            else:client=client.replace('KexAlgorithms '+kex,'KexAlgorithms curve25519-sha256,mlkem768x25519-sha256')
            lab.put('/tmp/client.conf',client);lab.put('/tmp/server.conf',server)
            lab.cmd(ssh,'-G','-F','/tmp/client.conf','pqc-example')
            lab.cmd(sshd,'-t','-f','/tmp/server.conf');lab.cmd(sshd,'-T','-f','/tmp/server.conf')
            lab.background([sshd,'-D','-e','-f','/tmp/server.conf'],'sshd')
            connect('/tmp/client.conf',True,kex)
            lab.put('/tmp/bad.conf',client.replace('UserKnownHostsFile /tmp/known_hosts','UserKnownHostsFile /tmp/missing-known-hosts'))
            connect('/tmp/bad.conf',False,needle='Host key verification failed')
            lab.cmd('sh','-c','printf "[127.0.0.1]:12222 " > /tmp/wrong_known_hosts; cat /tmp/stranger.pub >> /tmp/wrong_known_hosts')
            lab.put('/tmp/bad.conf',client.replace('UserKnownHostsFile /tmp/known_hosts','UserKnownHostsFile /tmp/wrong_known_hosts'))
            connect('/tmp/bad.conf',False,needle='Host key verification failed')
            lab.put('/tmp/bad.conf',client.replace('IdentityFile /tmp/user','IdentityFile /tmp/stranger'))
            connect('/tmp/bad.conf',False,needle='Permission denied')
            if role=='server':
                lab.put('/tmp/bad.conf',client.replace('KexAlgorithms curve25519-sha256,mlkem768x25519-sha256','KexAlgorithms '+('curve25519-sha256' if stage=='after' else 'mlkem768x25519-sha256')))
                connect('/tmp/bad.conf',False,needle='no matching key exchange method')
            lab.stop('sshd')
            if role=='client':
                incompatible=server.replace('KexAlgorithms curve25519-sha256,mlkem768x25519-sha256','KexAlgorithms '+('curve25519-sha256' if stage=='after' else 'mlkem768x25519-sha256'))
                lab.put('/tmp/server.conf',incompatible)
                lab.cmd(sshd,'-t','-f','/tmp/server.conf')
                lab.background([sshd,'-D','-e','-f','/tmp/server.conf'],'sshd')
                connect('/tmp/client.conf',False,needle='no matching key exchange method')
                lab.stop('sshd')
            for invalid in ['INVALID_KEX','mlkem768x25519-sha256@invalid']:
                value=client if role=='client' else server
                value=value.replace('KexAlgorithms '+kex,'KexAlgorithms '+invalid)
                lab.put('/tmp/invalid.conf',value)
                lab.cmd(*([ssh,'-G','-F','/tmp/invalid.conf','pqc-example'] if role=='client' else [sshd,'-t','-f','/tmp/invalid.conf']),expected=255)
    lab.case='openssh-first-obtained-client-server'
    client=(FIX/'ssh-client-before.conf').read_text().replace('    KexAlgorithms curve25519-sha256','    KexAlgorithms curve25519-sha256\n    KexAlgorithms mlkem768x25519-sha256')
    server=(FIX/'ssh-server-before.conf').read_text().replace('KexAlgorithms curve25519-sha256','KexAlgorithms curve25519-sha256\nKexAlgorithms mlkem768x25519-sha256')
    lab.put('/tmp/client.conf',client);lab.put('/tmp/server.conf',server)
    assert b'kexalgorithms curve25519-sha256\n' in lab.cmd(ssh,'-G','-F','/tmp/client.conf','pqc-example').stdout
    assert b'kexalgorithms curve25519-sha256\n' in lab.cmd(sshd,'-T','-f','/tmp/server.conf').stdout
    lab.background([sshd,'-D','-e','-f','/tmp/server.conf'],'sshd');connect('/tmp/client.conf',True,'curve25519-sha256');lab.stop('sshd')
    # Server-only directive cannot be used as client configuration, or vice versa.
    lab.put('/tmp/invalid.conf',client+'HostKey /tmp/host\n');lab.cmd(ssh,'-G','-F','/tmp/invalid.conf','pqc-example',expected=255)
    lab.put('/tmp/invalid.conf',server+'StrictHostKeyChecking yes\n');lab.cmd(sshd,'-t','-f','/tmp/invalid.conf',expected=255)
    lab.case='openssh-real-old-client'
    old=json.loads((OUT/'comparison-environments.json').read_text())[1];name=lab.name+'-old';lab.extra.append(name)
    r=lab.host(['docker','run','--pull=never','--name',name,'--network=none','--read-only','--cpus=1','--memory=128m','--pids-limit=32','--cap-drop=ALL','-v',str(FIX)+':/fixtures:ro','--entrypoint','sh',old['imageId'],'-c','ssh -V; ssh -G -F /fixtures/ssh-client-after.conf pqc-example'],expected=255)
    assert b'Unsupported KEX algorithm' in r.stderr or b'Bad SSH2 KexAlgorithms' in r.stderr
    old_ssh_server(lab)
    lab.cmd('sh','-c','sha256sum /opt/task091/openssh/bin/ssh /opt/task091/openssh/sbin/sshd /opt/task091/openssh/libexec/sshd-session /opt/task091/openssh/libexec/sshd-auth')


def apache(lab):
    lab.provision_tls()
    lab.cmd('sh','-c','mkdir -m 755 /tmp/www; printf "PQC example response\\n" > /tmp/www/index.html; chmod 644 /tmp/www/index.html; sha256sum /usr/local/apache2/bin/httpd /usr/local/apache2/modules/mod_ssl.so /usr/lib/aarch64-linux-gnu/libssl.so.3 /usr/lib/aarch64-linux-gnu/libcrypto.so.3')
    for stage,group in [('before','X25519'),('after','X25519MLKEM768')]:
        lab.case='apache-server-'+stage
        conf=(FIX/f'apache-{stage}.conf').read_text()
        lab.put('/tmp/httpd.conf',conf)
        lab.cmd('httpd','-t','-f','/tmp/httpd.conf');lab.cmd('httpd','-M','-f','/tmp/httpd.conf')
        lab.background(['httpd','-DFOREGROUND','-f','/tmp/httpd.conf'],'server')
        lab.tls_client(group)
        lab.tls_client('X25519' if stage=='after' else 'X25519MLKEM768',positive=False,needle='handshake failure')
        lab.tls_client(group,ca='wrong',positive=False,needle='self-signed certificate')
        lab.tls_client(group,host='wrong.invalid',positive=False,needle='hostname mismatch')
        lab.stop('server')
        for invalid in ['INVALID_GROUP','X25519Kyber768Draft00']:
            lab.put('/tmp/httpd.conf',conf.replace('Groups '+group,'Groups '+invalid))
            lab.cmd('httpd','-t','-f','/tmp/httpd.conf')
            lab.cmd('httpd','-DFOREGROUND','-f','/tmp/httpd.conf',expected=1)
            lab.cmd('cat','/tmp/httpd.log')
        for bad in [conf.replace('SSLOpenSSLConfCmd','InvalidSSLConfCmd'),
                    conf.replace('LoadModule ssl_module modules/mod_ssl.so\n',''),
                    conf.replace('  SSLOpenSSLConfCmd Groups '+group+'\n','').replace('</Directory>','  SSLOpenSSLConfCmd Groups '+group+'\n</Directory>')]:
            lab.put('/tmp/httpd.conf',bad);lab.cmd('httpd','-t','-f','/tmp/httpd.conf',expected=1)
    lab.cmd('sh','-c','sha256sum /usr/local/apache2/bin/httpd /usr/local/apache2/modules/mod_ssl.so /usr/lib/aarch64-linux-gnu/libssl.so.3 /usr/lib/aarch64-linux-gnu/libcrypto.so.3')


def proxy(lab):
    lab.provision_tls();lab.start_peer()
    envoy=lab.family=='envoy'
    roles=['downstream','upstream'] if envoy else ['frontend','backend']
    binary='/usr/local/bin/envoy' if envoy else '/usr/local/sbin/haproxy'
    lab.cmd('sha256sum',binary)
    if not envoy:lab.cmd('sh','-c','cat /tmp/peer.pem /tmp/peer.key > /tmp/combined.pem; chmod 600 /tmp/combined.pem')
    def validate(conf,expected=0):
        lab.put('/tmp/proxy.conf',conf)
        if envoy:lab.cmd(binary,'--mode','validate','--config-path','/tmp/proxy.conf','--concurrency','1',expected=expected)
        else:lab.cmd(binary,'-c','-f','/tmp/proxy.conf',expected=expected)
    def start():
        lab.background([binary,'--config-path','/tmp/proxy.conf','--concurrency','1','--disable-hot-restart','--base-id','99'] if envoy else [binary,'-db','-f','/tmp/proxy.conf'],'proxy')
    for role in roles:
        front_role=role==roles[0]
        for stage,group in [('before','X25519'),('after','X25519MLKEM768')]:
            lab.case=lab.family+'-'+role+'-'+stage
            extension='json' if envoy else 'cfg'
            conf=(FIX/f'{lab.family}-{role}-{stage}.{extension}').read_text()
            front=group if front_role else 'X25519';back='X25519' if front_role else group
            validate(conf);lab.origin(back);start()
            text=lab.tls_client(front)
            if not envoy:
                assert ('x-frontend-group: '+front.lower()) in text.lower()
                assert ('x-backend-group: '+back.lower()) in text.lower()
            lab.tls_client(front,ca='wrong',positive=False,needle='self-signed certificate')
            lab.tls_client(front,host='wrong.invalid',positive=False,needle='hostname mismatch')
            if front_role:
                lab.tls_client('X25519' if stage=='after' else 'X25519MLKEM768',positive=False,needle='handshake failure')
            lab.stop('proxy');lab.stop_origin()
            # Independently reject backend negotiation while frontend TLS remains valid.
            if not front_role:
                for negative in ['nonoverlap','wrong-ca','wrong-host']:
                    bad=conf
                    if negative=='wrong-ca':bad=bad.replace('/tmp/origin-ca.pem','/tmp/wrong.pem')
                    if negative=='wrong-host':
                        bad=bad.replace('"exact": "localhost"','"exact": "wrong.invalid"') if envoy else bad.replace('verifyhost localhost','verifyhost wrong.invalid').replace('sni str(localhost)','sni str(wrong.invalid)')
                    validate(bad);lab.origin(('X25519' if group!='X25519' else 'X25519MLKEM768') if negative=='nonoverlap' else back);start()
                    text=lab.tls_client(front,body_required=False)
                    assert '503' in text and 'PQC example response' not in text
                    proxy_log=lab.cmd('cat','/tmp/proxy.log').stdout.decode()
                    origin_log=lab.peer_cmd('cat','/tmp/origin.log').stdout.decode()
                    if envoy:
                        stats=lab.envoy_stats()
                        counter={'wrong-ca':'fail_verify_error','wrong-host':'fail_verify_san','nonoverlap':'connection_error'}[negative]
                        assert any(line.startswith('cluster.origin.ssl.'+counter+': ') and int(line.split(': ')[-1])>0 for line in stats.splitlines()),stats
                    else:
                        assert 'bc_error=' in proxy_log and 'bc_reason=' in proxy_log,proxy_log
                        assert 'certificate verify failed' in proxy_log.lower() if negative!='nonoverlap' else ('handshake failure' in proxy_log.lower() or 'no suitable key share' in origin_log.lower()),proxy_log
                    lab.stop('proxy');lab.stop_origin()
                if not envoy and stage=='after':
                    for mode in ['no-sni-good','no-sni-bad','sni-wins-good','sni-wins-bad']:
                        lab.case='haproxy-backend-identity-'+mode
                        bad=conf
                        if mode.startswith('no-sni'):bad=bad.replace(' sni str(localhost)','')
                        if mode in ['no-sni-bad','sni-wins-good']:bad=bad.replace('verifyhost localhost','verifyhost wrong.invalid')
                        if mode=='sni-wins-bad':bad=bad.replace('sni str(localhost)','sni str(wrong.invalid)')
                        validate(bad);lab.origin(back);start()
                        good=mode in ['no-sni-good','sni-wins-good']
                        text=lab.tls_client(front,body_required=good)
                        if not good:assert '503' in text and 'PQC example response' not in text
                        lab.stop('proxy');lab.stop_origin()
            for badgroup in ['INVALID_GROUP','X25519Kyber768Draft00']:
                lab.case=lab.family+'-'+role+'-'+stage+'-invalid-'+badgroup
                # BoringSSL still supports the old draft group, so test it as a
                # distinct incompatible peer group rather than claim invalidity.
                if envoy and badgroup=='X25519Kyber768Draft00':continue
                if envoy:
                    parsed=json.loads(conf)
                    ctx=(parsed['static_resources']['listeners'][0]['filter_chains'][0]['transport_socket'] if front_role else parsed['static_resources']['clusters'][0]['transport_socket'])['typed_config']['common_tls_context']
                    ctx['tls_params']['ecdh_curves']=[badgroup]
                    bad=json.dumps(parsed)
                else:
                    lines=conf.splitlines(keepends=True)
                    bad=''.join(line.replace('curves '+group,'curves '+badgroup) if line.lstrip().startswith('bind ' if front_role else 'server ') else line for line in lines)
                validate(bad,1)
    lab.case=lab.family+'-wrong-role'
    conf=(FIX/f'{lab.family}-{roles[0]}-after.{"json" if envoy else "cfg"}').read_text()
    if envoy:
        validate(conf.replace('DownstreamTlsContext','UpstreamTlsContext'),1)
        validate(conf.replace('"ecdh_curves"','"unknown_ecdh_curves"'),1)
        # Real built extension disabled by the product's own CLI, not a fake branch.
        lab.put('/tmp/proxy.conf',conf)
        lab.cmd(binary,'--mode','validate','--config-path','/tmp/proxy.conf','--concurrency','1','--disable-extensions','envoy.transport_sockets.downstream/envoy.transport_sockets.tls',expected=1)
        lab.case='envoy-upstream-extension-disabled'
        upstream=json.loads((FIX/'envoy-upstream-after.json').read_text())
        del upstream['static_resources']['listeners'][0]['filter_chains'][0]['transport_socket']
        lab.put('/tmp/upstream-only.conf',json.dumps(upstream))
        lab.cmd(binary,'--mode','validate','--config-path','/tmp/upstream-only.conf','--concurrency','1','--disable-extensions','envoy.transport_sockets.upstream/envoy.transport_sockets.tls',expected=1)
        lab.case='envoy-draft-is-distinct'
        draft=conf.replace('X25519MLKEM768','X25519Kyber768Draft00')
        validate(draft);lab.origin('X25519');start()
        lab.tls_client('X25519MLKEM768',positive=False,needle='handshake failure')
        lab.stop('proxy');lab.stop_origin()
    else:
        validate(conf.replace('  bind 127.0.0.1:14443','  server 127.0.0.1:14443'),1)
        validate(conf.replace(' curves X25519MLKEM768',' unknown-curves X25519MLKEM768'),1)
        no_ssl(lab)
    lab.cmd('sha256sum',binary)


def no_ssl(lab):
    source=ROOT/'target/task099-environment/haproxy-3.2.6.tar.gz'
    assert SHA(source)=='ad630b6b0b73e1d118acce458fec1bf1e7d0e429530f2668ec582f4f8bb78e65'
    lab.case='haproxy-real-no-openssl-build'
    name=lab.name+'-nossl';lab.extra.append(name)
    script='''set -eu
tar -xzf /inputs.tar.gz -C /tmp --no-same-owner
cd /tmp/haproxy-3.2.6
make -j2 TARGET=linux-glibc USE_OPENSSL= USE_LUA= USE_PCRE2= USE_PCRE2_JIT= > /tmp/build.log 2>&1 || { cat /tmp/build.log; exit 2; }
sha256sum haproxy
./haproxy -vv
set +e
./haproxy -c -f /fixtures/haproxy-frontend-after.cfg
status=$?
set -e
test "$status" = 1
set +e
./haproxy -c -f /fixtures/haproxy-backend-nossl.cfg
status=$?
set -e
test "$status" = 1
sha256sum haproxy
echo 'actual no-OpenSSL build rejected SSL configuration'
'''
    r=lab.host(['docker','run','-i','--pull=never','--name',name,'--network=none','--read-only','--cpus=2','--memory=768m','--pids-limit=128','--cap-drop=ALL','--tmpfs','/tmp:rw,exec,size=256m','-v',str(source)+':/inputs.tar.gz:ro','-v',str(FIX)+':/fixtures:ro','--entrypoint','sh',ENVS['openssh']['imageId'],'-s'],input=script.encode(),timeout=180)
    assert b'-OPENSSL' in r.stdout and b'actual no-OpenSSL build rejected' in r.stdout


def old_ssh_server(lab):
    source=ROOT/'target/task099-environment/openssh-9.2p1.tar.gz'
    assert SHA(source)=='3f66dbf1655fb45f50e1c56da62ab01218c228807b21338d634ebcdf9d71cf46'
    lab.case='openssh-real-old-server'
    name=lab.name+'-old-server';lab.extra.append(name)
    script='''set -eu
tar -xzf /inputs.tar.gz -C /tmp --no-same-owner
cd /tmp/openssh-9.2p1
./configure --prefix=/tmp/ssh92 --without-pam --with-privsep-path=/tmp/empty --with-privsep-user=nobody > /tmp/configure.log 2>&1 || { cat /tmp/configure.log; exit 2; }
make -j2 sshd > /tmp/build.log 2>&1 || { cat /tmp/build.log; exit 2; }
./sshd -V
sha256sum sshd
mkdir -m 755 /tmp/empty
ssh-keygen -q -t ed25519 -N '' -f /tmp/host
sha256sum /usr/bin/ssh-keygen
sed '/^UsePAM no$/d' /fixtures/ssh-server-before.conf > /tmp/before.conf
sed '/^UsePAM no$/d' /fixtures/ssh-server-after.conf > /tmp/after.conf
sha256sum /tmp/before.conf /tmp/after.conf
./sshd -T -f /tmp/before.conf
set +e
./sshd -t -f /tmp/after.conf
status=$?
set -e
test "$status" = 255
sha256sum sshd
echo 'actual OpenSSH9.2p1 server rejected ML-KEM KEX setting'
'''
    base=json.loads((OUT/'comparison-environments.json').read_text())[1]['imageId']
    r=lab.host(['docker','run','-i','--pull=never','--name',name,'--network=none','--read-only','--cpus=2','--memory=768m','--pids-limit=128','--cap-drop=ALL','--tmpfs','/tmp:rw,exec,size=256m','-v',str(source)+':/inputs.tar.gz:ro','-v',str(FIX)+':/fixtures:ro','--entrypoint','sh',base,'-s'],input=script.encode(),timeout=180)
    assert b'OpenSSH_9.2' in r.stderr and b'Bad SSH2 KexAlgorithms' in r.stderr and b'actual OpenSSH9.2p1 server rejected' in r.stdout


if __name__=='__main__':
    family,tag=sys.argv[1:]
    assert family in ['nginx','openssh','apache','haproxy','envoy']
    lab=Lab(family,tag);error=None
    try:
        lab.start()
        {'nginx':nginx,'openssh':ssh,'apache':apache,'haproxy':proxy,'envoy':proxy}[family](lab)
    except Exception as exc:
        error=type(exc).__name__+': '+str(exc)
    finally:
        passed=lab.finish(error)
    if not passed: raise SystemExit(error or 'Input stability or cleanup failed')
