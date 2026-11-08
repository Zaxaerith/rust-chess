"""Regression checks for the pinned Pleco license override; no network required."""
import json
from pathlib import Path
import shutil
import tempfile
import unittest
import hashlib
import subprocess
from unittest.mock import patch

import collect_licenses as licenses


class FrontendDependencyTests(unittest.TestCase):
    def test_british_licence_spelling_is_collected(self):
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=parent) as folder:
            root = Path(folder)
            (root / 'LICENCE').write_bytes(b'License scanner fixture.\n')
            (root / 'README.md').write_bytes(b'Not a license.\n')
            self.assertEqual([p.name for p in licenses.license_files(root)], ['LICENCE'])

    def test_unresolved_notice_keeps_packaging_gate_closed(self):
        reviewed = {'name': 'reviewed', 'version': '1', 'review_status': 'verified-original'}
        pending = {'name': 'seahash', 'version': '4.1.0', 'review_status': 'manual-review-required'}
        licenses.enforce_review_gate([reviewed])
        with self.assertRaisesRegex(RuntimeError, 'seahash 4.1.0'):
            licenses.enforce_review_gate([reviewed, pending])
        with self.assertRaises(RuntimeError):
            licenses.enforce_review_gate([dict(reviewed, review_status='unknown')])

    def test_default_gpui_graph_excludes_dev_only_and_other_platform_packages(self):
        graph = {'resolve': {'root': 'app', 'nodes': [
            {'id': 'app', 'deps': [
                {'pkg': 'gpui-kit', 'dep_kinds': [{'kind': None}]},
                {'pkg': 'pixel-fixture', 'dep_kinds': [{'kind': 'dev'}]}]},
            {'id': 'gpui-kit', 'deps': [
                {'pkg': 'gpui-pre', 'dep_kinds': [{'kind': None}]},
                {'pkg': 'shared', 'dep_kinds': [{'kind': 'build'}]}]},
            {'id': 'gpui-pre', 'deps': []},
            {'id': 'shared', 'deps': []},
            {'id': 'pixel-fixture', 'deps': []},
            {'id': 'other-platform', 'deps': []},
        ]}}
        with patch.object(licenses.subprocess, 'check_output', return_value=json.dumps(graph).encode()) as cargo:
            selected = licenses.dependency_closure(licenses.dependency_metadata())
        args = cargo.call_args.args[0]
        self.assertNotIn('--all-features', args)
        self.assertIn('--locked', args)
        self.assertIn('--offline', args)
        self.assertEqual(args[args.index('--filter-platform') + 1], 'x86_64-pc-windows-msvc')
        self.assertEqual(selected, {'app', 'gpui-kit', 'gpui-pre', 'shared'})


