'use client';

import { getStops, type Stop } from '@/api/generated';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from 'cn';
import Image from 'next/image';
import Link from 'next/link';
import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import Filters from './Filters';
import StopDialog from './StopDialog';

export default function StopsPage() {
	const [stops, setStops] = useState<Stop[] | null>(null);
	const [filteredStops, setFilteredStops] = useState<Stop[] | null>(null);

	const displayedStops = useMemo(() => filteredStops ?? stops, [filteredStops, stops]);

	useEffect(() => {
		getStops()
			.then((response) => {
				setStops(response.data);
			})
			.catch((err) => console.error(err));
	}, []);

	return (
		<main className='flex flex-col items-center py-8'>
			<div className='w-7xl max-w-[95vw]'>
				<div className='flex-wrap flex-space mb-4'>
					<h1 className='font-bold text-3xl'>Zastávky</h1>
					<Filters {...{ stops, setFilteredStops }}></Filters>
				</div>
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
