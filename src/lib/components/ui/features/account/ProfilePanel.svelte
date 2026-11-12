<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { currentUser } from '$lib/features/auth';
	import { currentTenant } from '$lib/features/tenant';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import {
		licenseStore,
		licenseExpiresAt,
		licenseExpired,
		licenseValid,
		leaseExpiry
	} from '$lib/features/license';
	import { IconKey, IconMail, IconBuilding, IconEdit } from '@tabler/icons-svelte';
	import ModalCompany from '$lib/components/ui/features/account/company/ModalCompany.svelte';

	let modalCompanyOpen = $state(false);
	let avatarShape = $state<'rounded' | 'square'>('rounded');
	let dominioAsignado = $state('…');

	function formatDate(date: Date | null): string {
		if (!date) return '—';
		return date.toLocaleDateString('es-PE', { day: '2-digit', month: 'short', year: 'numeric' });
	}

	function conProtocolo(direccion: string): string {
		return direccion.startsWith('http://') || direccion.startsWith('https://')
			? direccion
			: `http://${direccion}`;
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
				{#if $currentTenant.direccion}
					<div class="flex w-full items-center gap-x-2">
						<IconBuilding size={14} />
						<span class="text-sm">{$currentTenant.direccion}</span>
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
			class="flex cursor-pointer items-center justify-center gap-2 hover:text-green-400"
			onclick={() => (modalCompanyOpen = true)}
		>
			<IconEdit size={18} />
			<span>Editar Información</span>
		</button>
	</div>

	<!-- PERFIL -->
	<div
		class="grid h-full items-center justify-center overflow-scroll rounded-md border border-brand-border"
	>
		<div
			class={`flex size-52 items-center justify-center overflow-hidden border-2 border-brand-border text-center text-5xl font-semibold text-brand-text-primary ${
				avatarShape === 'rounded' ? 'rounded-full' : 'rounded-md'
			}`}
		>
			<span>{$currentTenant?.razon_social?.trim()?.charAt(0)?.toUpperCase() ?? 'T'}</span>
		</div>
		<div class="flex justify-center gap-2 text-center">
			<button>
				Subir Logo
			</button>
			<button
				class="cursor-pointer hover:text-brand-text-primary"
				onclick={() => (avatarShape = avatarShape === 'rounded' ? 'square' : 'rounded')}
			>
				{avatarShape === 'rounded' ? 'Cambiar forma' : 'Revertir'}
			</button>
		</div>
	</div>
</div>

<!-- Modal: Configuración de Empresa -->
<ModalCompany bind:isOpen={modalCompanyOpen} onClose={() => (modalCompanyOpen = false)} />
