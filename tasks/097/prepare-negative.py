"""Build only the pinned dedicated negative backend, never scanned dependencies."""
from pathlib import Path
import datetime, hashlib, json, shutil, subprocess, urllib.request
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/097/evidence/20261207-signatures-01'
CACHE=Path('/private/var/tmp/q097-negative-build');CACHE.mkdir(exist_ok=True)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert shutil.disk_usage(ROOT).free>8*1024**3
rows=[]
for package,version in [('cryptography','48.0.0'),('maturin','1.9.4'),('setuptools','80.9.0')]:
 raw=urllib.request.urlopen(f'https://pypi.org/pypi/{package}/{version}/json').read()
 (OUT/(package+'-negative-pypi.json')).write_bytes(raw)
 values=json.loads(raw)['urls']
 v=next(v for v in values if (v['packagetype']=='sdist' if package=='cryptography' else ('manylinux' in v['filename'] and 'aarch64' in v['filename'] if package=='maturin' else v['filename'].endswith('py3-none-any.whl'))))
 p=CACHE/v['filename'];p.write_bytes(urllib.request.urlopen(v['url']).read());assert sha(p)==v['digests']['sha256']
 rows.append({'package':package,'version':version,'url':v['url'],'path':str(p),'sha256':sha(p),'size':p.stat().st_size})
base='pqc-task091-pyca48:20261206'
rust='rust:1.93.1-bookworm'
assert json.loads(subprocess.check_output(['docker','image','inspect',base]))[0]['Id']=='sha256:35ce61e64e1d62eef8a392860521901d1bd5c84b9d9cebe25e72ede1eaca0b3d'
assert json.loads(subprocess.check_output(['docker','image','inspect',rust]))[0]['Id']=='sha256:346182e770acabf336789808931b7f73316cc1e69f4ce6fc47e6843a9e24381a'
dockerfile=f'''FROM {rust} AS rust
FROM {base}
COPY --from=rust /usr/local/rustup /usr/local/rustup
COPY --from=rust /usr/local/cargo/bin /usr/local/cargo/bin
COPY --from=rust /usr/include/openssl /opt/openssl30/include/openssl
COPY --from=rust /usr/include/aarch64-linux-gnu/openssl /opt/openssl30/include/openssl
COPY --from=rust /usr/lib/aarch64-linux-gnu/libcrypto.so.3 /opt/openssl30/lib/libcrypto.so.3
COPY --from=rust /usr/lib/aarch64-linux-gnu/libssl.so.3 /opt/openssl30/lib/libssl.so.3
RUN ln -s libcrypto.so.3 /opt/openssl30/lib/libcrypto.so && ln -s libssl.so.3 /opt/openssl30/lib/libssl.so
ENV OPENSSL_DIR=/opt/openssl30 OPENSSL_LIB_DIR=/opt/openssl30/lib OPENSSL_INCLUDE_DIR=/opt/openssl30/include LD_LIBRARY_PATH=/opt/openssl30/lib RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/tmp/cargo PATH=/usr/local/cargo/bin:$PATH CARGO_BUILD_JOBS=2 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 MATURIN_PEP517_ARGS=--locked
COPY {Path(rows[0]['path']).name} /tmp/cryptography.tar.gz
COPY {Path(rows[1]['path']).name} /tmp/maturin.whl
COPY {Path(rows[2]['path']).name} /tmp/{Path(rows[2]['path']).name}
RUN mv /tmp/maturin.whl /tmp/{Path(rows[1]['path']).name} && python -m pip install --no-index --no-deps /tmp/{Path(rows[1]['path']).name} /tmp/{Path(rows[2]['path']).name}
RUN python -m pip wheel --no-deps --no-build-isolation /tmp/cryptography.tar.gz -w /tmp/built && python -m pip install --no-index --no-deps --force-reinstall /tmp/built/*.whl
RUN python -c "import cryptography; from cryptography.hazmat.backends.openssl.backend import backend; assert cryptography.__version__ == '48.0.0'; print(backend.openssl_version_text()); assert backend.openssl_version_text().startswith('OpenSSL 3.0.'); assert not backend.mldsa_supported(); print(backend.openssl_version_text())"
'''
(CACHE/'Dockerfile').write_text(dockerfile)
argv=['docker','build','--pull=false','--progress=plain','--tag','pqc-task097-pyca48-openssl30:20261207',str(CACHE)]
started=datetime.datetime.now(datetime.timezone.utc).isoformat()
with (OUT/'negative-build-v5.log').open('xb') as f:r=subprocess.run(argv,stdout=f,stderr=subprocess.STDOUT,timeout=1200)
record=dict(command=argv,exit=r.returncode,startedAt=started,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),artifacts=rows,dockerfile=dockerfile,dockerfileSha256=sha(CACHE/'Dockerfile'),logSha256=sha(OUT/'negative-build-v5.log'),cache=str(CACHE),scope='Dedicated owned source-built comparison; positive wheel unchanged; no scanned dependencies.')
if r.returncode==0:record['image']=json.loads(subprocess.check_output(['docker','image','inspect','pqc-task097-pyca48-openssl30:20261207']))[0]
(OUT/'negative-build-v5.json').write_text(json.dumps(record,indent=2)+'\n')
print('negative-build',r.returncode,flush=True)
raise SystemExit(r.returncode)
