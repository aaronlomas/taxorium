import { describe, it, expect } from 'vitest';
import {
	isValidField,
	validateDni,
	validateEmail,
	validateField,
	validateRuc,
	validateTelefono,
	validateUbigeo,
	validationRules
} from './validation';

describe('validateRuc', () => {
	it('acepta RUC de persona natural y jurídica', () => {
		expect(validateRuc('10123456789').valid).toBe(true);
		expect(validateRuc('20123456789').valid).toBe(true);
	});

	it('rechaza prefijos, longitudes y caracteres inválidos', () => {
		expect(validateRuc('00123456789').valid).toBe(false);
		expect(validateRuc('2012345678').valid).toBe(false);
		expect(validateRuc('201234567890').valid).toBe(false);
		expect(validateRuc('20A23456789').valid).toBe(false);
	});

	it('deja pasar el valor vacío para que lo controle `required`', () => {
		expect(validateRuc('').valid).toBe(true);
	});
});

describe('validateDni', () => {
	it('exige exactamente 8 dígitos', () => {
		expect(validateDni('12345678').valid).toBe(true);
		expect(validateDni('1234567').valid).toBe(false);
		expect(validateDni('123456789').valid).toBe(false);
		expect(validateDni('1234ABCD').valid).toBe(false);
	});

	it('acepta el guion del cliente sin documento', () => {
		expect(validateDni('-').valid).toBe(true);
		expect(validateField('dni', '-').message).toBe('');
	});

	it('rechaza las secuencias de nueves que simulaban un DNI', () => {
		for (const valor of ['9', '99', '99999', '99999999', '999999999']) {
			expect(validateDni(valor).valid).toBe(false);
			expect(validateDni(valor).message).toMatch(/DNI/);
		}
	});

	it('deja pasar el valor vacío para que lo controle `required`', () => {
		expect(validateDni('').valid).toBe(true);
	});
});

describe('validateEmail', () => {
	it('acepta correos con formato habitual', () => {
		expect(validateEmail('contacto@empresa.com').valid).toBe(true);
		expect(validateEmail('usuario.nombre+etiqueta@sub.dominio.pe').valid).toBe(true);
	});

	it('rechaza correos incompletos', () => {
		expect(validateEmail('sin-arroba.com').valid).toBe(false);
		expect(validateEmail('usuario@dominio').valid).toBe(false);
		expect(validateEmail('usuario @dominio.com').valid).toBe(false);
	});
});

describe('validateTelefono', () => {
	it('acepta separadores habituales y prefijo internacional', () => {
		expect(validateTelefono('01-234-5678').valid).toBe(true);
		expect(validateTelefono('987 654 321').valid).toBe(true);
		expect(validateTelefono('(01) 234 5678').valid).toBe(true);
		expect(validateTelefono('+51 987 654 321').valid).toBe(true);
	});

	it('rechaza letras y longitudes fuera de rango', () => {
		expect(validateTelefono('abc').valid).toBe(false);
		expect(validateTelefono('123').valid).toBe(false);
		expect(validateTelefono('+1234567890123456').valid).toBe(false);
	});
});

describe('validateUbigeo', () => {
	it('exige exactamente 6 dígitos', () => {
		expect(validateUbigeo('150101').valid).toBe(true);
		expect(validateUbigeo('15010').valid).toBe(false);
		expect(validateUbigeo('15010A').valid).toBe(false);
	});
});

describe('validateField', () => {
	it('devuelve un mensaje útil cuando el valor es inválido', () => {
		const result = validateField('ruc', '123');
		expect(result.valid).toBe(false);
		expect(result.message).toMatch(/RUC/);
	});

	it('expone todas las reglas del registro', () => {
		expect(Object.keys(validationRules)).toEqual(['ruc', 'dni', 'email', 'telefono', 'ubigeo']);
		expect(isValidField('email', 'a@b.co')).toBe(true);
		expect(isValidField('email', 'a@b')).toBe(false);
	});
});
