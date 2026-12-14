import { createClient } from 'jsr:@supabase/supabase-js@2';

const LEASE_DURATION_DAYS = 7;

const CORS = {
	'Access-Control-Allow-Origin': '*',
	'Access-Control-Allow-Methods': 'POST, OPTIONS',
	'Access-Control-Allow-Headers': 'Content-Type, Authorization'
};

function json(data: unknown, status = 200) {
	return new Response(JSON.stringify(data), {
		status,
		headers: { 'Content-Type': 'application/json', ...CORS }
	});
}

const LICENSE_PRIVATE_KEY_PEM = Deno.env.get('LICENSE_PRIVATE_KEY_PEM');

function pemToDer(pem: string): Uint8Array {
	const b64 = pem.replace(/-----[A-Z ]+-----/g, '').replace(/\s+/g, '');
	const bin = atob(b64);
	const bytes = new Uint8Array(bin.length);
	for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
	return bytes;
}

function base64UrlEncode(bytes: Uint8Array): string {
	let bin = '';
	for (const byte of bytes) bin += String.fromCharCode(byte);
	return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function decodeTokenPayload(token: string): unknown {
	const payloadPart = token.split('.')[0] ?? '';
	const b64 = payloadPart.replace(/-/g, '+').replace(/_/g, '/');
	const padded = b64 + '='.repeat((4 - (b64.length % 4)) % 4);
	return JSON.parse(atob(padded));
}

async function firmarLease(payload: unknown): Promise<string> {
	if (!LICENSE_PRIVATE_KEY_PEM) {
		throw new Error('LICENSE_PRIVATE_KEY_PEM no está configurado en Supabase Secrets.');
	}
	const payloadBytes = new TextEncoder().encode(JSON.stringify(payload));
	const key = await crypto.subtle.importKey(
		'pkcs8',
		pemToDer(LICENSE_PRIVATE_KEY_PEM),
		{ name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' },
		false,
		['sign']
	);
	const signature = await crypto.subtle.sign('RSASSA-PKCS1-v1_5', key, payloadBytes);
	return `${base64UrlEncode(payloadBytes)}.${base64UrlEncode(new Uint8Array(signature))}`;
}

Deno.serve(async (req: Request) => {
	if (req.method === 'OPTIONS') {
		return new Response(null, { status: 204, headers: CORS });
	}

	if (req.method !== 'POST') {
		return json({ error: 'Método no permitido' }, 405);
	}

	let body: { lease_token?: string; device_id?: string };
	try {
		body = await req.json();
	} catch {
		return json({ error: 'JSON inválido' }, 400);
	}

	const { lease_token, device_id } = body;

	if (!lease_token || !device_id) {
		return json({ error: 'lease_token y device_id son requeridos' }, 400);
	}

	// Decodificar el lease token
	let leasePayload: {
		license_id: string;
		tenant_id: string;
		device_id: string;
		expires_at: string;
	};

	try {
		leasePayload = decodeTokenPayload(lease_token) as typeof leasePayload;
	} catch {
		return json({ error: 'Token inválido' }, 400);
	}

	if (leasePayload.device_id !== device_id) {
		return json({ error: 'Token no corresponde a este dispositivo' }, 403);
	}

	const supabase = createClient(
		Deno.env.get('SUPABASE_URL')!,
		Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')!
	);

	// Verificar que la licencia sigue activa y no revocada
	const { data: license, error: licenseError } = await supabase
		.from('licenses')
		.select('id, activa, revocada, expiry_at')
		.eq('id', leasePayload.license_id)
		.eq('device_id', device_id)
		.maybeSingle();

	if (licenseError || !license) {
		return json({ error: 'Licencia no válida o no asignada a este dispositivo.' }, 403);
	}

	if (license.revocada || !license.activa) {
		return json({ error: 'Licencia revocada o desactivada. Contacta al soporte.' }, 403);
	}

	if (license.expiry_at && new Date(license.expiry_at) < new Date()) {
		return json({ error: 'Licencia vencida. Renueva tu suscripción.' }, 403);
	}

	// Actualizar heartbeat
	await supabase
		.from('licenses')
		.update({ last_heartbeat_at: new Date().toISOString() })
		.eq('id', license.id);

	// Emitir nuevo lease token limitado por LEASE_DURATION_DAYS o expiry_at
	const leaseLimit = new Date();
	leaseLimit.setDate(leaseLimit.getDate() + LEASE_DURATION_DAYS);

	let newExpiresAt = leaseLimit;
	if (license.expiry_at) {
		const licenseExpiry = new Date(license.expiry_at);
		if (licenseExpiry < leaseLimit) {
			newExpiresAt = licenseExpiry;
		}
	}

	let newLeaseToken: string;
	try {
		newLeaseToken = await firmarLease({
			license_id: leasePayload.license_id,
			tenant_id: leasePayload.tenant_id,
			device_id,
			expires_at: newExpiresAt.toISOString(),
			issued_at: new Date().toISOString(),
			// Se relee de la BD en cada renovación; null = sin vencimiento.
			license_expiry_at: license.expiry_at
		});
	} catch (error) {
		console.error('Error al firmar lease:', error);
		return json({ error: 'No se pudo firmar el token de licencia.' }, 500);
	}

	return json({
		success: true,
		lease_token: newLeaseToken,
		expires_at: newExpiresAt.toISOString(),
		license_expiry_at: license.expiry_at
	});
});
