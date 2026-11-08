"""Verify formal RC inputs or a CI ZIP against the locked dependency graph and build inputs."""
import argparse
import hashlib
import json
from pathlib import Path
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def input_sources():
    from verify_opening_data import verify as verify_openings
    verify_openings(ROOT)
    from verify_puzzle_data import verify as verify_puzzles
    verify_puzzles(ROOT)
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
    manifest = json.loads((ROOT / 'LICENSES/dependencies/manifest.json').read_text(encoding='utf-8'))
    import collect_licenses as licenses_tool
    metadata = licenses_tool.dependency_metadata()
    packages = {p['id']: p for p in metadata['packages']}
    root = packages[metadata['resolve']['root']]
    require([(t['name'], t['src_path'].replace('\\', '/').split('/')[-1]) for t in root['targets'] if 'bin' in t['kind']]
            == [('chess_rust', 'main.rs')], 'Only the official GPUI binary is allowed')
    require(any(d['name'] == 'gpui-kit' and not d['optional'] for d in root['dependencies']),
            'GPUI must be a mandatory default dependency')
    require(not root['features'], 'Obsolete dual-frontend feature remains')
    selected = licenses_tool.dependency_closure(metadata)
    expected_packages = {(packages[i]['name'], packages[i]['version'])
                         for i in selected if packages[i]['source'] is not None}
    require(not any(name == 'minifb' for name, _ in expected_packages), 'Legacy frontend is still reachable')
    licenses_tool.enforce_review_gate(manifest)
    actual_packages = {(p['name'], p['version']) for p in manifest}
    require(expected_packages == actual_packages and len(manifest) == len(actual_packages),
            'Dependency manifest does not match the complete locked Windows dependency graph')
    licenses = {
        'LICENSES/chasolver-MIT.txt', 'LICENSES/chess-MIT.txt',
        'LICENSES/chess-puzzles-CC0-1.0.txt', 'LICENSES/chess-puzzles-provenance.json',
        'LICENSES/chess-openings-CC0-1.0.txt', 'LICENSES/chess-openings-provenance.json',
        'LICENSES/upstream/pleco-0.5.0-LICENSE-MIT',
        'LICENSES/upstream/pleco-0.5.0-provenance.json',
        'LICENSES/dependencies/INDEX.md', 'LICENSES/dependencies/manifest.json',
    }
    upstream = ROOT / 'LICENSES/upstream'
    for name, digest in [('gpui-frontend-provenance.json', licenses_tool.FRONTEND_PROVENANCE_SHA256),
                         ('seahash-4.1.0-license-evidence.json', licenses_tool.SEAHASH_EVIDENCE_SHA256)]:
        proof_file = upstream / name
        require(hashlib.sha256(proof_file.read_bytes()).hexdigest() == digest,
                'Unverified upstream evidence index')
        licenses.add('LICENSES/upstream/' + name)
        proof = json.loads(proof_file.read_bytes())
        for entry in proof.get('packages', [proof]):
            for file in entry['files']:
                relative = Path(file['file'])
                require(len(relative.parts) == 1 and relative.name not in {'.', '..'}, 'Invalid upstream evidence path')
                require(hashlib.sha256((upstream / relative).read_bytes()).hexdigest() == file['file_sha256'],
                        'Upstream evidence checksum mismatch')
                licenses.add('LICENSES/upstream/' + file['file'])
    licenses.add('LICENSES/upstream/GPUI_LICENSE_REVIEW.md')
    license_file_count = 0
    for package in manifest:
        require(package['license'] and package['files'], 'Missing dependency license declaration/text')
        require('MANUAL LICENSE REVIEW REQUIRED' not in package['note'].upper(),
                'Unresolved dependency license review')
        for file in package['files']:
            relative = file['path']
            source = (ROOT / relative).resolve()
            require(source.is_relative_to((ROOT / 'LICENSES/dependencies').resolve()),
                    'Dependency file escapes the license directory')
            require(hashlib.sha256(source.read_bytes()).hexdigest() == file['sha256'],
                    f'Dependency file checksum mismatch: {relative}')
            licenses.add(relative)
            license_file_count += 1
    actual_licenses = {p.relative_to(ROOT).as_posix() for p in (ROOT / 'LICENSES').rglob('*') if p.is_file()}
    require(licenses == actual_licenses, 'Unindexed or missing files in the license distribution tree')
    sources = {name: ROOT / name for name in licenses | {
        'README.md', 'README_ZH.md', 'CHANGELOG.md', 'LICENSE',
        'THIRD_PARTY_NOTICES.md', 'assets/ATTRIBUTION.md',
    }}
    sources['rust-chess.exe'] = ROOT / 'target/release/chess_rust.exe'
    require(sources['rust-chess.exe'].is_file(), 'Official GPUI Release EXE missing')
    return version, manifest, license_file_count, sources


def verify_inputs():
    version, manifest, count, sources = input_sources()
    return {'version': version, 'exe': str(sources['rust-chess.exe'].resolve()),
            'license_packages': len(manifest), 'license_files': count,
            'validated_input_files': len(sources), 'default_gpui_only': True,
            'source_inventory': 'passed', 'package_created': False}


def verify(path):
    version, manifest, license_file_count, sources = input_sources()
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        require(len(names) == len(set(names)), 'Duplicate ZIP entry')
        require(archive.testzip() is None, 'ZIP CRC/integrity failure')
        require(all(not name.startswith('/') and '\\' not in name
                    and '..' not in name.split('/') for name in names), 'Invalid ZIP path')
        actual = {name for name in names if not name.endswith('/')}
        require(actual == set(sources) | {'checksums.sha256'},
                f'ZIP whitelist mismatch: unexpected={actual - set(sources) - {"checksums.sha256"}}, '
                f'missing={set(sources) - actual}')
        checksums = {}
        for line in archive.read('checksums.sha256').decode('utf-8-sig').splitlines():
            digest, relative = line.split('  ', 1)
            require(relative not in checksums, 'Duplicate checksum entry')
            checksums[relative] = digest
        require(set(checksums) == set(sources), 'Incomplete or unexpected checksum entries')
        for relative, source in sources.items():
            data = archive.read(relative)
            require(data == source.read_bytes(), f'ZIP differs from validated source/build: {relative}')
            require(hashlib.sha256(data).hexdigest() == checksums[relative],
                    f'ZIP SHA-256 mismatch: {relative}')
    return {
        'version': version, 'zip': str(path.resolve()), 'zip_bytes': path.stat().st_size,
        'zip_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
        'exe_sha256': hashlib.sha256(sources['rust-chess.exe'].read_bytes()).hexdigest(),
        'verified_zip_files': len(sources) + 1, 'license_packages': len(manifest),
        'license_files': license_file_count, 'zip_integrity': 'passed',
        'whitelist_source_and_checksums': 'passed',
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('zip', type=Path, nargs='?')
    parser.add_argument('--verify-only', action='store_true')
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    if args.verify_only == (args.zip is not None):
        parser.error('Choose --verify-only or a ZIP path')
    result = verify_inputs() if args.verify_only else verify(args.zip)
    rendered = json.dumps(result, ensure_ascii=False, indent=2) + '\n'
    if args.output:
        args.output.write_text(rendered, encoding='utf-8', newline='\n')
    print(rendered, end='')
