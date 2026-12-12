<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { currentUser } from '$lib/features/auth';
	import { currentTenant, tenantStore } from '$lib/features/tenant';
	import { formatearDireccionFiscal } from '$lib/features/company';
	import {
		LOGO_BANNER_MAX_WIDTH,
		LOGO_STANDARD_SIZE,
		companyLogo,
		companyLogoActions
	} from '$lib/features/companyLogo';
	import { taxoLog } from '$lib/features/taxoLog';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { extractErrorMessage } from '$lib/utilities/errors';
	import {
		licenseStore,
		licenseExpiresAt,
		licenseExpired,
		licenseValid,
		leaseExpiry
	} from '$lib/features/license';
	import { IconKey, IconMail, IconBuilding, IconEdit, IconUpload } from '@tabler/icons-svelte';
	import ModalCompany from '$lib/components/ui/features/account/company/ModalCompany.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';

	type LogoNotice = {
		title: string;
		message: string;
		tone: 'success' | 'danger';
	};

	const direccionFiscal = $derived(formatearDireccionFiscal($currentTenant));

	let modalCompanyOpen = $state(false);
	let dominioAsignado = $state('…');
	let uploadingLogo = $state(false);
	let notice = $state<LogoNotice | null>(null);
	let noticeOpen = $state(false);

	function formatDate(date: Date | null): string {
		if (!date) return '—';
		return date.toLocaleDateString('es-PE', { day: '2-digit', month: 'short', year: 'numeric' });
	}

	function conProtocolo(direccion: string): string {
		return direccion.startsWith('http://') || direccion.startsWith('https://')
			? direccion
			: `http://${direccion}`;
	}

	function showNotice(next: LogoNotice) {
		notice = next;
		noticeOpen = true;
	}

	async function handleUploadLogo() {
		if (uploadingLogo || !$currentTenant) return;

		uploadingLogo = true;
		try {
			const logoUrl = await companyLogoActions.select();
			if (!logoUrl) return;

			await tenantStore.updateTenant($currentTenant.id, { logo_url: logoUrl });
			taxoLog.info('Logo de la empresa actualizado', 'cuenta');
			showNotice({
				title: 'Logo actualizado',
				message:
					'Se guardó el logo centrado conservando su proporción. Puedes activar el modo banner o ajustar su forma en Plantillas.',
				tone: 'success'
			});
		} catch (err) {
			const detail = extractErrorMessage(err, 'No se pudo actualizar el logo.');
			const message = /logo_url|schema cache|does not exist/i.test(detail)
				? 'Falta aplicar la migración que agrega logo_url a la tabla tenants.'
				: detail;
			taxoLog.error(`No se pudo actualizar el logo: ${message}`, 'cuenta');
			showNotice({
				title: 'No se pudo subir el logo',
				message,
				tone: 'danger'
			});
		} finally {
			uploadingLogo = false;
		}
	}

	$effect(() => {
		const rol = $configStore.role;
		const ipServidor = $configStore.server_ip;

		if (rol === 'client') {
			dominioAsignado = ipServidor ? conProtocolo(ipServidor) : '—';
			return;
		}
		if (rol !== 'server') {
			dominioAsignado = '—';
			return;
		}

		let vivo = true;
		invoke<string>('get_local_ip')
			.then((direccion) => {
				if (vivo) dominioAsignado = conProtocolo(direccion);
			})
			.catch((e) => {
				console.error('No se pudo obtener la IP local:', e);
				if (vivo) dominioAsignado = '—';
			});

		return () => {
			vivo = false;
		};
	});
</script>

<div
	class="grid w-full grid-cols-2 gap-2 overflow-scroll rounded-b-md bg-brand-bg-primary p-2 text-sm text-brand-text-secondary"
