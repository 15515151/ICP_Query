import subprocess
from pathlib import Path

root = Path(__file__).resolve().parent
target = root / 'target'
subprocess.run(['cargo', 'build', '--locked', '--release', '--target', 'wasm32-unknown-unknown',
                '--target-dir', str(target)], cwd=root, check=True)
subprocess.run(['wasm-bindgen', '--target', 'web', '--no-typescript', '--out-name', 'console',
                '--out-dir', str(root.parents[1] / 'static' / 'wasm'),
                str(target / 'wasm32-unknown-unknown' / 'release' / 'icp_console.wasm')], check=True)