class FrontendOriginalTests(unittest.TestCase):
    def setUp(self):
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=parent)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.folder = self.root / 'crate'
        self.folder.mkdir()
        self.commit = 'a' * 40
        self.checksum = 'b' * 64
        self.package = {'name': 'gpui-kit', 'version': '0.8.1', 'license': 'Apache-2.0'}
        (self.root / 'Cargo.lock').write_text(
            '[[package]]\nname = "gpui-kit"\nversion = "0.8.1"\n'
            'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
            f'checksum = "{self.checksum}"\n', encoding='utf-8')
        (self.folder / '.cargo_vcs_info.json').write_text(
            json.dumps({'git': {'sha1': self.commit}}), encoding='utf-8')
        upstream = self.root / 'LICENSES/upstream'
        upstream.mkdir(parents=True)
        self.original = upstream / 'fixture-LICENSE-APACHE'
        data = b'License verifier test fixture; not an upstream license.\n'
        self.original.write_bytes(data)
        self.proof = {'schema_version': 1, 'packages': [{
            **self.package,
            'crate_checksum_sha256': self.checksum,
            'crate_vcs_commit': self.commit,
            'manifest_source_url': f'https://github.com/longbridge/gpui-kit/blob/{self.commit}/crates/kit/Cargo.toml',
            'files': [{
                'file': self.original.name,
                'source_url': f'https://github.com/longbridge/gpui-kit/blob/{self.commit}/LICENSE-APACHE',
                'file_sha256': hashlib.sha256(data).hexdigest(),
                'git_blob_sha1': hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest(),
            }],
        }]}

    def verify(self):
        data = json.dumps(self.proof).encode()
        (self.original.parent / 'gpui-frontend-provenance.json').write_bytes(data)
        with patch.object(licenses, 'FRONTEND_PROVENANCE_SHA256', hashlib.sha256(data).hexdigest()):
            return licenses.verified_frontend_sources(self.package, self.folder, self.root)

    def test_pinned_original_matches_and_modified_bytes_fail(self):
        sources, entry = self.verify()
        self.assertEqual(sources[0], self.original)
        self.assertEqual(entry['crate_vcs_commit'], self.commit)
        self.original.write_bytes(self.original.read_bytes().replace(b'\n', b'\r\n'))
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_wrong_crate_or_unpinned_source_fails(self):
        entry = self.proof['packages'][0]
        original = json.dumps(self.proof)
        for field, value in [('crate_checksum_sha256', 'c' * 64),
                             ('crate_vcs_commit', 'd' * 40),
                             ('license', 'MIT')]:
            with self.subTest(field=field):
                self.proof = json.loads(original)
                self.proof['packages'][0][field] = value
                with self.assertRaises(RuntimeError):
                    self.verify()
        self.proof = json.loads(original)
        self.proof['packages'][0]['files'][0]['source_url'] = 'https://github.com/longbridge/gpui-kit/blob/main/LICENSE-APACHE'
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_license_only_successor_requires_unchanged_published_source(self):
        entry = self.proof['packages'][0]
        successor = 'c' * 40
        entry['historical_license_commit'] = successor
        evidence = self.original.parent / 'fixture-license-commit.json'
        body = {'sha': successor, 'parents': [{'sha': self.commit}],
                'files': [{'filename': 'LICENSE', 'status': 'added'}]}

        def write_evidence():
            data = json.dumps(body).encode()
            evidence.write_bytes(data)
            entry['files'] = entry['files'][:1] + [{
                'file': evidence.name,
                'source_url': f'https://api.github.com/repos/author/repo/commits/{successor}',
                'source_commit': successor,
                'file_sha256': hashlib.sha256(data).hexdigest(),
                'git_blob_sha1': hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest(),
            }]

        write_evidence()
        self.verify()
        body['files'].append({'filename': 'src/lib.rs', 'status': 'modified'})
        write_evidence()
        with self.assertRaisesRegex(RuntimeError, 'published source unchanged'):
            self.verify()


class SeaHashEvidenceTests(unittest.TestCase):
    def test_exact_version_evidence_and_tampering_fail_closed(self):
        metadata = licenses.dependency_metadata()
        package = next(p for p in metadata['packages'] if p['name'] == 'seahash')
        folder = Path(package['manifest_path']).parent
        sources, proof = licenses.verified_seahash_sources(package, folder)
        self.assertEqual(proof['review_status'], 'verified-distribution-evidence')
        self.assertIn('not a fabricated upstream LICENSE', proof['note'])
        self.assertTrue(any(p.name.endswith('-debian-copyright') for p in sources))
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=parent) as temporary:
            root = Path(temporary)
            shutil.copytree(licenses.ROOT / 'LICENSES/upstream', root / 'LICENSES/upstream')
            shutil.copyfile(licenses.ROOT / 'Cargo.lock', root / 'Cargo.lock')
            fixture_crate = root / 'crate'
            fixture_crate.mkdir()
            for filename in ['Cargo.toml.orig', '.cargo_vcs_info.json']:
                shutil.copyfile(folder / filename, fixture_crate / filename)
            licenses.verified_seahash_sources(package, fixture_crate, root)
            for relative in ['seahash-4.1.0-debian-copyright', 'rust-seahash_4.1.0-1.dsc',
                             'rust-seahash_4.1.0-1.debian.tar.xz', 'seahash-4.1.0-license-evidence.json']:
                path = root / 'LICENSES/upstream' / relative
                original = path.read_bytes()
                path.write_bytes(original + b'changed')
                with self.assertRaises(RuntimeError):
                    licenses.verified_seahash_sources(package, fixture_crate, root)
                path.write_bytes(original)
            for field, value in [('version', '4.1.1'), ('license', 'GPL-3.0')]:
                other = dict(package, **{field: value})
                with self.assertRaises(RuntimeError):
                    licenses.verified_seahash_sources(other, fixture_crate, root)
            for filename in ['Cargo.toml.orig', '.cargo_vcs_info.json']:
                path = fixture_crate / filename
                original = path.read_bytes()
                path.write_bytes(original.replace(b'4.1.0', b'4.1.1') if filename == 'Cargo.toml.orig'
                                 else json.dumps({'git': {'sha1': '0' * 40}}).encode())
                with self.assertRaises(RuntimeError):
                    licenses.verified_seahash_sources(package, fixture_crate, root)
                path.write_bytes(original)
            path = root / 'Cargo.lock'
            path.write_text(path.read_text(encoding='utf-8').replace(proof['crate_checksum_sha256'], '0' * 64), encoding='utf-8')
            with self.assertRaises(RuntimeError):
                licenses.verified_seahash_sources(package, fixture_crate, root)


