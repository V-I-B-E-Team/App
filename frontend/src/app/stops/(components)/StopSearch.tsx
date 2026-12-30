import { Stop } from '@/api/generated';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { useDebounce } from '@/hooks/useDebounce';
import { cn } from '@/lib/utils';
import { Search, X } from 'lucide-react';
import { ChangeEvent, useCallback, useRef, useState } from 'react';
import { useSearchQueryStore } from '../stores';

type FiltersProps = {
	stops?: Stop[] | null;
};

export default function StopSearch({ stops }: FiltersProps) {
	const searchInputRef = useRef<HTMLInputElement>(null);
	const [searchQueryInput, setSearchQueryInput] = useState('');
	const setSearchQuery = useSearchQueryStore((state) => state.setSearchQuery);

	const [debouncedSetSearchQuery, clearSearchQueryDebounceTimeout] = useDebounce((normalizedQuery: string) => {
		setSearchQuery(normalizedQuery);
	}, 300);

	const handleStopSearchChange = useCallback(
		(event: ChangeEvent<HTMLInputElement>) => {
			const inputValue = event.target.value;
			setSearchQueryInput(inputValue);

			const normalizedQuery = inputValue.trim().toLocaleLowerCase();

			if (!normalizedQuery) {
				setSearchQuery('');
				return;
			}

			debouncedSetSearchQuery(normalizedQuery);
		},
		[setSearchQuery, debouncedSetSearchQuery],
	);

	const handleDeleteSearchQuery = useCallback(() => {
		clearSearchQueryDebounceTimeout();
		setSearchQueryInput('');
		setSearchQuery('');
		searchInputRef.current?.focus();
	}, [setSearchQuery, clearSearchQueryDebounceTimeout]);

	if (!stops) return null;

	return (
		<InputGroup className='w-64'>
			<InputGroupInput ref={searchInputRef} value={searchQueryInput} onFocus={(event) => event.currentTarget.select()} placeholder='Hledej zastávku' onChange={handleStopSearchChange} />
			<InputGroupAddon align='inline-start'>
				<Search size={16} />
			</InputGroupAddon>
			<InputGroupAddon className={cn(!searchQueryInput && 'hidden')} align='inline-end'>
				<button type='button' aria-label='Vymazat hledání' className='p-1 cursor-pointer' onClick={handleDeleteSearchQuery}>
					<X size={16} />
				</button>
			</InputGroupAddon>
		</InputGroup>
	);
}
