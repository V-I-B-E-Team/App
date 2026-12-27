import type { Metadata } from 'next';
import { Dosis } from 'next/font/google';
import './globals.css';

const dosis = Dosis({
	variable: '--font-dosis',
	subsets: ['latin'],
});

export const metadata: Metadata = {
	title: 'V.I.B.E. App',
	description: 'Nejlepší appka v TDA',
};

export default function RootLayout({ children }: LayoutProps<'/'>) {
	return (
		<html lang='en' className={`${dosis.variable} h-full antialiased`}>
			<body className='flex flex-col min-h-full'>{children}</body>
		</html>
	);
}
