import '../css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import type { ComponentType } from 'react';

type PageLoader = () => Promise<{ default: ComponentType }>;

// Two roots (claim 4): the portal's own pages, and the pages each Application crate ships.
const portalPages = import.meta.glob('./pages/**/*.tsx') as Record<string, PageLoader>;
const cratePages = import.meta.glob('../../../../crates/*/resources/js/pages/**/*.tsx') as Record<string, PageLoader>;

void createInertiaApp({
    serverHead: true,
    progress: { color: '#F53003' },
    resolve: async (name) => {
        const loader =
            portalPages[`./pages/${name}.tsx`] ??
            Object.entries(cratePages).find(([path]) => path.endsWith(`/resources/js/pages/${name}/index.tsx`))?.[1];

        if (!loader) {
            throw new Error(`S-340: no page named ${name} in either root`);
        }

        return (await loader()).default;
    },
});
