"""Compact Git source identities and bounded, hash-bound JSON references.

Clean files use Git's existing object IDs. Only modified/untracked inputs are
read by hash-object; no per-file digest inventory is serialized or Git objects
written. Artifact hashes remain SHA-256 of the actual retained bytes.
"""
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import subprocess

PRODUCT = ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'crates', 'rules', 'schemas', 'knowledge')
HARNESS = ('tests/quality', 'benchmark', 'scripts')
LIMIT = 16 * 1024 * 1024


def source_identity(root, scopes=PRODUCT, suffixes=None):
    root = Path(root).resolve()
    scopes = tuple(scopes)
    for name in scopes:
        p = PurePosixPath(name)
        if p.is_absolute() or '..' in p.parts or '\\' in name or not name:
            raise ValueError('Invalid source scope')
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0', LC_ALL='C')

    def git(*args, input=None):
        return subprocess.check_output(['git', '-c', 'core.fsmonitor=false', '-c', 'core.trustctime=true',
                                       '-c', 'core.checkStat=default', '-c', 'core.ignoreStat=false',
                                       '-c', 'core.untrackedCache=false', '-c', 'core.ignoreCase=false', *args], cwd=root,
                                       env=env, input=input, stderr=subprocess.DEVNULL, timeout=30)

    top = Path(git('rev-parse', '--show-toplevel').decode().strip()).resolve()
    if top != root:
        raise ValueError('Source identity requires the exact repository root')
    entries = {}
    for row in git('ls-files', '-s', '-z', '--', *scopes).split(b'\0'):
        if not row:
            continue
        header, name = row.split(b'\t', 1)
        mode, oid, stage = header.decode().split()
        name = os.fsdecode(name)
        if stage != '0':
            raise ValueError('Unmerged source index')
        if mode == '160000':
            raise ValueError('Submodule source identity is unsupported')
        if suffixes is None or name.endswith(tuple(suffixes)):
            if mode not in ('100644', '100755'):
                raise ValueError('Tracked symlink source is unsupported')
            entries[name] = (mode, oid)
    parents = {parent for name in entries for parent in PurePosixPath(name).parents if str(parent) != '.'}
    if any((root / parent).is_symlink() for parent in parents):
        raise ValueError('Symlink source directory is unsupported')
    try:
        autocrlf = git('config', '--get', 'core.autocrlf').decode().strip()
    except subprocess.CalledProcessError as error:
        if error.returncode != 1:
            raise
        autocrlf = 'false'
    if autocrlf not in ('false', ''):
        raise ValueError('Source identity does not support Git line-ending conversion')
    # Git OIDs describe canonical blobs, not necessarily checkout bytes. Reject
    # transforms in both the worktree and index before trusting clean OIDs.
    names = b''.join(os.fsencode(name) + b'\0' for name in sorted(entries))
    for cached in ((), ('--cached',), ('--source=HEAD',)):
        attributes = git('check-attr', *cached, '--all', '-z', '--stdin', input=names).split(b'\0')
        attributes = attributes[:-1] if attributes and attributes[-1] == b'' else attributes
        if len(attributes) % 3:
            raise ValueError('Invalid Git attribute inventory')
        for i in range(0, len(attributes), 3):
            if attributes[i+1] in (b'filter', b'text', b'eol', b'working-tree-encoding', b'ident') and attributes[i+2] not in (b'unspecified', b'unset'):
                raise ValueError('Source identity does not support Git content transformations')
    # These flags can hide working-tree modifications from ordinary Git status.
    for row in git('ls-files', '-v', '-z', '--', *scopes).split(b'\0'):
        if row and (chr(row[0]).islower() or row[:1] == b'S'):
            raise ValueError('Hidden/skip-worktree source entries are unsupported')
    changed = set()
    for option in [('--modified', '--deleted'), ('--others', '--exclude-standard'),
                   ('--others', '--ignored', '--exclude-standard')]:
        changed.update(os.fsdecode(n) for n in git('ls-files', '-z', *option, '--', *scopes).split(b'\0') if n)
    changed.update(os.fsdecode(n) for n in git('diff', '--cached', '--no-ext-diff', '--no-textconv',
                   '--name-only', '-z', 'HEAD', '--', *scopes).split(b'\0') if n)
    # Some Git builds intentionally ignore subsecond ctime in their stat cache.
    # Inspect that cache explicitly rather than losing same-size edits whose
    # mtime was restored. This reads metadata, not every clean source's bytes.
    cached_stats = git('ls-files', '--debug', '-z', '--', *scopes)
    offset = 0
    while offset < len(cached_stats):
        end = cached_stats.index(b'\0', offset)
        name = os.fsdecode(cached_stats[offset:end])
        offset = end + 1
        lines = []
        for _ in range(5):
            end = cached_stats.index(b'\n', offset)
            lines.append(cached_stats[offset:end])
            offset = end + 1
        if name not in entries:
            continue
        ctime = re.fullmatch(rb'  ctime: (\d+):(\d+)', lines[0])
        mtime = re.fullmatch(rb'  mtime: (\d+):(\d+)', lines[1])
        size = re.match(rb'  size: (\d+)\s+flags: ', lines[4])
        if not all((ctime, mtime, size)):
            raise ValueError('Unsupported Git index stat-cache format')
        p = root / name
        info = p.lstat() if p.exists() or p.is_symlink() else None
        if info is None or (info.st_ctime_ns, info.st_mtime_ns, info.st_size) != (
                int(ctime[1])*1000000000 + int(ctime[2]),
                int(mtime[1])*1000000000 + int(mtime[2]), int(size[1])):
            changed.add(name)
    changed = {name for name in changed if name in entries or
               '__pycache__' not in PurePosixPath(name).parts or not name.endswith('.pyc')}
    if suffixes is not None:
        # Held-test admission also includes ignored Python modules: they must
        # not become an unclassified import path.
        for scope in scopes:
            base = root / scope
            for p in base.rglob('*') if base.is_dir() else [base]:
                if p.is_file() and str(p).endswith(tuple(suffixes)) and str(p.relative_to(root)) not in entries:
                    changed.add(str(p.relative_to(root)))
        changed = {name for name in changed if name.endswith(tuple(suffixes))}
    changed_bytes = 0
    for name in sorted(changed):
        p = root / name
        info = p.lstat() if p.exists() or p.is_symlink() else None
        if info is None:
            entries.pop(name, None)
            continue
        if not stat.S_ISREG(info.st_mode) or info.st_size > LIMIT:
            raise ValueError('Changed source must be a bounded regular file')
        changed_bytes += info.st_size
        if changed_bytes > 4 * LIMIT:
            raise ValueError('Changed source population resource limit')
        if any(parent.is_symlink() for parent in p.parents if parent != root and root in parent.parents):
            raise ValueError('Symlink source boundary')
        oid = git('hash-object', '--no-filters', '--', name).decode().strip()
        entries[name] = ('100755' if info.st_mode & 0o111 else '100644', oid)
    fingerprint = hashlib.sha256(json.dumps(sorted(entries.items()), separators=(',', ':')).encode()).hexdigest()
    revision = git('rev-parse', 'HEAD').decode().strip()
    head = {}
    for row in git('ls-tree', '-rz', 'HEAD', '--', *scopes).split(b'\0'):
        if row:
            header, name = row.split(b'\t', 1)
            mode, kind, oid = header.decode().split()
            name = os.fsdecode(name)
            if suffixes is None or name.endswith(tuple(suffixes)):
                head[name] = (mode, oid)
    dirty_count = sum(entries.get(name) != head.get(name) for name in entries.keys() | head.keys())
    return dict(kind='git-source-identity', version=1, revision=revision,
                scopes=list(scopes), suffixes=list(suffixes) if suffixes else None,
                fileCount=len(entries), snapshot=fingerprint, dirty=bool(dirty_count), dirtyCount=dirty_count)


