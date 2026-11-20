import { describe, it, expect, beforeEach } from 'vitest';
import { get } from 'svelte/store';
import { taxorStatusBar } from './statusbar';

describe('taxorStatusBar (Prioridad 4 - Status Bar estilo VS Code)', () => {
	beforeEach(() => {
		taxorStatusBar.clear();
	});

	it('registra elementos y los clasifica por alineación y prioridad', () => {
		const unregisterLeftLow = taxorStatusBar.register({
			id: 'item-left-low',
			text: 'Left Low',
			alignment: 'left',
			priority: 10
		});

		const unregisterLeftHigh = taxorStatusBar.register({
			id: 'item-left-high',
			text: 'Left High',
			alignment: 'left',
			priority: 100
		});

		const unregisterRight = taxorStatusBar.register({
			id: 'item-right',
			text: 'Right Item',
			alignment: 'right',
			priority: 50
		});

		const state = get(taxorStatusBar);

		// Prioridad mayor primero en el grupo izquierdo
		expect(state.left).toHaveLength(2);
		expect(state.left[0].id).toBe('item-left-high');
		expect(state.left[1].id).toBe('item-left-low');

		// Grupo derecho
		expect(state.right).toHaveLength(1);
		expect(state.right[0].id).toBe('item-right');

		// Desregistrar
		unregisterLeftHigh();
		const updatedState = get(taxorStatusBar);
		expect(updatedState.left).toHaveLength(1);
		expect(updatedState.left[0].id).toBe('item-left-low');

		unregisterLeftLow();
		unregisterRight();
		expect(get(taxorStatusBar).left).toHaveLength(0);
		expect(get(taxorStatusBar).right).toHaveLength(0);
	});

	it('soporta la API mutable createItem al estilo vscode.window.createStatusBarItem', () => {
		const item = taxorStatusBar.createItem('plugin-status', {
			alignment: 'right',
			priority: 20
		});

		// Inicialmente invisible hasta invocar show()
		expect(get(taxorStatusBar).right).toHaveLength(0);

		item.setText('Mesas: 4 ocupadas');
		item.setTooltip('Ver salones');
		item.setTone('info');
		item.show();

		let state = get(taxorStatusBar);
		expect(state.right).toHaveLength(1);
		expect(state.right[0].text).toBe('Mesas: 4 ocupadas');
		expect(state.right[0].tooltip).toBe('Ver salones');
		expect(state.right[0].tone).toBe('info');

		// Modificar texto reactivamente
		item.setText('Mesas: 5 ocupadas');
		state = get(taxorStatusBar);
		expect(state.right[0].text).toBe('Mesas: 5 ocupadas');

		// Ocultar
		item.hide();
		expect(get(taxorStatusBar).right).toHaveLength(0);

		// Desechar
		item.dispose();
		expect(taxorStatusBar.get('plugin-status')).toBeUndefined();
	});
});

