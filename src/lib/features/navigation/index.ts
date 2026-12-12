import { writable } from 'svelte/store';
import type { ElementoNavegacion } from '$lib/components/ui/navigation/sidebar/navigation';

export const activeOption = writable<ElementoNavegacion | null>(null);

/**
 * Solicitud de navegación programática desde cualquier vista.
 * La página de la aplicación la consume y abre (o activa) la pestaña solicitada.
 */
export const solicitudNavegacion = writable<ElementoNavegacion | null>(null);

/** Controla la visibilidad de la opción de rubros en los controles principales. */
export const showRubrosSection = writable(true);

export function toggleShowRubrosSection(): void {
	showRubrosSection.update((value) => !value);
}

/** Solicita abrir una opción del menú por su nombre visible. */
export function navegarA(nombre: string): void {
	solicitudNavegacion.set({ nombre });
}
