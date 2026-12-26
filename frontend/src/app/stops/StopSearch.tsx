import { Stop } from '@/api/generated';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/utils';
import { useEffect, useRef, type Dispatch, type SetStateAction } from 'react';
import { create } from 'zustand';
import { filterByProperty } from './page';

type FiltersProps = {
	stops: Stop[] | null;
	propertyFilters: Record<string, boolean>;
	setFilteredStops: Dispatch<SetStateAction<Stop[] | null>>;
};

type SearchQueryState = {
	searchQuery: string;
	setSearchQuery: (searchQuery: string) => void;
};

export const useSearchQueryStore = create<SearchQueryState>((set) => ({
	searchQuery: '',
	setSearchQuery: (searchQuery) => set({ searchQuery }),
}));

export const filterByQuery = (query: string) => (stop: Stop) => stop.name.toLocaleLowerCase().startsWith(query);
export const filterByQueryAndProperty = (query: string, propertyFilters: Record<string, boolean>) => (stop: Stop) => filterByQuery(query)(stop) && filterByProperty(propertyFilters)(stop);

export default function StopSearch({ stops, propertyFilters, setFilteredStops }: FiltersProps) {
	const searchInputRef = useRef<HTMLInputElement>(null);
	const filterTimeoutRef = useRef<ReturnType<typeof setTimeout>>(null);

	const searchQuery = useSearchQueryStore((state) => state.searchQuery);
	const setSearchQuery = useSearchQueryStore((state) => state.setSearchQuery);

	useEffect(
		() => () => {
			if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);
		},
		[],
	);

	const filterStops = (filterQuery?: string | null) => {
		const trimmedQuery = filterQuery ?? '';

		if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);

		if (!trimmedQuery) {
			setFilteredStops(null);
			return;
		}

		filterTimeoutRef.current = setTimeout(() => {
			setFilteredStops((stops ?? []).filter(filterByQueryAndProperty(trimmedQuery, propertyFilters)));
		}, 300);
	};

	useEffect(() => {
		filterStops(searchQuery);
	}, [searchQuery]);

	if (stops && Array.isArray(stops))
		return (
			<InputGroup className='w-64'>
				<InputGroupInput ref={searchInputRef} value={searchQuery} onFocus={() => searchInputRef.current?.value && searchInputRef.current.select()} placeholder='Hledej zastávku' onChange={(event) => setSearchQuery(event.target.value.trim().toLocaleLowerCase())} />
				<InputGroupAddon align='inline-start'>
					<svg xmlns='http://www.w3.org/2000/svg' width='1em' height='1em' viewBox='0 0 24 24'>
						<path d='M0 0h24v24H0z' fill='none' />
						<path fill='currentColor' d='M9.5 3A6.5 6.5 0 0 1 16 9.5c0 1.61-.59 3.09-1.56 4.23l.27.27h.79l5 5l-1.5 1.5l-5-5v-.79l-.27-.27A6.52 6.52 0 0 1 9.5 16A6.5 6.5 0 0 1 3 9.5A6.5 6.5 0 0 1 9.5 3m0 2C7 5 5 7 5 9.5S7 14 9.5 14S14 12 14 9.5S12 5 9.5 5' />
					</svg>
				</InputGroupAddon>
				<InputGroupAddon className={cn(!searchQuery && 'hidden')} align='inline-end'>
					<button
						type='button'
						className={cn('p-1 cursor-pointer')}
						onClick={() => {
							if (searchInputRef.current) {
								searchInputRef.current.focus();
								setSearchQuery('');
							}
						}}
					>
						<svg xmlns='http://www.w3.org/2000/svg' width='1em' height='1em' viewBox='0 0 24 24'>
							<path d='M0 0h24v24H0z' fill='none' />
							<path fill='currentColor' d='M19 6.41L17.59 5L12 10.59L6.41 5L5 6.41L10.59 12L5 17.59L6.41 19L12 13.41L17.59 19L19 17.59L13.41 12z' />
						</svg>
					</button>
				</InputGroupAddon>
			</InputGroup>
		);
}
