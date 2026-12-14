<script lang="ts">
	import { untrack } from 'svelte';
	import { auth } from '$lib/features/auth';
	import { currentTenant, tenantStore } from '$lib/features/tenant';
	import FormCompany from '$lib/components/ui/features/account/company/FormCompany.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
	import { guardarCredencialesSunat } from '$lib/features/vouchers/sunatCredentials';
	import { isValidField } from '$lib/components/core/validation';
	import { extractErrorMessage } from '$lib/utilities/errors';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	let { isOpen = $bindable(), onClose }: { isOpen: boolean; onClose: () => void } = $props();

	let ruc = $state('');
	let razonSocial = $state('');
	let nombreComercial = $state('');
	let departamento = $state('');
	let provincia = $state('');
	let distrito = $state('');
	let direccion = $state('');
	let telefono = $state('');
	let telefono2 = $state('');
	let email = $state('');

	// Campos SUNAT
	let ubigeo = $state('');
	let usuarioSol = $state('');
	let claveSol = $state('');

	// certificado_path y clave_cert viven en SQLite local (sin internet).
	let certificadoPath = $state('');
	let certificadoPassword = $state('');

	let saving = $state(false);
	let errorMsg = $state('');
	let successMsg = $state('');

	// Cada vez que se abre el modal recargamos los datos actuales del tenant
	// (puede haber llegado de Supabase después del primer montaje) y del SQLite local.
	$effect(() => {
		if (!isOpen) return;

		untrack(() => {
			ruc = $currentTenant?.ruc ?? '';
			razonSocial = $currentTenant?.razon_social ?? '';
			nombreComercial = $currentTenant?.nombre_comercial ?? '';
			departamento = $currentTenant?.departamento ?? '';
			provincia = $currentTenant?.provincia ?? '';
			distrito = $currentTenant?.distrito ?? '';
			direccion = $currentTenant?.direccion ?? '';
			telefono = $currentTenant?.telefono ?? '';
			telefono2 = $currentTenant?.telefono2 ?? '';
			email = $currentTenant?.email ?? '';
			ubigeo = $currentTenant?.ubigeo ?? '';
			usuarioSol = $currentTenant?.usuario_sol ?? '';
			claveSol = $currentTenant?.clave_sol ?? '';

			errorMsg = '';
			successMsg = '';

			// Config local del backend (sin secretos en localStorage)
			(async () => {
				try {
					const cfg = await configLocalClient.getAll();
					certificadoPath = cfg.certificado_path ?? '';
					certificadoPassword = cfg.clave_cert ?? '';
				} catch {
					certificadoPath = $currentTenant?.certificado_path ?? '';
					certificadoPassword = '';
				}
			})();
		});
	});

	async function handleSelectCertificado() {
		try {
			const selected = await open({
				multiple: false,
				filters: [{ name: 'Certificados', extensions: ['p12', 'pfx'] }]
			});
			if (selected && typeof selected === 'string') {
				certificadoPath = selected;
			}
		} catch (err) {
			console.error('Error al seleccionar certificado:', err);
		}
	}

	async function handleSave() {
		errorMsg = '';
		successMsg = '';

		if (!ruc || !isValidField('ruc', ruc)) {
			errorMsg = 'Ingresa un RUC válido (11 dígitos).';
			return;
		}
		if (!razonSocial.trim()) {
			errorMsg = 'La razón social es obligatoria.';
			return;
		}
		if (!direccion.trim()) {
			errorMsg = 'La dirección fiscal es obligatoria.';
			return;
		}
		if (!departamento.trim() || !provincia.trim() || !distrito.trim()) {
			errorMsg = 'Selecciona el departamento, la provincia y el distrito del domicilio fiscal.';
			return;
		}

		saving = true;
		try {
			// 1. Guardar datos de empresa en Supabase (requiere internet solo aquí)
			if ($currentTenant) {
				await tenantStore.updateTenant($currentTenant.id, {
					ruc,
					razon_social: razonSocial.trim(),
					nombre_comercial: nombreComercial.trim() || null,
					direccion: direccion.trim(),
					departamento: departamento.trim() || null,
					provincia: provincia.trim() || null,
					distrito: distrito.trim() || null,
					telefono: telefono.trim() || null,
					telefono2: telefono2.trim() || null,
					email: email.trim() || null,
					ubigeo: ubigeo.trim() || null,
					usuario_sol: usuarioSol.trim() || null,
					clave_sol: claveSol.trim() || null
				});
			} else {
				if (!$auth.user) {
					errorMsg = 'Debes iniciar sesión primero.';
					saving = false;
					return;
				}
				const tenant = await tenantStore.create($auth.user.id, {
					user_id: $auth.user.id,
					ruc,
					razon_social: razonSocial.trim(),
					nombre_comercial: nombreComercial.trim() || null,
					direccion: direccion.trim(),
					departamento: departamento.trim() || null,
					provincia: provincia.trim() || null,
					distrito: distrito.trim() || null,
					telefono: telefono.trim() || null,
					telefono2: telefono2.trim() || null,
					email: email.trim() || null,
					ubigeo: ubigeo.trim() || null,
					usuario_sol: usuarioSol.trim() || null,
					clave_sol: claveSol.trim() || null,
					configurado: true,
					activo: true
				});
				if (tenant) {
					await tenantStore.markConfigured(tenant.id);
				}
			}

			// 2. Guardar certificado y contraseña en SQLite LOCAL (independiente de internet)
			// Fallo aquí no impide guardar los datos de empresa — se avisa aparte.
			try {
				if (certificadoPath.trim()) {
					await configLocalClient.set('certificado_path', certificadoPath.trim());
				}
				if (certificadoPassword) {
					await configLocalClient.set('clave_cert', certificadoPassword);
				}
			} catch (localErr) {
				console.warn('No se pudo guardar la configuración local del certificado:', localErr);
			}

			// 3. Guardar credenciales SOL en el llavero del backend
			try {
				await guardarCredencialesSunat({
					ruc,
					usuario_sol: usuarioSol,
					clave_sol: claveSol
				});
			} catch (sunatErr) {
				console.warn('No se pudieron guardar las credenciales SUNAT en el llavero:', sunatErr);
			}

			successMsg = 'Configuración guardada correctamente.';
		} catch (err: unknown) {
			const msg = extractErrorMessage(err);
			if (msg.includes('duplicate') || msg.includes('unique')) {
				errorMsg = 'Ya existe una empresa registrada con ese RUC.';
			} else {
				errorMsg = `Error: ${msg}`;
			}
		} finally {
			saving = false;
			if (successMsg) {
				setTimeout(() => {
					successMsg = '';
				}, 3000);
			}
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Configuración de Empresa">
	<Scroll orientation="vertical" class="min-h-0">
		<div>
			<p class="px-2 pt-2 text-sm leading-relaxed text-brand-text-secondary">
				Esta información se mostrará en los comprobantes.
			</p>
			<FormCompany
				bind:ruc
				bind:razonSocial
				bind:nombreComercial
				bind:departamento
				bind:provincia
				bind:distrito
				bind:direccion
				bind:telefono
				bind:telefono2
				bind:email
				bind:ubigeo
				bind:usuarioSol
				bind:claveSol
				bind:certificadoPath
				bind:certificadoPassword
				onSelectCertificado={handleSelectCertificado}
				onSave={handleSave}
				{saving}
			>
				{#snippet messages()}
					{#if errorMsg}
						<div
							class="flex items-start gap-2 rounded-lg border border-red-500/20 bg-red-500/10 p-3 text-sm text-red-400"
						>
							<svg width="16" height="16" viewBox="0 0 16 16" fill="none" class="mt-0.5 shrink-0">
								<circle cx="8" cy="8" r="7" stroke="currentColor" stroke-width="1.5" />
								<path
									d="M8 5v4M8 11v.5"
									stroke="currentColor"
									stroke-width="1.5"
									stroke-linecap="round"
								/>
							</svg>
							{errorMsg}
						</div>
					{/if}

					{#if successMsg}
						<div
							class="flex items-start gap-2 rounded-lg border border-emerald-500/20 bg-emerald-500/10 p-3 text-sm text-emerald-400"
						>
							<svg width="16" height="16" viewBox="0 0 16 16" fill="none" class="mt-0.5 shrink-0">
								<circle cx="8" cy="8" r="7" stroke="currentColor" stroke-width="1.5" />
								<path
									d="M5 8l2 2 4-4"
									stroke="currentColor"
									stroke-width="1.5"
									stroke-linecap="round"
									stroke-linejoin="round"
								/>
							</svg>
							{successMsg}
						</div>
					{/if}
				{/snippet}
			</FormCompany>
		</div>
	</Scroll>
</Modal>
