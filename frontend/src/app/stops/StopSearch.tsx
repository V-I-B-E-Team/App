import { Stop } from '@/api/generated';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/utils';
import { Search, X } from 'lucide-react';
import { ChangeEvent, useCallback, useEffect, useRef, useState } from 'react';
import { useSearchQueryStore } from './stores';

type FiltersProps = {
	stops?: Stop[] | null;
};

export default function StopSearch({ stops }: FiltersProps) {
	const searchInputRef = useRef<HTMLInputElement>(null);
	const filterTimeoutRef = useRef<ReturnType<typeof setTimeout>>(null);

	const [isSearchQueryEmpty, setIsSearchQueryEmpty] = useState(true);

	const setSearchQuery = useSearchQueryStore((state) => state.setSearchQuery);

	useEffect(
		() => () => {
			if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);
		},
		[],
	);

	const handleStopFilterChange = useCallback(
		(e: ChangeEvent<HTMLInputElement, HTMLInputElement>) => {
			const inputValue = e.target.value.trim().toLocaleLowerCase();
			setIsSearchQueryEmpty(!inputValue);
			const execute = () => setSearchQuery(inputValue);

			if (!inputValue) return execute();

			if (filterTimeoutRef.current) clearTimeout(filterTimeoutRef.current);
			filterTimeoutRef.current = setTimeout(execute, 300);
		},
		[setSearchQuery],
	);

	const handleDeleteSearchQuery = useCallback(() => {
		if (searchInputRef.current) {
			searchInputRef.current.focus();
			searchInputRef.current.value = '';
			setIsSearchQueryEmpty(true);
			setSearchQuery('');
		}
	}, [setSearchQuery, setIsSearchQueryEmpty]);

	if (stops && Array.isArray(stops))
		return (
			<InputGroup className='w-64'>
				<InputGroupInput ref={searchInputRef} onFocus={() => searchInputRef.current?.value && searchInputRef.current.select()} placeholder='Hledej zastávku' onChange={handleStopFilterChange} />
				<InputGroupAddon align='inline-start'>
					<Search size={16} />
				</InputGroupAddon>
				<InputGroupAddon className={cn(isSearchQueryEmpty && 'hidden')} align='inline-end'>
					<button type='button' className={cn('p-1 cursor-pointer')} onClick={handleDeleteSearchQuery}>
						<X size={16} />
					</button>
				</InputGroupAddon>
			</InputGroup>
		);
}
