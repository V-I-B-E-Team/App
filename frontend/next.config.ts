import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
	// Self-contained server in .next/standalone, keeps the Docker image small.
	output: 'standalone',
	allowedDevOrigins: ['tourde.app', '*.tourde.app'],
	reactCompiler: true,
	images: {
		remotePatterns: [new URL('https://images.unsplash.com/**')],
	},
	rewrites: async () => {
		return [
			{
				source: '/stops/:id',
				destination: '/stops',
			},
		];
	},
};

export default nextConfig;
