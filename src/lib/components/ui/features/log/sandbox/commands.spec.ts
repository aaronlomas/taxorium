import { describe, expect, it } from 'vitest';
import type { LogEntry, LogLevel } from '$lib/features/taxoLog';
import { parseSandboxCleanup, runSandboxCommand } from './commands';

function makeEntry(id: number, level: LogLevel, isoDate: string, message = `msg-${id}`): LogEntry {
	return {
		id,
		level,
		layer: 'rust_core',
		message,
		source: 'test',
		timestamp: new Date(isoDate),
		app_version: '0.1.0',
		os_info: 'linux',
		device_id: 'dev-1',
		trace_id: `tr-${id}`,
		event: 'test'
	};
}

describe('runSandboxCommand', () => {
	const entries: LogEntry[] = [
		makeEntry(1, 'info', '2026-11-28T10:00:00'),
		makeEntry(2, 'warn', '2026-11-29T10:00:00'),
		makeEntry(3, 'error', '2026-12-01T10:00:00'),
		makeEntry(4, 'info', '2026-12-02T10:00:00'),
		makeEntry(5, 'error', '2026-12-08T10:00:00'),
		makeEntry(6, 'warn', '2026-12-08T11:00:00')
	];

	it('filtra por type=info y toma los últimos N después de filtrar', () => {
		const res = runSandboxCommand('log -h 1 type=info', entries);
		expect(res.ok).toBe(true);
		if (!res.ok) return;
		expect(res.entries.map((e) => e.id)).toEqual([4]);
		expect(res.label).toContain('[info]');
	});

	it('acepta alias type=warning, type=warnings y type=err en cualquier orden con reverse', () => {
		const warnRes = runSandboxCommand('log -h 1 reverse type=warning', entries);
		expect(warnRes.ok).toBe(true);
		if (warnRes.ok) {
			expect(warnRes.entries.map((e) => e.id)).toEqual([2]);
		}

		const errRes = runSandboxCommand('log -h 2 type=err reverse', entries);
		expect(errRes.ok).toBe(true);
		if (errRes.ok) {
			expect(errRes.entries.map((e) => e.id)).toEqual([3, 5]);
		}
	});

	it('combina rango de fechas -f con type=error incluyendo eventos de días anteriores', () => {
		const res = runSandboxCommand('log -h -f 2026-11-28 2026-12-02 type=error', entries);
		expect(res.ok).toBe(true);
		if (!res.ok) return;
		expect(res.entries.map((e) => e.id)).toEqual([3]);
	});

	it('rechaza valores desconocidos en type=', () => {
		const res = runSandboxCommand('log -h 10 type=debug', entries);
		expect(res.ok).toBe(false);
		if (!res.ok) {
			expect(res.error).toContain('Tipo de evento no válido');
		}
	});

	it('parsea log/chat -d con y sin --keep this-month y -y', () => {
		expect(parseSandboxCleanup('log -d')).toEqual({
			ok: true,
			target: 'log',
			keep: 'all',
			yes: false
		});
		expect(parseSandboxCleanup('chat -d')).toEqual({
			ok: true,
			target: 'chat',
			keep: 'all',
			yes: false
		});
		expect(parseSandboxCleanup('log -d --keep this-month')).toEqual({
			ok: true,
			target: 'log',
			keep: 'this-month',
			yes: false
		});
		expect(parseSandboxCleanup('LOG -D --KEEP THIS-MONTH')).toEqual({
			ok: true,
			target: 'log',
			keep: 'this-month',
			yes: false
		});
		expect(parseSandboxCleanup('chat -d --keep this-month')).toEqual({
			ok: true,
			target: 'chat',
			keep: 'this-month',
			yes: false
		});
		expect(parseSandboxCleanup('log -d -y')).toEqual({
			ok: true,
			target: 'log',
			keep: 'all',
			yes: true
		});
		expect(parseSandboxCleanup('chat -d -y --keep this-month')).toEqual({
			ok: true,
			target: 'chat',
			keep: 'this-month',
			yes: true
		});
		expect(parseSandboxCleanup('log -d --keep this-month -y')).toEqual({
			ok: true,
			target: 'log',
			keep: 'this-month',
			yes: true
		});
		expect(parseSandboxCleanup('log -h 10')).toBeNull();
	});

	it('rechaza parámetros inválidos en el comando de limpieza', () => {
		const keepInvalido = parseSandboxCleanup('log -d --keep all');
		expect(keepInvalido?.ok).toBe(false);
		if (keepInvalido && !keepInvalido.ok) {
			expect(keepInvalido.error).toContain('Valor no válido para --keep');
		}

		const desconocido = parseSandboxCleanup('chat -d -x');
		expect(desconocido?.ok).toBe(false);
		if (desconocido && !desconocido.ok) {
			expect(desconocido.error).toContain('Parámetro no reconocido');
		}
	});
});