class HistoricalLicenseTests(unittest.TestCase):
    def setUp(self):
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=parent)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        shutil.copytree(licenses.ROOT / 'LICENSES/upstream', self.root / 'LICENSES/upstream')
        (self.root / 'Cargo.lock').write_text(
            '[[package]]\nname = "pleco"\nversion = "0.5.0"\n'
            'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
            f'checksum = "{licenses.PLECO_CRATE}"\n', encoding='utf-8')
        self.folder = self.root / 'crate'
        self.folder.mkdir()
        (self.folder / '.cargo_vcs_info.json').write_text(
            json.dumps({'git': {'sha1': licenses.PLECO_VCS}}), encoding='utf-8')
        self.package = {'version': '0.5.0', 'license': 'MIT'}

    def verify(self):
        return licenses.verified_pleco_sources(self.package, self.folder, self.root)

    def test_verified_original(self):
        sources, proof = self.verify()
        self.assertIn(b'Copyright (c) 2017 Stephen Fleischman\n', sources[0].read_bytes())
        self.assertEqual(proof['git_blob_sha1'], licenses.PLECO_BLOB)

    def test_changed_license_bytes_fail(self):
        path = self.root / 'LICENSES/upstream/pleco-0.5.0-LICENSE-MIT'
        path.write_bytes(path.read_bytes().replace(b'\n', b'\r\n'))
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_other_version_fails(self):
        self.package['version'] = '0.5.1'
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_other_license_fails(self):
        self.package['license'] = 'GPL-3.0'
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_other_crate_checksum_fails(self):
        path = self.root / 'Cargo.lock'
        path.write_text(path.read_text().replace(licenses.PLECO_CRATE, '0' * 64))
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_other_vcs_commit_fails(self):
        (self.folder / '.cargo_vcs_info.json').write_text(json.dumps({'git': {'sha1': '0' * 40}}))
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_missing_original_fails(self):
        (self.root / 'LICENSES/upstream/pleco-0.5.0-LICENSE-MIT').unlink()
        with self.assertRaises(FileNotFoundError):
            self.verify()

    def test_inconsistent_provenance_fails(self):
        path = self.root / 'LICENSES/upstream/pleco-0.5.0-provenance.json'
        proof = json.loads(path.read_text(encoding='utf-8'))
        proof['file_sha256'] = '0' * 64
        path.write_text(json.dumps(proof), encoding='utf-8')
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_unpinned_source_url_fails(self):
        path = self.root / 'LICENSES/upstream/pleco-0.5.0-provenance.json'
        proof = json.loads(path.read_text(encoding='utf-8'))
        proof['source_url'] = 'https://github.com/pleco-rs/Pleco/blob/main/LICENSE'
        path.write_text(json.dumps(proof), encoding='utf-8')
        with self.assertRaises(RuntimeError):
            self.verify()


