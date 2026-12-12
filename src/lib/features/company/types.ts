/**
 * Identidad pública del emisor que necesita cualquier terminal.
 *
 * En el servidor se deriva del tenant (Supabase); en una caja llega desde
 * `GET /api/company` y se cachea en `localStorage` para seguir vendiendo si el
 * servidor no responde en ese momento. Nunca incluye credenciales SOL ni la
 * clave del certificado.
 */
export interface EmpresaEmisor {
	ruc: string;
	razon_social: string;
	nombre_comercial?: string | null;
	ubigeo?: string | null;
	direccion?: string | null;
	departamento?: string | null;
	provincia?: string | null;
	distrito?: string | null;
	telefono?: string | null;
	telefono2?: string | null;
	email?: string | null;
	logo_url?: string | null;
}
