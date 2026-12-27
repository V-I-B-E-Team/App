export const updateURLState = (newState: string, method: 'push' | 'replace' = 'push') => {
	const fn = method === 'push' ? 'pushState' : 'replaceState';
	window.history[fn](null, '', newState);
};
