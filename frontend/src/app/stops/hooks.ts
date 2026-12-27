import { Stop } from '@/api/generated';
import { updateURLState } from '@/util/updateURLState';
import { usePathname } from 'next/navigation';

export const useSwitchStop = (stops: Stop[] | null) => {
	const pathname = usePathname();
	const currentStopId = pathname.split('/')[pathname.split('/').indexOf('stops') + 1];

	return (direction: 'left' | 'right') => {
		if (!stops) return;

		const idArray = Object.values(stops).map((stop) => stop.id);
		const currentIdIndex = idArray.indexOf(parseInt(currentStopId));
		if (currentIdIndex === -1) return;

		let newIndex = idArray.length + currentIdIndex;
		switch (direction) {
			case 'left':
				newIndex--;
				break;
			case 'right':
				newIndex++;
				break;
		}

		const newId = idArray[newIndex % idArray.length];
		updateURLState(`/stops/${newId}`);
	};
};
