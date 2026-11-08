"""Collect the exact Windows lockfile dependency license texts for distribution.
Run after cargo build. Never downloads a license or silently omits a package.
"""
from pathlib import Path
import hashlib
import io
import json
import subprocess
import tomllib
import tarfile
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'LICENSES' / 'dependencies'

PLECO_SHA256 = '42679ebf22772f1a2901273259e9396a14c7866afd0a0b4564091cefee5a9962'
PLECO_BLOB = '6adc426716168a2d3066000613a9d61f023a6eeb'
PLECO_VCS = '7122ae552507abd3853c5ad6ed37cc36637a0831'
PLECO_CRATE = '28a8c8ab569c544644c468a63f4fe4b33c0706b1472bebb517fabb75ec0f688e'
PLECO_HISTORY = 'd8db0d4e94c68334ec51c36dd99001efeda8640c'

# Set only after the independently collected originals and provenance are reviewed.
# A missing/unreviewed proof is a hard failure, never an automatic license fallback.
FRONTEND_PROVENANCE_SHA256 = '1864fd93472c882938ddc36e8c866a6264d4311eb8facf19c5382c651da62449'
SEAHASH_EVIDENCE_SHA256 = '22434a2bb8500ea6e5bf3fe2ff5e43d2b9720d9cead8eeee3926aba4c01525a6'


