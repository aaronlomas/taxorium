/**
 * Validaciones centralizadas de datos de entrada.
 *
 * Cada validador recibe el valor crudo del campo y devuelve un resultado con
 * `valid` y un `message` listo para mostrarse. Los valores vacíos se consideran
 * válidos aquí: la obligatoriedad la controla el atributo `required` del input.
 */

/** Nombres declarativos que acepta la prop `validation` de las primitivas. */
export type ValidationName = 'ruc' | 'dni' | 'email' | 'telefono' | 'ubigeo';

export interface ValidationResult {
	/** Indica si el valor cumple la regla. */
	valid: boolean;
	/** Mensaje de error para el usuario; vacío cuando el valor es válido. */
	message: string;
}

export type Validator = (value: string) => ValidationResult;

const VALID: ValidationResult = { valid: true, message: '' };

function invalid(message: string): ValidationResult {
	return { valid: false, message };
}

/**
 * RUC (SUNAT): 11 dígitos que empiezan con `10` (persona natural) o `20`
 * (persona jurídica).
 */
export function validateRuc(value: string): ValidationResult {
	const ruc = value.trim();
	if (ruc === '') return VALID;

	return /^(10|20)\d{9}$/.test(ruc) ? VALID : invalid('RUC Inválido.');
}

/** DNI (RENIEC): exactamente 8 dígitos, o `-` para el cliente sin documento. */
export function validateDni(value: string): ValidationResult {
	const dni = value.trim();
	if (dni === '') return VALID;

	// "Clientes Varios" usa el guion como marcador de "sin documento". Ya no se
	// aceptan secuencias de nueves inventadas para simular un DNI.
	if (dni === '-') return VALID;
	if (/^9+$/.test(dni)) return invalid('DNI Inválido.');

	return /^\d{8}$/.test(dni) ? VALID : invalid('DNI Inválido.');
}

/** Correo electrónico con formato `usuario@dominio.ext`. */
export function validateEmail(value: string): ValidationResult {
	const email = value.trim();
	if (email === '') return VALID;

	return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) ? VALID : invalid('Correo electrónico inválido.');
}

/**
 * Teléfono: admite `+`, espacios, guiones, puntos y paréntesis como
 * separadores. Luego de limpiarlos deben quedar entre 6 y 15 dígitos.
 */
export function validateTelefono(value: string): ValidationResult {
	const telefono = value.trim();
	if (telefono === '') return VALID;

	const digits = telefono.replace(/[\s().-]/g, '');
	return /^\+?\d{6,15}$/.test(digits) ? VALID : invalid('Número Inválido.');
}

/** Ubigeo (INEI): exactamente 6 dígitos. */
export function validateUbigeo(value: string): ValidationResult {
	const ubigeo = value.trim();
	if (ubigeo === '') return VALID;

	return /^\d{6}$/.test(ubigeo) ? VALID : invalid('El ubigeo no tiene 6 dígitos.');
}

/** Registro de reglas disponibles, indexado por el nombre usado en `validation`. */
export const validationRules: Record<ValidationName, Validator> = {
	ruc: validateRuc,
	dni: validateDni,
	email: validateEmail,
	telefono: validateTelefono,
	ubigeo: validateUbigeo
};

/** Ejecuta una regla por nombre y devuelve el resultado completo. */
export function validateField(name: ValidationName, value: string): ValidationResult {
	return validationRules[name](value);
}

/** Atajo booleano para comprobaciones puntuales (por ejemplo, antes de guardar). */
export function isValidField(name: ValidationName, value: string): boolean {
	return validateField(name, value).valid;
}
