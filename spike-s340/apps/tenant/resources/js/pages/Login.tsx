import { router } from '@inertiajs/react';
import { type FormEvent } from 'react';

export default function Login() {
    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.post('/login', {});
    };

    return (
        <main>
            <h1>S-340 tenant spike</h1>
            <form onSubmit={submit}>
                <button type="submit">Sign in as the Member</button>
            </form>
        </main>
    );
}
