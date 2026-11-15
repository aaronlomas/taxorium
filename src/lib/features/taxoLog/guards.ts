import { taxoLog } from './store';

let installed = false;

/**
 * Registra los errores no capturados del frontend (capa `svelte_ui`) para que
 * lleguen al log central en lugar de perderse en la consola del webview.
 */
export function initGlobalLogHandlers(): () => void {
	if (typeof window === 'undefined' || installed) return () => {};
	installed = true;

	const handleError = (event: ErrorEvent) => {
		taxoLog.log('error', event.message || 'Error no capturado en la interfaz', 'ui', {
			layer: 'svelte_ui',
			event: 'window_error',
			context: {
				filename: event.filename,
				lineno: event.lineno,
				colno: event.colno
			},
			error: event.error ?? event.message
		});
	};

	const handleRejection = (event: PromiseRejectionEvent) => {
		const reason = event.reason;
		taxoLog.log('error', 'Promesa rechazada sin manejar', 'ui', {
			layer: 'svelte_ui',
			event: 'unhandled_rejection',
			error: reason
		});
	};

	window.addEventListener('error', handleError);
	window.addEventListener('unhandledrejection', handleRejection);

	return () => {
		window.removeEventListener('error', handleError);
		window.removeEventListener('unhandledrejection', handleRejection);
		installed = false;
	};
}
