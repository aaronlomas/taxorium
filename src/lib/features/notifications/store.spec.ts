import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import { notificationsStore } from './store';

describe('notificationsStore', () => {
	beforeEach(() => {
		notificationsStore.clear();
		vi.useRealTimers();
	});

	it('evita duplicados recientes del mismo aviso', () => {
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está revocada',
			type: 'error',
			source: 'Licencia'
		});
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está revocada',
			type: 'error',
			source: 'Licencia'
		});

		expect(get(notificationsStore)).toHaveLength(1);
	});

	it('permite el mismo aviso después de la ventana de deduplicación', () => {
		vi.useFakeTimers();
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está revocada',
			type: 'error',
			source: 'Licencia'
		});
		vi.advanceTimersByTime(11_000);
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está revocada',
			type: 'error',
			source: 'Licencia'
		});

		expect(get(notificationsStore)).toHaveLength(2);
	});

	it('no deduplica avisos de distinto contenido', () => {
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está revocada',
			type: 'error',
			source: 'Licencia'
		});
		notificationsStore.add({
			title: 'Licencia del Sistema',
			message: 'Su cuenta está suspendida',
			type: 'error',
			source: 'Licencia'
		});

		expect(get(notificationsStore)).toHaveLength(2);
	});
});
