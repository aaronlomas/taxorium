import { describe, expect, it } from 'vitest';
import {
	LOGO_BANNER_MAX_WIDTH,
	LOGO_STANDARD_SIZE,
	calculateNormalizedLogoDimensions
} from './companyLogo';

describe('calculateNormalizedLogoDimensions', () => {
	it('mantiene 256x256 para logos cuadrados grandes sin recortar', () => {
		expect(calculateNormalizedLogoDimensions(1024, 1024)).toEqual({
			width: LOGO_STANDARD_SIZE,
			height: LOGO_STANDARD_SIZE
		});
	});

	it('conserva la proporcion de banners horizontales anchos sin recortar bordes', () => {
		expect(calculateNormalizedLogoDimensions(1280, 320)).toEqual({
			width: LOGO_BANNER_MAX_WIDTH,
			height: 160
		});

		expect(calculateNormalizedLogoDimensions(800, 400)).toEqual({
			width: 512,
			height: LOGO_STANDARD_SIZE
		});
	});

	it('conserva la proporcion de logos verticales sin recortar arriba ni abajo', () => {
		expect(calculateNormalizedLogoDimensions(300, 600)).toEqual({
			width: 128,
			height: LOGO_STANDARD_SIZE
		});
	});

	it('no agranda imagenes pequenas por encima de su resolucion original', () => {
		expect(calculateNormalizedLogoDimensions(200, 80)).toEqual({
			width: 200,
			height: 80
		});
	});
});

