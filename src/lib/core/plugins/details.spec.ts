import { describe, expect, it } from 'vitest';
import {
	extraerTablasSchemaSql,
	parsearFrontmatterDetails,
	renderizarDetailsMarkdown,
	resolverRutaAssetLocal,
	sanitizarHtmlDetails
} from './details';

describe('details.ts', () => {
	it('extrae frontmatter YAML simple y conserva el markdown', () => {
		const raw = `---
accent: "#10b981"
bannerBg: "linear-gradient(135deg, #064e3b, #0f172a)"
---
# Hola Extension`;

		const res = parsearFrontmatterDetails(raw);
		expect(res.frontmatter.accent).toBe('#10b981');
		expect(res.frontmatter.bannerBg).toBe('linear-gradient(135deg, #064e3b, #0f172a)');
		expect(res.markdown.trim()).toBe('# Hola Extension');
	});

	it('resuelve rutas relativas locales y bloquea path traversal y URLs externas', () => {
		const base = '/home/us-dala/Escritorio/tx-comensal/';
		expect(resolverRutaAssetLocal(base, './assets/banner.png')).toBe(
			'/home/us-dala/Escritorio/tx-comensal/assets/banner.png'
		);
		expect(resolverRutaAssetLocal(base, 'sticker.svg')).toBe(
			'/home/us-dala/Escritorio/tx-comensal/sticker.svg'
		);
		expect(resolverRutaAssetLocal(base, '../otro/secreto.txt')).toBeNull();
		expect(resolverRutaAssetLocal(base, 'https://example.com/a.png')).toBeNull();
	});

	it('sanitiza scripts, handlers y javascript: manteniendo estilos y stickers SVG', () => {
		const sucio = `
			<div style="color: #10b981; background: linear-gradient(90deg, #000, #111);" onclick="alert(1)">Seguro</div>
			<script>alert('xss')</script>
			<img src="./assets/sticker.svg" onerror="alert(2)" />
			<a href="javascript:alert(3)">Malo</a>
			<svg width="24" height="24"><path d="M0 0h24v24H0z" /></svg>
		`;
		const limpio = sanitizarHtmlDetails(sucio);
		expect(limpio).not.toContain('<script');
		expect(limpio).not.toContain('onclick');
		expect(limpio).not.toContain('onerror');
		expect(limpio).not.toContain('javascript:');
		expect(limpio).toContain('color: #10b981');
		expect(limpio).toContain('src="./assets/sticker.svg"');
		expect(limpio).toContain('<svg');
	});

	it('renderiza markdown GFM con frontmatter', () => {
		const doc = renderizarDetailsMarkdown(`---
accent: "#f59e0b"
---
## Titulo

| Col A | Col B |
|---|---|
| 1 | 2 |`);

		expect(doc.frontmatter.accent).toBe('#f59e0b');
		expect(doc.html).toContain('<h2>Titulo</h2>');
		expect(doc.html).toContain('<table>');
	});

	it('extrae los nombres de tablas desde schema.sql', () => {
		const sql = `
			CREATE TABLE IF NOT EXISTS ambientes_mesas (id INTEGER PRIMARY KEY);
			CREATE TABLE "mesas" (id INTEGER PRIMARY KEY);
			CREATE TABLE IF NOT EXISTS ambientes_mesas (id INTEGER PRIMARY KEY);
		`;
		expect(extraerTablasSchemaSql(sql)).toEqual(['ambientes_mesas', 'mesas']);
	});
});