def license_files(folder):
    """Include the British spelling used by windows-capture's published crate."""
    return sorted(p for p in folder.iterdir() if p.is_file() and
                  p.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT', 'AUTHORS')))


def verified_frontend_sources(package, folder, root=ROOT):
    """Verify pinned upstream originals omitted from a published frontend crate."""
    proof_file = root / 'LICENSES/upstream/gpui-frontend-provenance.json'
    proof_bytes = proof_file.read_bytes()
    if (FRONTEND_PROVENANCE_SHA256 is None
            or hashlib.sha256(proof_bytes).hexdigest() != FRONTEND_PROVENANCE_SHA256):
        raise RuntimeError('GPUI frontend upstream license provenance has not been verified')
    proof = json.loads(proof_bytes)
    if proof.get('schema_version') != 1:
        raise RuntimeError('Unsupported GPUI frontend license provenance schema')
    matches = [entry for entry in proof['packages']
               if entry['name'] == package['name'] and entry['version'] == package['version']]
    if len(matches) != 1:
        raise RuntimeError(f"Missing unique upstream license proof: {package['name']} {package['version']}")
    entry = matches[0]
    if entry.get('review_status', 'verified-original') not in {'verified-original', 'manual-review-required'}:
        raise RuntimeError('Unknown upstream license review status')
    locked = tomllib.loads((root / 'Cargo.lock').read_text(encoding='utf-8'))
    lock_entries = [p for p in locked['package']
                    if p['name'] == package['name'] and p['version'] == package['version']]
    if (len(lock_entries) != 1
            or lock_entries[0].get('source') != 'registry+https://github.com/rust-lang/crates.io-index'
            or lock_entries[0].get('checksum') != entry['crate_checksum_sha256']
            or package['license'] != entry['license']):
        raise RuntimeError('GPUI frontend license proof does not match the locked crate declaration')
    vcs = json.loads((folder / '.cargo_vcs_info.json').read_text(encoding='utf-8'))
    commit = entry['crate_vcs_commit']
    if (len(commit) != 40 or any(ch not in '0123456789abcdef' for ch in commit)
            or vcs['git']['sha1'] != commit):
        raise RuntimeError('GPUI frontend published-source commit mismatch')

    def verify_url(value, source_commit=commit):
        url = urlsplit(value)
        query = parse_qs(url.query)
        pinned_query = (url.hostname == 'gitlab.redox-os.org'
                        and query.get('ref') == [source_commit]
                        and set(query) <= {'ref', 'per_page', 'recursive'}
                        and ('recursive' not in query or query['recursive'] == ['true'])
                        and ('per_page' not in query or query['per_page'] == ['100']))
        if (url.scheme != 'https' or url.hostname not in
                {'raw.githubusercontent.com', 'github.com', 'api.github.com', 'gitlab.redox-os.org'}
                or len(source_commit) != 40 or any(ch not in '0123456789abcdef' for ch in source_commit)
                or (source_commit not in url.path.split('/') and not pinned_query)
                or (url.query and not pinned_query) or url.fragment):
            raise RuntimeError('Upstream license URL must identify the exact published-source commit')

    verify_url(entry['manifest_source_url'])
    if not entry['files']:
        raise RuntimeError('Empty upstream license proof')
    sources = []
    for file in entry['files']:
        verify_url(file['source_url'], file.get('source_commit', commit))
        relative = Path(file['file'])
        if relative.is_absolute() or len(relative.parts) != 1 or relative.name in {'.', '..'}:
            raise RuntimeError('Upstream license original must be a file inside LICENSES/upstream')
        source = proof_file.parent / relative
        data = source.read_bytes()
        blob = hashlib.sha1(b'blob ' + str(len(data)).encode('ascii') + b'\0' + data).hexdigest()
        if (hashlib.sha256(data).hexdigest() != file['file_sha256']
                or blob != file['git_blob_sha1']):
            raise RuntimeError(f'GPUI frontend upstream original verification failed: {relative}')
        sources.append(source)
    if 'historical_license_commit' in entry:
        evidence = json.loads(next(p for p in sources if p.name.endswith('-license-commit.json')).read_bytes())
        if (evidence['sha'] != entry['historical_license_commit']
                or [p['sha'] for p in evidence['parents']] != [commit]
                or [(f['filename'], f['status']) for f in evidence['files']] != [('LICENSE', 'added')]):
            raise RuntimeError('Historical license addition must leave the exact published source unchanged')
    return sources + [proof_file, folder / '.cargo_vcs_info.json'], entry


def verified_pleco_sources(package, folder, root=ROOT):
    """Fail closed: this historical original is verified only for this release."""
    locked = tomllib.loads((root / 'Cargo.lock').read_text(encoding='utf-8'))
    entry = next(p for p in locked['package'] if p['name'] == 'pleco')
    if (package['version'] != '0.5.0' or package['license'] != 'MIT'
            or entry['version'] != '0.5.0' or entry.get('checksum') != PLECO_CRATE
            or entry.get('source') != 'registry+https://github.com/rust-lang/crates.io-index'):
        raise RuntimeError('Pleco historical license applies only to the verified locked MIT 0.5.0 crate')
    vcs = json.loads((folder / '.cargo_vcs_info.json').read_text(encoding='utf-8'))
    if vcs['git']['sha1'] != PLECO_VCS:
        raise RuntimeError('Pleco published-source commit mismatch')
    original = root / 'LICENSES/upstream/pleco-0.5.0-LICENSE-MIT'
    provenance = root / 'LICENSES/upstream/pleco-0.5.0-provenance.json'
    data = original.read_bytes()
    blob = hashlib.sha1(b'blob ' + str(len(data)).encode('ascii') + b'\0' + data).hexdigest()
    proof = json.loads(provenance.read_text(encoding='utf-8'))
    expected_provenance = {
        'source_commit': PLECO_HISTORY,
        'source_url': f'https://github.com/pleco-rs/Pleco/blob/{PLECO_HISTORY}/pleco/LICENSE',
        'published_source_url': f'https://github.com/pleco-rs/Pleco/blob/{PLECO_VCS}/pleco/LICENSE',
        'manifest_source_url': f'https://github.com/pleco-rs/Pleco/blob/{PLECO_VCS}/pleco/Cargo.toml',
        'file': 'pleco-0.5.0-LICENSE-MIT',
        'copyright': 'Copyright (c) 2017 Stephen Fleischman',
    }
    if (hashlib.sha256(data).hexdigest() != PLECO_SHA256 or blob != PLECO_BLOB
            or proof['file_sha256'] != PLECO_SHA256 or proof['git_blob_sha1'] != PLECO_BLOB
            or proof['crate_vcs_commit'] != PLECO_VCS or proof['crate_checksum_sha256'] != PLECO_CRATE
            or proof['package'] != 'pleco' or proof['version'] != '0.5.0' or proof['license'] != 'MIT'
            or any(proof.get(key) != value for key, value in expected_provenance.items())):
        raise RuntimeError('Pleco upstream original/provenance verification failed')
    return [original, provenance, folder / 'README.md'], proof

def verified_seahash_sources(package, folder, root=ROOT):
    """MIT declaration + exact-version Debian record, explicitly not an upstream LICENSE."""
    proof_file = root / 'LICENSES/upstream/seahash-4.1.0-license-evidence.json'
    data = proof_file.read_bytes()
    if hashlib.sha256(data).hexdigest() != SEAHASH_EVIDENCE_SHA256:
        raise RuntimeError('SeaHash license evidence has not been verified')
    proof = json.loads(data)
    locked = tomllib.loads((root / 'Cargo.lock').read_text(encoding='utf-8'))
    entries = [p for p in locked['package'] if p['name'] == 'seahash']
    vcs = json.loads((folder / '.cargo_vcs_info.json').read_bytes())
    original = folder / 'Cargo.toml.orig'
    declaration = tomllib.loads(original.read_text(encoding='utf-8'))['package']
    if (proof['schema_version'] != 1 or proof['review_status'] != 'verified-distribution-evidence'
            or package['version'] != proof['version'] or package['license'] != 'MIT'
            or len(entries) != 1 or entries[0]['version'] != proof['version']
            or entries[0].get('source') != 'registry+https://github.com/rust-lang/crates.io-index'
            or entries[0].get('checksum') != proof['crate_checksum_sha256']
            or proof['debian_orig_sha256'] != proof['crate_checksum_sha256']
            or vcs['git']['sha1'] != proof['crate_vcs_commit']
            or hashlib.sha256(original.read_bytes()).hexdigest() != proof['manifest_orig_sha256']
            or declaration['name'] != 'seahash' or declaration['version'] != proof['version']
            or declaration['license'] != 'MIT'):
        raise RuntimeError('SeaHash evidence does not match the locked MIT published source')
    sources = []
    for file in proof['files']:
        relative = Path(file['file'])
        if relative.is_absolute() or len(relative.parts) != 1 or relative.name in {'.', '..'}:
            raise RuntimeError('SeaHash evidence path escapes upstream directory')
        source = proof_file.parent / relative
        if hashlib.sha256(source.read_bytes()).hexdigest() != file['file_sha256']:
            raise RuntimeError('SeaHash evidence file checksum mismatch')
        sources.append(source)
    copyright_file = next(p for p in sources if p.name.endswith('-debian-copyright'))
    packaging = next(p for p in sources if p.name.endswith('.debian.tar.xz'))
    dsc = next(p for p in sources if p.suffix == '.dsc').read_text(encoding='utf-8')
    for checksum, name in [(proof['debian_orig_sha256'], 'rust-seahash_4.1.0.orig.tar.gz'),
                           (hashlib.sha256(packaging.read_bytes()).hexdigest(), packaging.name)]:
        if not any(line.split()[:1] == [checksum] and line.split()[-1:] == [name]
                   for line in dsc.splitlines()):
            raise RuntimeError('SeaHash Debian source checksum chain mismatch')
    # Never extract third-party paths onto disk.
    with tarfile.open(fileobj=io.BytesIO(packaging.read_bytes()), mode='r:xz') as archive:
        member = archive.extractfile(proof['copyright_member'])
        if member is None or member.read() != copyright_file.read_bytes():
            raise RuntimeError('SeaHash Debian copyright differs from source archive')
    copyright_text = copyright_file.read_text(encoding='utf-8')
    if not all(holder in copyright_text for holder in proof['copyright_holders']):
        raise RuntimeError('SeaHash copyright attribution missing')
    return sources + [proof_file, original, folder / '.cargo_vcs_info.json'], proof


def dependency_metadata():
    """Resolve the sole GPUI frontend and its Windows runtime/build graph."""
    return json.loads(subprocess.check_output([
        'cargo', 'metadata', '--locked', '--offline', '--format-version', '1',
        '--filter-platform', 'x86_64-pc-windows-msvc'], cwd=ROOT))


def dependency_closure(metadata):
    """Use Cargo's resolved feature/platform graph; never guess dependencies from the lockfile."""
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    selected = set()
    def visit(identity):
        if identity in selected:
            return
        selected.add(identity)
        for dependency in nodes[identity]['deps']:
            if any(k['kind'] != 'dev' for k in dependency['dep_kinds']):
                visit(dependency['pkg'])
    visit(metadata['resolve']['root'])
    return selected


def enforce_review_gate(manifest):
    """Write useful audit evidence, but never turn an unresolved notice into approval."""
    accepted = {'verified-original', 'verified-distribution-evidence'}
    pending = [f"{p['name']} {p['version']}" for p in manifest
               if p.get('review_status') not in accepted]
    if pending:
        raise RuntimeError('License packaging verification blocked: manual review required for '
                           + ', '.join(pending)
                           + '. See LICENSES/dependencies/INDEX.md and the pinned provenance.')


def main():
    metadata = dependency_metadata()
    packages = {p['id']: p for p in metadata['packages']}
    selected = dependency_closure(metadata)
    DEST.mkdir(parents=True, exist_ok=True)
    previous = json.loads((DEST / 'manifest.json').read_text(encoding='utf-8')) if (DEST / 'manifest.json').exists() else []
    rows = []
    manifest = []
    for identity in sorted(selected, key=lambda i: (packages[i]['name'], packages[i]['version'])):
        package = packages[identity]
        if package['source'] is None:
            continue
        name, version = package['name'], package['version']
        folder = Path(package['manifest_path']).parent
        sources = license_files(folder)
        note = ''
        provenance = None
        review_status = 'verified-original'
        if not sources and name == 'failure_derive':
            shared = next(p for p in packages.values() if p['name'] == 'failure' and p['version'] == version)
            shared_folder = Path(shared['manifest_path']).parent
            sources = sorted(shared_folder.glob('LICENSE-*'))
            note = ' Shared failure workspace license texts.'
        if not sources and (name, version) in {('mucow', '0.1.0'), ('mac', '0.1.1')}:
            # The published crate and repository have no standalone license.
            # Preserve its exact dual-license grant and choose the Apache option.
            shared = next(p for p in packages.values() if p['name'] == 'failure')
            sources = [folder / 'Cargo.toml', Path(shared['manifest_path']).parent / 'LICENSE-APACHE']
            note = (' Upstream manifest offers MIT OR Apache-2.0 but has no license file. '
                    'Apache-2.0 option selected; canonical Apache text supplied from failure, '
                    'not represented as a package-authored file. Exact author/license declaration is in Cargo.toml.')
        if name == 'pleco':
            sources, provenance = verified_pleco_sources(package, folder)
            note = (' Verified historical MIT original (2017 Stephen Fleischman), byte-identical '
                    'at the published 0.5.0 source commit. Full pinned URLs, commits and SHA-256 '
                    'in [provenance](pleco-0.5.0/pleco-0.5.0-provenance.json). '
                    'Current repository-root GPL is not substituted for the library MIT license.')
        if name == 'seahash':
            sources, provenance = verified_seahash_sources(package, folder)
            review_status = provenance['review_status']
            note = ' ' + provenance['note']
        if not sources or name == 'gpui-kit-assets':
            originals, provenance = verified_frontend_sources(package, folder)
            sources.extend(originals)
            review_status = provenance.get('review_status', 'verified-original')
            note = ' ' + provenance.get('note', 'Verified original texts from the exact published-source commit.')
        if review_status == 'manual-review-required':
            note = ' **BLOCKED / 人工审查未完成.**' + note
        if folder / 'Cargo.toml' not in sources:
            sources.append(folder / 'Cargo.toml')
        target = DEST / f'{name}-{version}'
        target.mkdir(exist_ok=True)
        files = []
        for source in sources:
            dest = target / ('LICENSE-MIT' if source.name == 'pleco-0.5.0-LICENSE-MIT' else source.name)
            # Preserve unchanged originals rather than rewriting the entire
            # inventory on every VerifyOnly (including on Windows).
            original_bytes = source.read_bytes()
            if not dest.exists() or dest.read_bytes() != original_bytes:
                dest.write_bytes(original_bytes)
            files.append({'path': str(dest.relative_to(ROOT)).replace('\\', '/'),
                          'sha256': hashlib.sha256(dest.read_bytes()).hexdigest()})
        rows.append(f"| {name} | {version} | {package['license']} | [texts]({name}-{version}/) |{note}")
        manifest.append({'name': name, 'version': version, 'license': package['license'],
                         'repository': package.get('repository'), 'authors': package.get('authors', []),
                         'review_status': review_status, 'files': files, 'note': note.strip()})
        if provenance is not None:
            manifest[-1]['provenance'] = provenance
    # Remove only obsolete, unchanged files listed in the previous generated
    # inventory. Unknown or edited files are preserved and fail the package gate.
    current_paths = {f['path'] for p in manifest for f in p['files']}
    for package in previous:
        for file in package['files']:
            if file['path'] in current_paths:
                continue
            stale = (ROOT / file['path']).resolve()
            if not stale.is_relative_to(DEST.resolve()) or stale.parent == DEST.resolve():
                raise RuntimeError('Old dependency inventory path escapes generated directory')
            if stale.exists():
                if hashlib.sha256(stale.read_bytes()).hexdigest() != file['sha256']:
                    raise RuntimeError(f'Preserving modified obsolete license file: {stale}')
                stale.unlink()
                if not any(stale.parent.iterdir()):
                    stale.parent.rmdir()
    (DEST / 'INDEX.md').write_text('# Locked Windows dependency license texts\n\n'
        'Includes the sole GPUI application runtime and build dependencies on Windows; excludes dev-only fixtures. '
        'SPDX alternatives are retained verbatim; '
        'all available upstream license/notice files are bundled, including Unicode license conjunctions. '
        '**Entries marked BLOCKED are unresolved; this audit inventory is not packaging approval.**\n\n'
        '| Package | Version | License expression | Files | Review / source |\n| --- | --- | --- | --- | --- |\n' + '\n'.join(rows) + '\n', encoding='utf-8', newline='\n')
    (DEST / 'manifest.json').write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + '\n', encoding='utf-8', newline='\n')
    print(f'Collected audit inventory for {len(manifest)} locked Windows dependencies.', flush=True)
    enforce_review_gate(manifest)
    print('All dependency license packaging checks passed.')

if __name__ == '__main__':
    main()
