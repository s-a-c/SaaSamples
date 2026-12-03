import { usePage } from '@inertiajs/react';

export default function Home({ name }: { name: string }) {
    return (
        <main>
            <h1 data-testid="app-name">{name}</h1>
            <p>This is the platform binary. Its session guard and its APP_KEY are its own.</p>
        </main>
    );
}
