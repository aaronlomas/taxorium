import { writable } from 'svelte/store';

function createTemplateEditorStore() {
	const editTemplateEnabled = writable(false);
	const showLogoSettings = writable(false);
	const showHeaderSettings = writable(false);

	return {
		editTemplateEnabled: { subscribe: editTemplateEnabled.subscribe },
		showLogoSettings: { subscribe: showLogoSettings.subscribe },
		showHeaderSettings: { subscribe: showHeaderSettings.subscribe },
		toggleEditTemplate() {
			editTemplateEnabled.update((value) => {
				const next = !value;
				if (!next) {
					showLogoSettings.set(false);
					showHeaderSettings.set(false);
				}
				return next;
			});
		},
		setEditTemplate(value: boolean) {
			editTemplateEnabled.set(value);
			if (!value) {
				showLogoSettings.set(false);
				showHeaderSettings.set(false);
			}
		},
		toggleLogoSettings() {
			showLogoSettings.update((value) => !value);
		},
		toggleHeaderSettings() {
			showHeaderSettings.update((value) => !value);
		},
		setLogoSettings(value: boolean) {
			showLogoSettings.set(value);
		},
		setHeaderSettings(value: boolean) {
			showHeaderSettings.set(value);
		}
	};
}

export const templateEditor = createTemplateEditorStore();