def same_source(actual, expected):
    keys = ('kind', 'version', 'scopes', 'suffixes', 'fileCount', 'snapshot')
    return (isinstance(expected, dict) and expected.get('kind') == 'git-source-identity'
            and expected.get('version') == 1 and type(expected.get('fileCount')) is int
            and expected['fileCount'] > 0 and re.fullmatch('[0-9a-f]{64}', expected.get('snapshot', '')) is not None
            and all(actual.get(key) == expected.get(key) for key in keys))


def reference(path, base):
    path, base = Path(path), Path(base)
    return {'$ref': path.relative_to(base).as_posix(), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}


def resolve(value, base):
    """Old inline environments remain readable; new references cannot escape."""
    if not isinstance(value, dict) or '$ref' not in value:
        return value
    if set(value) != {'$ref', 'sha256'}:
        raise ValueError('Invalid JSON reference')
    name = value['$ref']
    if not isinstance(name, str):
        raise ValueError('Invalid JSON reference path')
    p = PurePosixPath(name)
    if p.is_absolute() or '..' in p.parts or not p.parts or p.as_posix() != name or '\\' in name:
        raise ValueError('Unsafe JSON reference')
    fd = os.open(base, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        for part in p.parts[:-1]:
            child = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = child
        child = os.open(p.parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
        with os.fdopen(child, 'rb') as stream:
            info = os.fstat(stream.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size > LIMIT:
                raise ValueError('JSON reference resource limit')
            raw = stream.read(LIMIT + 1)
        if len(raw) > LIMIT or hashlib.sha256(raw).hexdigest() != value['sha256']:
            raise ValueError('JSON reference hash mismatch')
        def unique(pairs):
            result = {}
            for key, item in pairs:
                if key in result:
                    raise ValueError('Duplicate referenced JSON key')
                result[key] = item
            return result
        def invalid(value):
            raise ValueError('Nonfinite referenced JSON number')
        return json.loads(raw, object_pairs_hook=unique, parse_constant=invalid)
    finally:
        os.close(fd)
