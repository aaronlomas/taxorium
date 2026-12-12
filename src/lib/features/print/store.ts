import { writable } from 'svelte/store';

function createTemplateEditorStore() {
	const editTemplateEnabled = writable(false);
	const showLogoSettings = writable(false);
	const showHeaderSettings = writable(false);
	const showFringeSettings = writable(false);
	const showSalesDataSettings = writable(false);
	const showSalesDetailsSettings = writable(false);
	const showTotalsSettings = writable(false);
	const showFooterSettings = writable(false);

	function closeAllSettings() {
		showLogoSettings.set(false);
		showHeaderSettings.set(false);
		showFringeSettings.set(false);
		showSalesDataSettings.set(false);
		showSalesDetailsSettings.set(false);
		showTotalsSettings.set(false);
		showFooterSettings.set(false);
	}

	return {
		editTemplateEnabled: { subscribe: editTemplateEnabled.subscribe },
		showLogoSettings: { subscribe: showLogoSettings.subscribe },
		showHeaderSettings: { subscribe: showHeaderSettings.subscribe },
		showFringeSettings: { subscribe: showFringeSettings.subscribe },
		showSalesDataSettings: { subscribe: showSalesDataSettings.subscribe },
		showSalesDetailsSettings: { subscribe: showSalesDetailsSettings.subscribe },
		showTotalsSettings: { subscribe: showTotalsSettings.subscribe },
		showFooterSettings: { subscribe: showFooterSettings.subscribe },
		toggleEditTemplate() {
			editTemplateEnabled.update((value) => {
				const next = !value;
				if (!next) closeAllSettings();
				return next;
			});
		},
		setEditTemplate(value: boolean) {
			editTemplateEnabled.set(value);
			if (!value) closeAllSettings();
		},
		toggleLogoSettings() {
			showLogoSettings.update((value) => !value);
		},
		toggleHeaderSettings() {
			showHeaderSettings.update((value) => !value);
		},
		toggleFringeSettings() {
			showFringeSettings.update((value) => !value);
		},
		toggleSalesDataSettings() {
			showSalesDataSettings.update((value) => !value);
		},
		toggleSalesDetailsSettings() {
			showSalesDetailsSettings.update((value) => !value);
		},
		toggleTotalsSettings() {
			showTotalsSettings.update((value) => !value);
		},
		toggleFooterSettings() {
			showFooterSettings.update((value) => !value);
		},
		setLogoSettings(value: boolean) {
			showLogoSettings.set(value);
		},
		setHeaderSettings(value: boolean) {
			showHeaderSettings.set(value);
		},
		setFringeSettings(value: boolean) {
			showFringeSettings.set(value);
		},
		setSalesDataSettings(value: boolean) {
			showSalesDataSettings.set(value);
		},
		setSalesDetailsSettings(value: boolean) {
			showSalesDetailsSettings.set(value);
		},
		setTotalsSettings(value: boolean) {
			showTotalsSettings.set(value);
		},
		setFooterSettings(value: boolean) {
			showFooterSettings.set(value);
		}
	};
}

export const templateEditor = createTemplateEditorStore();
