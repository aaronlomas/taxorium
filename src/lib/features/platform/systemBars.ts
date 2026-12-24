interface TaxoriumSafeAreaBridge {
	setDarkMode?: (dark: boolean) => void;
}

/**
 * Sincroniza el tema claro/oscuro de la interfaz con los iconos de las barras
 * del sistema Android. En escritorio y navegador no hace nada.
 */
export function sincronizarBarrasSistema(oscuro: boolean) {
	if (typeof window === 'undefined') return;
	const bridge = (window as unknown as { TaxoriumSafeArea?: TaxoriumSafeAreaBridge })
		.TaxoriumSafeArea;
	bridge?.setDarkMode?.(oscuro);
}
