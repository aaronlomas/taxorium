import { describe, expect, it } from 'vitest';
import { formatAmountInWords } from '../invoice/amountToText';

describe('formatAmountInWords', () => {
	it('formats PEN amounts with the expected SUNAT-style text', () => {
		expect(formatAmountInWords(17.5, 'PEN')).toBe('DIECISIETE Y 50/100 SOLES');
	});

	it('formats USD amounts with the official currency label', () => {
		expect(formatAmountInWords(100, 'USD')).toBe('CIEN Y 00/100 DÓLARES AMERICANOS');
	});

	it('keeps cents as a fraction over a hundred', () => {
		expect(formatAmountInWords(0.01, 'PEN')).toBe('CERO Y 01/100 SOLES');
	});
});
