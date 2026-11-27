import { describe, expect, it } from 'vitest';
import { computeHintPosition } from './hintPosition';

const VIEWPORT = { width: 1000, height: 700 };
const TOOLTIP = { width: 160, height: 32 };

describe('computeHintPosition', () => {
	it('en modo auto elige top centrado cuando hay espacio suficiente', () => {
		const res = computeHintPosition({
			trigger: { top: 300, left: 450, right: 490, bottom: 330, width: 40, height: 30 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT
		});

		expect(res).toEqual({
			side: 'top',
			align: 'center',
			x: 390,
			y: 260
		});
	});

	it('en modo auto cambia a bottom cuando top colisiona con el borde superior', () => {
		const res = computeHintPosition({
			trigger: { top: 10, left: 450, right: 490, bottom: 38, width: 40, height: 28 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT
		});

		expect(res.side).toBe('bottom');
		expect(res.y).toBe(46);
	});

	it('respeta side manual cuando cabe y voltea al opuesto solo si colisiona', () => {
		const fitsLeft = computeHintPosition({
			trigger: { top: 300, left: 300, right: 340, bottom: 330, width: 40, height: 30 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT,
			side: 'left'
		});
		expect(fitsLeft.side).toBe('left');
		expect(fitsLeft.x).toBe(132);

		const flipsRight = computeHintPosition({
			trigger: { top: 300, left: 20, right: 60, bottom: 330, width: 40, height: 30 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT,
			side: 'left'
		});
		expect(flipsRight.side).toBe('right');
		expect(flipsRight.x).toBe(68);
	});

	it('desplaza dentro del viewport cuando un tooltip ancho choca en el borde lateral', () => {
		const res = computeHintPosition({
			trigger: { top: 300, left: 950, right: 990, bottom: 330, width: 40, height: 30 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT,
			side: 'top',
			align: 'center'
		});

		expect(res.side).toBe('top');
		// viewport.width (1000) - tooltip.width (160) - padding (8) = 832
		expect(res.x).toBe(832);
	});

	it('respeta posicionamiento estrictamente manual cuando avoidCollisions es false', () => {
		const res = computeHintPosition({
			trigger: { top: 10, left: 10, right: 50, bottom: 40, width: 40, height: 30 },
			tooltip: TOOLTIP,
			viewport: VIEWPORT,
			side: 'top',
			align: 'start',
			avoidCollisions: false
		});

		expect(res).toEqual({
			side: 'top',
			align: 'start',
			x: 10,
			y: -30
		});
	});
});

