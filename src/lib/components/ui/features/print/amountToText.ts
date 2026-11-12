const UNIDADES = [
	'CERO',
	'UNO',
	'DOS',
	'TRES',
	'CUATRO',
	'CINCO',
	'SEIS',
	'SIETE',
	'OCHO',
	'NUEVE'
];

const DIEZ_A_DIECINUEVE = [
	'DIEZ',
	'ONCE',
	'DOCE',
	'TRECE',
	'CATORCE',
	'QUINCE',
	'DIECISEIS',
	'DIECISIETE',
	'DIECIOCHO',
	'DIECINUEVE'
];

const DECENAS = [
	'',
	'',
	'VEINTE',
	'TREINTA',
	'CUARENTA',
	'CINCUENTA',
	'SESENTA',
	'SETENTA',
	'OCHENTA',
	'NOVENTA'
];

const CENTENAS = [
	'',
	'',
	'DOSCIENTOS',
	'TRESCIENTOS',
	'CUATROCIENTOS',
	'QUINIENTOS',
	'SEISCIENTOS',
	'SETECIENTOS',
	'OCHOCIENTOS',
	'NOVECIENTOS'
];

function convertirHasta999(value: number): string {
	if (value === 0) return 'CERO';
	if (value < 10) return UNIDADES[value];
	if (value < 20) return DIEZ_A_DIECINUEVE[value - 10];
	if (value < 30) {
		const unidades = value - 20;
		return unidades === 0 ? 'VEINTE' : `VEINTE ${UNIDADES[unidades]}`;
	}
	if (value < 100) {
		const decena = Math.floor(value / 10);
		const unidades = value % 10;
		const decenaNombre = DECENAS[decena];
		return unidades === 0 ? decenaNombre : `${decenaNombre} Y ${UNIDADES[unidades]}`;
	}
	if (value === 100) return 'CIEN';
	if (value < 200) {
		return `CIENTO ${convertirHasta999(value - 100)}`.trim();
	}
	const centena = Math.floor(value / 100);
	const resto = value % 100;
	if (resto === 0) {
		return CENTENAS[centena];
	}
	return `${CENTENAS[centena]} ${convertirHasta999(resto)}`;
}

function convertirNumero(value: number): string {
	if (value === 0) return 'CERO';

	const millones = Math.floor(value / 1_000_000);
	const miles = Math.floor((value % 1_000_000) / 1_000);
	const resto = value % 1_000;

	const parts: string[] = [];

	if (millones > 0) {
		parts.push(`${convertirHasta999(millones)} ${millones === 1 ? 'MILLÓN' : 'MILLONES'}`);
	}

	if (miles > 0) {
		parts.push(`${convertirHasta999(miles)} MIL`);
	}

	if (resto > 0) {
		parts.push(convertirHasta999(resto));
	}

	return parts.join(' ');
}

export function formatAmountInWords(amount: number, currency: string): string {
	const safeAmount = Number.isFinite(amount) ? Math.abs(amount) : 0;
	const entero = Math.floor(safeAmount);
	const centavos = Math.round((safeAmount - entero) * 100);

	const moneda = currency === 'USD' ? 'DÓLARES AMERICANOS' : currency === 'EUR' ? 'EUROS' : 'SOLES';

	return `${convertirNumero(entero).toUpperCase()} Y ${String(centavos).padStart(2, '0')}/100 ${moneda}`;
}
