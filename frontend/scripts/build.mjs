import { cp, mkdir, rm } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

process.chdir(fileURLToPath(new URL('../', import.meta.url)));
await rm('dist', { recursive: true, force: true });
const result = spawnSync(process.execPath, ['node_modules/typescript/bin/tsc', '-p', 'tsconfig.json'], { stdio: 'inherit' });
if (result.error || result.status !== 0) process.exit(result.status || 1);
await mkdir('dist/assets', { recursive: true });
await cp('index.html', 'dist/index.html');
await cp('src/styles.css', 'dist/assets/styles.css');
await cp('src/login.css', 'dist/assets/login.css');
await cp('src/themes.css', 'dist/assets/themes.css');
await cp('src/accounts.css', 'dist/assets/accounts.css');
await cp('assets', 'dist/assets', { recursive: true });
console.log('Frontend construido en dist/.');
