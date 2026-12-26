import { Stop } from '@/api/generated';

export const filterByProperty = (propertyFilters: Record<string, boolean>) => (stop: Stop) => {
	return Object.entries(propertyFilters).every(([key, value]) => {
		if (!value) return true;
		return stop[key as keyof Stop] === true;
	});
};
export const filterByQuery = (query: string) => (stop: Stop) => stop.name.toLocaleLowerCase().startsWith(query);
export const filterByQueryAndProperty = (query: string, propertyFilters: Record<string, boolean>) => (stop: Stop) => filterByQuery(query)(stop) && filterByProperty(propertyFilters)(stop);
