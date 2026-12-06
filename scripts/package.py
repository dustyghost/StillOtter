#!/usr/bin/env python3
"""Package a native build with its licence, credits and exact corresponding source.

Uses only Python's standard library. Run after a committed, clean native release build.
"""
import argparse
from pathlib import Path
import plistlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--platform', required=True, choices=['linux', 'windows', 'macos'])
    parser.add_argument('--arch', required=True, choices=['x86_64', 'aarch64'])
    parser.add_argument('--output', type=Path, default=Path('dist'))
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    version = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
    subprocess.run(['git', '-C', str(root), 'diff', '--quiet', 'HEAD'], check=True)
    name = f'StillOtter-{version}-{args.platform}-{args.arch}'
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='stillotter-package-') as temp:
        stage = Path(temp) / name
        stage.mkdir()
        binary = root / 'target/release' / ('stillotter.exe' if args.platform == 'windows' else 'stillotter')
        if args.platform == 'macos':
            contents = stage / 'StillOtter.app/Contents'
            (contents / 'MacOS').mkdir(parents=True)
            shutil.copy2(binary, contents / 'MacOS/stillotter')
            (contents / 'MacOS/stillotter').chmod(0o755)
            with (contents / 'Info.plist').open('wb') as f:
                plistlib.dump(dict(CFBundleExecutable='stillotter', CFBundleIdentifier='org.dustyghost.stillotter',
                    CFBundleName='StillOtter', CFBundleDisplayName='StillOtter', CFBundlePackageType='APPL',
                    CFBundleShortVersionString=version, CFBundleVersion=version, NSHighResolutionCapable=True,
                    LSMinimumSystemVersion='11.0', NSHumanReadableCopyright='Copyright 2026 dustyghost and contributors; GPL-3.0-only'), f)
        else:
            shutil.copy2(binary, stage / binary.name)
        for filename in ['LICENSE', 'README.md']:
            shutil.copy2(root / filename, stage / filename)
        shutil.copytree(root / 'assets', stage / 'assets')
        subprocess.run(['git', '-C', str(root), 'archive', '--format=tar.gz', '--prefix=StillOtter-source/',
                        '-o', str(stage / 'source.tar.gz'), 'HEAD'], check=True)
        (stage / 'BUILD.txt').write_text(
            f'StillOtter {version}\nPlatform: {args.platform} {args.arch}\nCommit: '
            + subprocess.check_output(['git', '-C', str(root), 'rev-parse', 'HEAD'], text=True).strip()
            + '\nUnsigned preview build; GUI/device acceptance remains separate from compilation tests.\n'
              'Corresponding source: source.tar.gz. Build instructions: README.md. Licence: LICENSE.\n', encoding='utf-8')
        if args.platform == 'linux':
            archive = args.output / (name + '.tar.gz')
            with tarfile.open(archive, 'w:gz') as out:
                out.add(stage, arcname=name)
        else:
            archive = args.output / (name + '.zip')
            with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as out:
                for path in sorted(stage.rglob('*')):
                    out.write(path, arcname=str(path.relative_to(stage.parent)))
        print(archive.resolve())


if __name__ == '__main__':
    main()
