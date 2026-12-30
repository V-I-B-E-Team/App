import type { Stop } from '@/api/generated';
import { buttonVariants } from '@/components/ui/button';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { cn } from '@/lib/utils';
import { updateURLState } from '@/util/updateURLState';
import { TriangleExclamationPoint } from 'lucide-react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useMemo } from 'react';

type StopDialogProps = {
	stops?: Stop[];
};

const dialogAnimationStyle = 'data-closed:slide-out-to-right-5 data-open:fade-in data-closed:fade-out data-open:slide-in-from-right-5 data-closed:animate-out data-open:animate-in duration-100';

export default function StopNotFoundDialog({ stops }: StopDialogProps) {
	const pathname = usePathname();

	const isDialogOpen = useMemo(() => Boolean(stops) && RegExp('^/stops/\\d+$').test(pathname) && !stops!.some((stop) => stop.id === parseInt(pathname.slice(7))), [pathname, stops]);

	const handleOpenChange = (open: boolean) => {
		if (!open) updateURLState('/stops');
	};

	return (
		<Dialog onOpenChange={handleOpenChange} open={isDialogOpen}>
			<DialogContent allowDefaultStyles={false} className={cn('top-0 right-0 z-50 fixed flex flex-col gap-4 bg-popover p-6 w-sm h-full', dialogAnimationStyle)}>
				<DialogHeader className='layout-col-4!'>
					<div className={cn(buttonVariants({ variant: 'ghost', size: 'icon-lg' }), 'pointer-events-none bg-warning/30')}>
						<TriangleExclamationPoint className='text-warning' />
					</div>
					<DialogTitle className='font-bold text-xl'>Tuto zastávku jsme nenašli</DialogTitle>
				</DialogHeader>
				<div>
					<p>V seznamu jsme nenašli žádnou zastávku, která by odpovídala vašemu vyhledávání (zadanému ID).</p>
				</div>
				<Field orientation={'horizontal'}>
					<Link
						className={cn(buttonVariants({ variant: 'default' }))}
						href='/stops'
						onNavigate={(e) => {
							e.preventDefault();
							updateURLState('/stops');
						}}
					>
						Zpět na seznam
					</Link>
				</Field>
			</DialogContent>
		</Dialog>
	);
}
