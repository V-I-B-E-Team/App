import { useCallback, useEffect, useRef } from 'react';

/**
 * Creates debounced versions of a callback and a timeout-clearing function.
 *
 * @param fn - The callback to invoke.
 * @param delay - The debounce delay in milliseconds. Defaults to 500.
 * @returns A tuple containing the debounced callback and a function to clear the pending timeout.
 */
export function useDebounce<TArgs extends unknown[]>(fn: (...args: TArgs) => void, delay = 500): [(...args: TArgs) => void, () => void] {
	const debounceTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);

	const clearDebounceTimeout = useCallback(() => {
		if (debounceTimeoutRef.current) {
			clearTimeout(debounceTimeoutRef.current);
			debounceTimeoutRef.current = null;
		}
	}, []);

	useEffect(() => clearDebounceTimeout, [clearDebounceTimeout, delay]);

	return [
		(...args: TArgs) => {
			clearDebounceTimeout();
			debounceTimeoutRef.current = setTimeout(() => fn(...args), delay);
		},
		clearDebounceTimeout,
	];
}
