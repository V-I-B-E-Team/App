'use client';

import { getStops, getStopsResponseSuccess, Stop } from '@/api/generated';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { updateURLState } from '@/util/updateURLState';
import { useQuery } from '@tanstack/react-query';
import { EllipsisIcon, FunnelIcon } from 'lucide-react';
import Image from 'next/image';
import Link from 'next/link';
import { Fragment, useMemo, useState } from 'react';
import StopDialog from './(components)/StopDialog';
import StopFilters from './(components)/StopFilters';
import StopNotFoundDialog from './(components)/StopNotFoundDialog';
import StopSearch from './(components)/StopSearch';
import { useSwitchStop } from './hooks';
import { useSearchQueryStore } from './stores';
import { filterByQueryAndProperty } from './util';

const SKELETON_COUNT = 6;

function StopCardSkeleton() {
	return (
		<article className='flex flex-col shadow w-full aspect-4/3 text-light'>
			<div className='flex justify-between items-center gap-x-8 bg-primary-dark px-6 py-4'>
				<Skeleton className='rounded-full w-36 h-7'></Skeleton>
				<Skeleton className='rounded-full w-6 h-6'></Skeleton>
			</div>
			<Skeleton className='rounded-none animate-none shimmer grow'></Skeleton>
		</article>
	);
}

function StopCard({ stop }: { stop: Stop }) {
	return (
		<Link
			className='hover:scale-[1.03] transition-transform'
			onNavigate={(e) => {
				e.preventDefault();
				updateURLState(`/stops/${stop.id}`);
			}}
			href={`/stops/${stop.id}`}
		>
			<article className='flex flex-col shadow aspect-4/3 text-light'>
				<div className='flex justify-between items-center gap-x-8 bg-primary-dark px-6 py-4'>
					<h2 className='font-bold text-xl'>{stop.name}</h2>
					<EllipsisIcon />
				</div>
				<div className='relative shimmer grow'>{stop.image_url && <Image loading={'eager'} src={stop.image_url} sizes={'(max-width: 640px) 90vw, (max-width: 1024px) 50vw, 30vw'} fill alt={stop.name} />}</div>
			</article>
		</Link>
	);
}

export default function StopsPage() {
	const [propertyFilters, setPropertyFilters] = useState<Record<string, boolean>>({});
	const [showPropertyFilters, setShowPropertyFilters] = useState(false);

	const searchQuery = useSearchQueryStore((state) => state.searchQuery);

	const { data: stopQueryData, isPending } = useQuery<getStopsResponseSuccess>({ queryKey: ['stops'], queryFn: getStops });

	const stops = useMemo(() => stopQueryData?.data, [stopQueryData]);

	const filteredStops = useMemo(() => {
		if (!stops || !Array.isArray(stops)) return null;
		return stops.filter(filterByQueryAndProperty(searchQuery, propertyFilters));
	}, [propertyFilters, searchQuery, stops]);

	const switchStop = useSwitchStop(filteredStops);

	return (
		<main className='flex flex-col items-center py-8'>
			<div className='w-7xl max-w-[95vw] layout-col-4'>
				<div className='flex-wrap flex-space'>
					<h1 className='font-bold text-3xl'>Zastávky</h1>
					<div className='flex flex-wrap gap-2'>
						<StopSearch {...{ stops }}></StopSearch>
						{stops && (
							<Button variant={'outline'} onClick={() => setShowPropertyFilters((visible) => !visible)} aria-expanded={showPropertyFilters}>
								<FunnelIcon />
								<span>Další filtry</span>
							</Button>
						)}
					</div>
				</div>

				{showPropertyFilters && <StopFilters {...{ stops, setPropertyFilters }} />}

				<div className='gap-4 grid sm:grid-cols-2 lg:grid-cols-3'>
					<StopNotFoundDialog stops={stops} />
					{isPending ? (
						Array.from({ length: SKELETON_COUNT }, (_, idx) => idx + 1).map((idx) => <StopCardSkeleton key={idx} />)
					) : filteredStops?.length ? (
						filteredStops.map((stop) => (
							<Fragment key={`stop-${stop.id}`}>
								<StopDialog switchStop={switchStop} stop={stop} />
								<StopCard stop={stop} />
							</Fragment>
						))
					) : stops?.length ? (
						<p className='col-span-3'>Vyhledávání a filtry neodpovídají žádné zastávce</p>
					) : (
						<p className='col-span-3'>Žádné zastávky k zobrazení</p>
					)}
				</div>
			</div>
		</main>
	);
}