>
	<!-- EMPRESA -->
	<!-- DETALLES -->
	<div class="grid">
		{#if $currentTenant}
			<div class="text-sm">
				<p class="text-brand-text-sky">Empresa</p>
				{#if direccionFiscal}
					<div class="flex w-full items-center gap-x-2">
						<IconBuilding size={14} />
						<span class="text-sm">{direccionFiscal}</span>
					</div>
				{/if}
			</div>
		{/if}
		{#if $currentTenant}
			<div class="text-sm">
				<p>{$currentTenant.razon_social}</p>
				{#if $currentTenant.nombre_comercial}
					<p>{$currentTenant.nombre_comercial}</p>
				{/if}
				<p>RUC {$currentTenant.ruc}</p>
			</div>
		{/if}

		<!-- Datos de la sesión -->
		<div class="text-sm">
			<h1 class="text-brand-text-sky">Usuario</h1>
			<div class="flex w-full items-center gap-x-2 text-sm">
				<IconMail size={14} />
				<span>{$currentUser?.email ?? '—'}</span>
			</div>
		</div>

		<!-- Licencia -->
		<div class="text-sm">
			<h1 class="text-brand-text-sky">Licencia</h1>
			<div class="flex w-full items-center gap-x-2 text-sm">
				<IconKey size={14} />
				<span
					>{$licenseStore.initialized
						? $licenseValid
							? 'Activa:'
							: 'Sin activar'
						: 'Verificando…'}</span
				>
				{#if $licenseValid}
					{#if $licenseExpiresAt === null}
						<span>Sin vencimiento</span>
					{:else if $licenseExpiresAt}
						{#if $licenseExpired}
							<span>
								Venció {formatDate($licenseExpiresAt)} · offline hasta
								{formatDate($leaseExpiry)}
							</span>
						{:else}
							<span>Vence {formatDate($licenseExpiresAt)}</span>
						{/if}
					{:else}
						<span class="text-brand-text-secondary">Vencimiento por sincronizar</span>
					{/if}
				{/if}
			</div>
		</div>

		<div>
			<div>
				<h1 class="text-sm text-brand-text-sky">Alcance de Usuario:</h1>
				<span class="text-sm">Administrador</span>
			</div>
			<div class="text-sm">
				<h1 class="text-brand-text-sky">Dominio Asignado:</h1>
				<span class="text-sm">{dominioAsignado}</span>
			</div>
		</div>
		<button
			class="mt-2 flex cursor-pointer justify-center hover:text-brand-text-white"
			onclick={() => (modalCompanyOpen = true)}
		>
			<IconEdit size={18} />
			Editar Información
		</button>
	</div>

	<!-- PERFIL -->
	<div
		class="grid h-full items-center justify-center overflow-scroll rounded-md border border-brand-border p-2"
	>
		<div
			class="flex size-52 items-center justify-center overflow-hidden rounded-full border-2 border-brand-border text-center text-5xl font-semibold text-brand-text-primary {$companyLogo
				? 'bg-white'
				: 'bg-brand-bg-secondary'}"
		>
			{#if $companyLogo}
				<img
					src={$companyLogo}
					alt="Logo de la empresa"
					class="size-full object-contain object-center"
				/>
			{:else}
				<span>{$currentTenant?.razon_social?.trim()?.charAt(0)?.toUpperCase() ?? 'T'}</span>
			{/if}
		</div>
		<div class="flex justify-center gap-2 text-center">
			<Hint
				text={`Recomendado: ${LOGO_STANDARD_SIZE} × ${LOGO_STANDARD_SIZE} px (o hasta ${LOGO_BANNER_MAX_WIDTH} × ${LOGO_STANDARD_SIZE} px para modo banner).`}
				side="top"
			>
				<Button
					variant="outline"
					size="sm"
					disabled={!$currentTenant || uploadingLogo}
					onclick={handleUploadLogo}
				>
					<IconUpload size={14} />
					{uploadingLogo ? 'Subiendo...' : 'Subir Logo'}
				</Button>
			</Hint>
		</div>
	</div>
</div>

<!-- Modal: Configuración de Empresa -->
<ModalCompany bind:isOpen={modalCompanyOpen} onClose={() => (modalCompanyOpen = false)} />

<Notifier
	bind:isOpen={noticeOpen}
	title={notice?.title ?? 'Logo'}
	tone={notice?.tone ?? 'info'}
	onClose={() => (notice = null)}
>
	{notice?.message ?? ''}
</Notifier>
