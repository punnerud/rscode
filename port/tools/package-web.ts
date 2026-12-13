// The app folder of RSCode in the browser, as one file the page fetches and mounts in the in-memory file system
// (native/crates/vfs) under /resources/app before the app starts: product.json (app-files.ts buildProduct), package.json,
// the data files of the shipped built-in extensions (port/tools/shipped-files.ts) and of port/extensions, and the
// codicons the workbench reads. No extension host runs in the browser, so no script and no package is in it.
//
// The format: a u32 count, then per file a u32 path length, the path, a u32 length and the bytes; integers little-endian.
//
// Usage: bun port/tools/package-web.ts <out file>
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { buildProduct } from './app-files.ts';
import { runtimeFiles, shippedBuiltins } from './shipped-files.ts';
import { vscodeSrc } from './vscode-src.ts';

const root = join(import.meta.dir, '../..');
const app = '/resources/app';
// Read by nothing without an extension host: scripts, their build records and native binaries.
const hostOnly = /\.(js|mjs|cjs|tsbuildinfo|node|wasm|bcmap)$|(^|\/)(dist|out)\//;

const out = process.argv[2];
if (!out) {
	console.error('usage: bun port/tools/package-web.ts <out file>');
	process.exit(2);
}

const files = new Map<string, Uint8Array>();
const add = (path: string, bytes: Uint8Array) => files.set(`${app}/${path}`, bytes);

add('product.json', new TextEncoder().encode(JSON.stringify(await buildProduct())));
add('package.json', readFileSync(join(vscodeSrc, 'package.json')));

const portExtensions = join(root, 'port/extensions');
const extensions = [
	...shippedBuiltins(join(vscodeSrc, 'extensions')),
	...readdirSync(portExtensions).map(name => join(portExtensions, name)).filter(dir => statSync(dir).isDirectory()),
];
for (const extension of extensions) {
	const name = extension.split('/').pop()!;
	for (const file of runtimeFiles(extension)) {
		const path = relative(extension, file);
		if (!hostOnly.test(path)) {
			add(`extensions/${name}/${path}`, readFileSync(file));
		}
	}
}

const codicons = 'node_modules/@vscode/codicons/src';
for (const path of [...new Bun.Glob('icons/*.svg').scanSync(join(vscodeSrc, codicons)), 'template/mapping.json']) {
	add(`${codicons}/${path}`, readFileSync(join(vscodeSrc, codicons, path)));
}

const encoder = new TextEncoder();
const u32 = (value: number) => new Uint8Array(new Uint32Array([value]).buffer);
const parts: Uint8Array[] = [u32(files.size)];
for (const [path, bytes] of [...files].sort(([a], [b]) => (a < b ? -1 : 1))) {
	const name = encoder.encode(path);
	parts.push(u32(name.length), name, u32(bytes.length), bytes);
}
writeFileSync(out, Buffer.concat(parts));
console.log(`${files.size} files, ${(statSync(out).size / 1e6).toFixed(1)} MB: ${out}`);