class LicenseCheckoutTests(unittest.TestCase):
    def test_every_current_manifest_file_matches_original_bytes(self):
        manifest = json.loads((licenses.DEST / 'manifest.json').read_text(encoding='utf-8'))
        for package in manifest:
            for file in package['files']:
                self.assertEqual(hashlib.sha256((licenses.ROOT / file['path']).read_bytes()).hexdigest(),
                                 file['sha256'], file['path'])

    def test_all_third_party_files_disable_git_text_conversion(self):
        files = [p.relative_to(licenses.ROOT).as_posix() for p in (licenses.ROOT / 'LICENSES').rglob('*') if p.is_file()]
        # The GPUI graph exceeds Windows' command-line length limit; stdin checks the same complete set.
        output = subprocess.check_output(['git', 'check-attr', 'text', '--stdin'],
                                         input='\n'.join(files) + '\n', cwd=licenses.ROOT, text=True)
        self.assertTrue(all(line.endswith(': text: unset') for line in output.splitlines()), output)

    def test_windows_autocrlf_checkout_preserves_gpui_kit_license(self):
        relative = 'LICENSES/dependencies/gpui-kit-0.8.1/gpui-kit-0.8.1-LICENSE-APACHE'
        data = subprocess.check_output(['git', '-c', 'core.autocrlf=true', 'cat-file',
            '--filters', f'--path={relative}', f'HEAD:{relative}'], cwd=licenses.ROOT)
        self.assertNotIn(b'\r\n', data)
        self.assertEqual(data, (licenses.ROOT / relative).read_bytes())


class OpeningDataTests(unittest.TestCase):
    def test_pinned_cc0_originals_and_distribution(self):
        import verify_opening_data
        self.assertEqual(verify_opening_data.verify()['files'], 6)

    def test_changed_cc0_data_or_provenance_fails(self):
        import verify_opening_data
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=parent) as folder:
            root = Path(folder)
            shutil.copytree(licenses.ROOT / 'data/chess-openings', root / 'data/chess-openings')
            (root / 'LICENSES').mkdir()
            for name in ['chess-openings-CC0-1.0.txt', 'chess-openings-provenance.json']:
                shutil.copyfile(licenses.ROOT / 'LICENSES' / name, root / 'LICENSES' / name)
            path = root / 'data/chess-openings/a.tsv'
            original = path.read_bytes()
            path.write_bytes(original.replace(b'\n', b'\r\n'))
            with self.assertRaises(ValueError):
                verify_opening_data.verify(root)
            path.write_bytes(original)
            path = root / 'data/chess-openings/provenance.json'
            path.write_text(path.read_text().replace(verify_opening_data.COMMIT, 'main'), encoding='utf-8')
            with self.assertRaises(ValueError):
                verify_opening_data.verify(root)

    def test_cc0_data_disables_checkout_conversion(self):
        files = [p.relative_to(licenses.ROOT).as_posix() for p in (licenses.ROOT / 'data/chess-openings').iterdir()]
        output = subprocess.check_output(['git', 'check-attr', 'text', '--', *files], cwd=licenses.ROOT, text=True)
        self.assertTrue(all(line.endswith(': text: unset') for line in output.splitlines()), output)


class PuzzleDataTests(unittest.TestCase):
    def test_official_sample_license_and_source_rows(self):
        import verify_puzzle_data
        self.assertEqual(verify_puzzle_data.verify()['puzzles'], 512)

    def test_modified_puzzle_data_and_license_are_rejected(self):
        import verify_puzzle_data
        parent = licenses.ROOT / 'target/license-tests'
        parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=parent) as folder:
            root = Path(folder)
            shutil.copytree(licenses.ROOT / 'data/chess-puzzles', root / 'data/chess-puzzles')
            (root / 'LICENSES').mkdir()
            for name in ['chess-puzzles-CC0-1.0.txt', 'chess-puzzles-provenance.json']:
                shutil.copyfile(licenses.ROOT / 'LICENSES' / name, root / 'LICENSES' / name)
            verify_puzzle_data.verify(root)
            for relative in ['data/chess-puzzles/puzzles.json', 'data/chess-puzzles/UPSTREAM_README.md', 'LICENSES/chess-puzzles-CC0-1.0.txt', 'LICENSES/chess-puzzles-provenance.json']:
                path = root / relative
                original = path.read_bytes()
                path.write_bytes(original + b'changed')
                with self.assertRaises(ValueError):
                    verify_puzzle_data.verify(root)
                path.write_bytes(original)

    def test_puzzle_bytes_disable_git_text_conversion(self):
        files = [p.relative_to(licenses.ROOT).as_posix() for p in (licenses.ROOT / 'data/chess-puzzles').iterdir()]
        output = subprocess.check_output(['git', 'check-attr', 'text', '--', *files], cwd=licenses.ROOT, text=True)
        self.assertTrue(all(line.endswith(': text: unset') for line in output.splitlines()), output)


if __name__ == '__main__':
    unittest.main()
