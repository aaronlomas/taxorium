/** Extrae un mensaje legible de errores nativos, de Supabase/PostgREST y de objetos planos. */
export function extractErrorMessage(error: unknown, fallback = 'Error desconocido'): string {
	if (error instanceof Error) return error.message || fallback;
	if (typeof error === 'string') return error || fallback;

	if (error && typeof error === 'object' && 'message' in error) {
		const message = (error as { message?: unknown }).message;
		if (typeof message === 'string' && message.trim()) return message;
	}

	try {
		const serialized = JSON.stringify(error);
		if (serialized && serialized !== '{}') return serialized;
	} catch {
		// El valor no es serializable: se usa el mensaje alternativo.
	}

	return fallback;
}
