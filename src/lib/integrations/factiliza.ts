export type FactilizaDocType = 'dni' | 'ruc' | 'cee';

export interface FactilizaLookupResult {
	nombre: string;
	nombre_comercial?: string;
	direccion?: string;
	departamento?: string;
	provincia?: string;
	distrito?: string;
}

interface FactilizaDniData {
	numero?: string;
	nombres?: string;
	apellido_paterno?: string;
	apellido_materno?: string;
	nombre_completo?: string;
	departamento?: string;
	provincia?: string;
	distrito?: string;
	direccion?: string;
	direccion_completa?: string;
}

interface FactilizaRucData {
	numero?: string;
	nombre_o_razon_social?: string;
	tipo_contribuyente?: string;
	estado?: string;
	condicion?: string;
	departamento?: string;
	provincia?: string;
	distrito?: string;
	direccion?: string;
	direccion_completa?: string;
}

interface FactilizaCeeData {
	numero?: string;
	nombres?: string;
	apellido_paterno?: string;
	apellido_materno?: string;
}

interface FactilizaResponse<T> {
	status: number;
	success: boolean;
	message?: string;
	data?: T;
}

const BASE_URL = 'https://api.factiliza.com/v1';

function getToken(): string {
	const token = import.meta.env.VITE_FACTILIZA_TOKEN as string | undefined;
	if (!token) {
		throw new Error('Token de Factiliza no configurado (VITE_FACTILIZA_TOKEN).');
	}
	return token;
}

function clean(value?: string | null): string | undefined {
	const v = value?.trim();
	return v ? v : undefined;
}

function buildPersonName(data: FactilizaDniData | FactilizaCeeData): string {
	const full = clean((data as FactilizaDniData).nombre_completo);
	if (full) return full;

	const nombres = clean(data.nombres);
	const apPaterno = clean(data.apellido_paterno);
	const apMaterno = clean(data.apellido_materno);
	const parts = [apPaterno, apMaterno, nombres].filter(Boolean);
	return parts.join(' ').trim();
}

function mapDni(data: FactilizaDniData): FactilizaLookupResult {
	return {
		nombre: buildPersonName(data),
		direccion: clean(data.direccion) ?? clean(data.direccion_completa),
		departamento: clean(data.departamento),
		provincia: clean(data.provincia),
		distrito: clean(data.distrito)
	};
}

function mapRuc(data: FactilizaRucData): FactilizaLookupResult {
	return {
		nombre: clean(data.nombre_o_razon_social) ?? '',
		direccion: clean(data.direccion) ?? clean(data.direccion_completa),
		departamento: clean(data.departamento),
		provincia: clean(data.provincia),
		distrito: clean(data.distrito)
	};
}

function mapCee(data: FactilizaCeeData): FactilizaLookupResult {
	return {
		nombre: buildPersonName(data)
	};
}

function endpointFor(type: FactilizaDocType, number: string): string {
	const n = encodeURIComponent(number.trim());
	switch (type) {
		case 'dni':
			return `${BASE_URL}/dni/info/${n}`;
		case 'ruc':
			return `${BASE_URL}/ruc/info/${n}`;
		case 'cee':
			return `${BASE_URL}/cee/info/${n}`;
	}
}

function normalizeTipoDocumento(tipoDocumento: string): string {
	const t = tipoDocumento.trim().toUpperCase();
	if (t === '1') return 'DNI';
	if (t === '6') return 'RUC';
	if (t === '4') return 'CE';
	return t;
}

export function factilizaTypeForDocument(tipoDocumento: string): FactilizaDocType | null {
	switch (normalizeTipoDocumento(tipoDocumento)) {
		case 'DNI':
			return 'dni';
		case 'RUC':
			return 'ruc';
		case 'CE':
			return 'cee';
		default:
			return null;
	}
}

export function validateDocumentNumber(tipoDocumento: string, numero: string): string | null {
	const n = numero.trim();
	if (!n) return 'Ingresa el número de documento.';

	const tipo = normalizeTipoDocumento(tipoDocumento);
	if (tipo === 'DNI' && !/^\d{8}$/.test(n)) {
		return 'El DNI debe tener 8 dígitos.';
	}
	if (tipo === 'RUC' && !/^\d{11}$/.test(n)) {
		return 'El RUC debe tener 11 dígitos.';
	}
	if (tipo === 'CE' && n.length < 8) {
		return 'El carnet de extranjería no es válido.';
	}
	return null;
}

export async function lookupDocument(
	tipoDocumento: string,
	numero: string
): Promise<FactilizaLookupResult> {
	const type = factilizaTypeForDocument(tipoDocumento);
	if (!type) {
		throw new Error('Tipo de documento no soportado para consulta Factiliza.');
	}

	const validationError = validateDocumentNumber(tipoDocumento, numero);
	if (validationError) {
		throw new Error(validationError);
	}

	const response = await fetch(endpointFor(type, numero.trim()), {
		method: 'GET',
		headers: {
			Authorization: `Bearer ${getToken()}`,
			Accept: 'application/json'
		}
	});

	let payload: FactilizaResponse<FactilizaDniData | FactilizaRucData | FactilizaCeeData> | null =
		null;
	try {
		payload = (await response.json()) as FactilizaResponse<
			FactilizaDniData | FactilizaRucData | FactilizaCeeData
		>;
	} catch {
		// ignore json parse error; handled below
	}

	if (!response.ok || !payload?.success || !payload.data) {
		const message = payload?.message || `No se pudo consultar el documento (${response.status}).`;
		throw new Error(message);
	}

	switch (type) {
		case 'dni':
			return mapDni(payload.data as FactilizaDniData);
		case 'ruc':
			return mapRuc(payload.data as FactilizaRucData);
		case 'cee':
			return mapCee(payload.data as FactilizaCeeData);
	}
}
