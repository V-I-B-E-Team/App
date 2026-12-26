import { Stop } from '@/api/generated';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldTitle } from '@/components/ui/field';
import { Label } from '@/components/ui/label';
import type { Dispatch, ReactNode, SetStateAction } from 'react';
import { stopPropertyComponents } from './StopDialog';

type StopFiltersProps = {
	stops: Stop[] | null;
	setPropertyFilters: Dispatch<SetStateAction<Record<string, boolean>>>;
};

export default function StopFilters({ stops, setPropertyFilters }: StopFiltersProps) {
	return (
		<Field orientation={'vertical'} className='shadow p-2 border border-border'>
			<FieldTitle className='font-semibold text-xl'>Filtry</FieldTitle>
			{stops && Array.isArray(stops) && (
				<div className='flex flex-wrap gap-x-8 gap-y-2'>
					{Object.entries(stopPropertyComponents).map(([key, value]) => (
						<Field key={key} className='gap-2 w-fit' orientation={'horizontal'}>
							<Checkbox onCheckedChange={(checked) => setPropertyFilters((prev) => ({ ...prev, [key]: checked === true }))} className='rounded-xs' id={key} />
							<Label htmlFor={key}>{value.label}</Label>
						</Field>
					))}
				</div>
			)}
		</Field>
	);
}
