import { Stop } from '@/api/generated';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/utils';
import { useCallback, useEffect, useRef, useState, type Dispatch, type SetStateAction } from 'react';

type FiltersProps = {
	stops: Stop[] | null;
	setFilteredStops: Dispatch<SetStateAction<Stop[] | null>>;
};

export default function Filters({ stops, setFilteredStops }: FiltersProps) {
	const searchInputRef = useRef<HTMLInputElement>(null);
	const filterTimeoutRef = useRef<ReturnType<typeof setTimeout>>(null);

	const [isFilterQueryEmpty, setIsFilterQueryEmpty] = useState(true);

	useEffect(
		() => () => {
			if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);
		},
		[],
	);

	const filterStops = useCallback(
		(filterQuery?: string | null) => {
			const trimmedQuery = filterQuery?.trim() ?? '';
			setIsFilterQueryEmpty(!trimmedQuery);

			if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);

			if (!trimmedQuery) {
				setFilteredStops(null);
				return;
			}

			filterTimeoutRef.current = setTimeout(() => {
				const query = trimmedQuery.toLocaleLowerCase();
				setFilteredStops((stops ?? []).filter((stop) => stop.name.toLocaleLowerCase().startsWith(query)));
			}, 300);
		},
		[stops, setFilteredStops],
	);

	return (
		<InputGroup className='w-xs'>
			<InputGroupInput ref={searchInputRef} onFocus={() => searchInputRef.current?.value && searchInputRef.current.select()} placeholder='Hledej zastávku nebo vlastnost' onChange={(event) => filterStops(event.target.value)} />
			<InputGroupAddon align='inline-start'>
				<svg xmlns='http://www.w3.org/2000/svg' width='1em' height='1em' viewBox='0 0 24 24'>
					<path d='M0 0h24v24H0z' fill='none' />
					<path fill='currentColor' d='M9.5 3A6.5 6.5 0 0 1 16 9.5c0 1.61-.59 3.09-1.56 4.23l.27.27h.79l5 5l-1.5 1.5l-5-5v-.79l-.27-.27A6.52 6.52 0 0 1 9.5 16A6.5 6.5 0 0 1 3 9.5A6.5 6.5 0 0 1 9.5 3m0 2C7 5 5 7 5 9.5S7 14 9.5 14S14 12 14 9.5S12 5 9.5 5' />
				</svg>
			</InputGroupAddon>
			<InputGroupAddon className={cn()} align='inline-end'>
				<button
					type='button'
					className={cn('p-1 cursor-pointer', isFilterQueryEmpty && 'invisible')}
					onClick={() => {
						if (searchInputRef.current) {
							searchInputRef.current.value = '';
							searchInputRef.current.focus();
							filterStops(null);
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
