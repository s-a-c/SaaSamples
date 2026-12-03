import { router } from '@inertiajs/react';
import { type FormEvent } from 'react';

export default function Login() {
    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.post('/login', {});
    };

    return (
        <main>
            <h1>S-340 platform spike</h1>
            <form onSubmit={submit}>
                <button type="submit">Sign in as the Operator</button>
            </form>
        </main>
    );
}
