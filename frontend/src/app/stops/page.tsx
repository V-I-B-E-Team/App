'use client';

import { getStops, type Stop } from '@/api/generated';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import Image from 'next/image';
import Link from 'next/link';
import { Fragment, useEffect, useMemo, useState } from 'react';
import StopDialog from './StopDialog';
import StopFilters from './StopFilters';
import StopSearch from './StopSearch';
import { useSearchQueryStore } from './stores';
import { filterByQueryAndProperty } from './util';

export default function StopsPage() {
	const [stops, setStops] = useState<Stop[] | null>(null);
	const [filteredStops, setFilteredStops] = useState<Stop[] | null>(null);
	const [propertyFilters, setPropertyFilters] = useState<Record<string, boolean>>({});
	const [showPropertyFilters, setShowPropertyFilters] = useState(false);

	const searchQuery = useSearchQueryStore((state) => state.searchQuery);

	const displayedStops = useMemo(() => filteredStops ?? stops, [filteredStops, stops]);

	useEffect(() => {
		if (!stops || !Array.isArray(stops)) return;
		const filtered = stops.filter(filterByQueryAndProperty(searchQuery, propertyFilters));
		setFilteredStops(filtered);
	}, [propertyFilters]);

	useEffect(() => {
		getStops()
			.then((response) => {
				setStops(response.data);
			})
			.catch((err) => console.error(err));
	}, []);

	return (
		<main className='flex flex-col items-center py-8'>
			<div className='w-7xl max-w-[95vw] layout-col-4'>
				<div className='flex-wrap flex-space'>
					<h1 className='font-bold text-3xl'>Zastávky</h1>
					<div className='flex flex-wrap gap-2'>
						<StopSearch {...{ stops, setFilteredStops, propertyFilters }}></StopSearch>
						<Button variant={'outline'} className={'text-muted-foreground!'} onClick={() => setShowPropertyFilters((visible) => !visible)} aria-expanded={showPropertyFilters}>
							<svg xmlns='http://www.w3.org/2000/svg' width='1em' height='1em' viewBox='0 0 24 24'>
								<path d='M0 0h24v24H0z' fill='none' />
								<path fill='currentColor' d='M15 19.88c.04.3-.06.62-.29.83a.996.996 0 0 1-1.41 0L9.29 16.7a.99.99 0 0 1-.29-.83v-5.12L4.21 4.62a1 1 0 0 1 .17-1.4c.19-.14.4-.22.62-.22h14c.22 0 .43.08.62.22a1 1 0 0 1 .17 1.4L15 10.75zM7.04 5L11 10.06v5.52l2 2v-7.53L16.96 5z' />
							</svg>

							<span>Další filtry</span>
						</Button>
					</div>
				</div>

				{showPropertyFilters && <StopFilters {...{ stops, setPropertyFilters }} />}

				<div className='gap-4 grid sm:grid-cols-2 xl:grid-cols-3'>
					{displayedStops ? (
						displayedStops.length ? (
							displayedStops.map((stop) => (
								<Fragment key={`stop-${stop.id}`}>
									<StopDialog stop={stop} />
									<Link className='hover:scale-[1.03] transition-transform' href={`/stops/${stop.id}`}>
										<article className='flex flex-col shadow aspect-4/3 text-light'>
											<div className='flex justify-between items-center gap-x-8 bg-primary-dark px-6 py-4'>
												<h2 className='font-bold text-xl'>{stop.name}</h2>
												<svg className='text-2xl' xmlns='http://www.w3.org/2000/svg' width='1em' height='1em' viewBox='0 0 24 24'>
													<path d='M0 0h24v24H0z' fill='none' />
													<path fill='currentColor' d='M16 12a2 2 0 0 1 2-2a2 2 0 0 1 2 2a2 2 0 0 1-2 2a2 2 0 0 1-2-2m-6 0a2 2 0 0 1 2-2a2 2 0 0 1 2 2a2 2 0 0 1-2 2a2 2 0 0 1-2-2m-6 0a2 2 0 0 1 2-2a2 2 0 0 1 2 2a2 2 0 0 1-2 2a2 2 0 0 1-2-2' />
												</svg>
											</div>
											<div className='relative shimmer grow'>{stop.image_url && <Image loading={'eager'} src={stop.image_url} sizes={'(max-width: 768px) 90vw, 30vw'} fill alt={stop.name} />}</div>
										</article>
									</Link>
								</Fragment>
							))
						) : stops ? (
							<p className='col-span-3'>Vyhledávání a filtry neodpovídají žádné zastávce</p>
						) : (
							<p className='col-span-3'>Žádné zastávky k zobrazení</p>
						)
					) : (
						Array.from({ length: 6 }, (_, idx) => idx + 1).map((idx) => (
							<article key={idx} className='flex flex-col shadow w-full aspect-4/3 text-light'>
								<div className='flex justify-between items-center gap-x-8 bg-primary-dark px-6 py-4'>
									<Skeleton className='rounded-full w-36 h-7'></Skeleton>
									<Skeleton className='rounded-full w-6 h-6'></Skeleton>
								</div>
								<Skeleton className='rounded-none animate-none shimmer grow'></Skeleton>
							</article>
						))
					)}
				</div>
			</div>
		</main>
	);
}
