import type { Stop } from '@/api/generated';
import { Button, buttonVariants } from '@/components/ui/button';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/utils';
import { updateURLState } from '@/util/updateURLState';
import { ArrowLeftIcon, ArrowRightIcon, ChevronDownIcon, HouseIcon, PersonWheelchairIcon, TicketIcon } from 'lucide-react';
import Image from 'next/image';
import { usePathname } from 'next/navigation';
import { useState } from 'react';

type StopDialogProps = {
	stop: Stop;
	switchStop: (direction: 'left' | 'right') => void;
};

const dialogAnimationStyle = 'data-closed:slide-out-to-right-5 data-open:fade-in data-closed:fade-out data-open:slide-in-from-right-5 data-closed:animate-out data-open:animate-in duration-100';

export const stopPropertyComponents = {
	has_shelter: { icon: HouseIcon, label: 'Má přístřešek' },
	has_ticket_machine: { icon: TicketIcon, label: 'Má automat' },
	wheelchair_accessible: { icon: PersonWheelchairIcon, label: 'Bezbariérový přístup' },
};

export default function StopDialog({ stop, switchStop }: StopDialogProps) {
	const pathname = usePathname();
	const [areStopDetailsShown, toggleStopDetailsVisibility] = useState(false);

	function handleOpenChange(open: boolean) {
		if (!open) {
			updateURLState('/stops');
			toggleStopDetailsVisibility(false);
		}
	}

	return (
		<Dialog onOpenChange={handleOpenChange} open={pathname.endsWith(stop.id.toString())}>
			<DialogContent allowDefaultStyles={false} className={cn('top-0 right-0 z-50 fixed flex flex-col gap-6 bg-popover p-6 h-full', dialogAnimationStyle)}>
				<DialogHeader>
					<DialogTitle className='font-bold text-xl'>{stop.name}</DialogTitle>
				</DialogHeader>
				<div className={cn('flex gap-2', areStopDetailsShown ? 'flex-col' : 'flex-row')}>
					<Button variant='outline' size='icon' onClick={() => toggleStopDetailsVisibility((current) => !current)}>
						<ChevronDownIcon className={cn(areStopDetailsShown && 'rotate-180')} />
					</Button>
					{Object.keys(stopPropertyComponents)
						.sort((a, b) => Number(stop[b as keyof typeof stop]) - Number(stop[a as keyof typeof stop]))
						.map((key, idx) => {
							const property = stopPropertyComponents[key as keyof typeof stopPropertyComponents];
							const Icon = property.icon;

							const isUnavailable = stop[key as keyof typeof stop] !== true;

							if (areStopDetailsShown) {
								return (
									<div key={idx} className={cn('flex items-center gap-2', isUnavailable && 'opacity-50')}>
										<div className={cn(buttonVariants({ variant: isUnavailable ? 'ghost' : 'default', size: 'icon' }), 'pointer-events-none')}>
											<Icon className='size-5' />
										</div>
										<span className={cn('text-black', isUnavailable && 'line-through')}>{property.label}</span>
									</div>
								);
							} else {
								if (isUnavailable) return;
								return (
									<div key={idx} className={cn(buttonVariants({ variant: 'default', size: 'icon' }), 'pointer-events-none transition-none!')}>
										<Icon className='size-5' />
									</div>
								);
							}
						})}
				</div>

				{stop.image_url && <Image className='rounded object-cover' width={400} height={300} src={stop.image_url} alt={stop.name} />}
				<div className='flex gap-1'>
					<Button variant='outline' size='icon' onClick={() => switchStop('left')}>
						<ArrowLeftIcon />
					</Button>
					<Button variant='outline' size='icon' onClick={() => switchStop('right')}>
						<ArrowRightIcon />
					</Button>
				</div>
			</DialogContent>
		</Dialog>
	);
}
