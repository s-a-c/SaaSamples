import { configureEcho, echo } from '@laravel/echo-react';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, useSyncExternalStore, type FormEvent } from 'react';

interface Props {
    epoch: number;
    token: string;
    email: string;
    csrf: string | null;
}

interface Entry {
    at: number;
    name: string;
    detail?: unknown;
}

interface ExceptionResponse {
    status: number;
    headers: Record<string, string>;
    data: unknown;
}

declare global {
    interface Window {
        __s340: { bootId: string; events: Entry[] };
    }
}

// `crypto.randomUUID` exists only in a secure context (HTTPS or localhost). Herd serves this site
// over plain HTTP until it is secured, so build the id from the one call that works on both.
const bootId = (): string =>
    Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, '0')).join('');

// A hard reload builds a new window object, so a changed bootId is the proof of one.
window.__s340 ??= { bootId: bootId(), events: [] };

const listeners = new Set<() => void>();

function log(name: string, detail?: unknown) {
    window.__s340.events.push({ at: Date.now(), name, detail });
    listeners.forEach((listener) => listener());
}

function useEvents() {
    return useSyncExternalStore(
        (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        () => window.__s340.events,
    );
}

const POLL_MS = Number(new URLSearchParams(location.search).get('poll')) || 60_000;
const JITTER_MS = 15_000;
const TOKEN_HEADER = 'X-SaaSamples-Epoch';
const CHANNEL = 'tenant-epoch.1';

const tokenEpoch = (token: string) => Number(token.split('.')[1]);

async function call(url: string, init: RequestInit = {}) {
    const response = await fetch(url, {
        credentials: 'same-origin',
        ...init,
        headers: { Accept: 'application/json', ...init.headers },
    });
    const body: unknown = await response.json();

    return { response, body };
}

configureEcho({ broadcaster: 'reverb', namespace: false });

export default function Editor({ epoch, token: initialToken, email, csrf }: Props) {
    const events = useEvents();
    const [note, setNote] = useState('');
    const [token, setToken] = useState(initialToken);
    const [revoked, setRevoked] = useState(false);
    const dialogRef = useRef<HTMLDialogElement>(null);

    // The latest token and check, readable from callbacks that are registered once.
    const tokenRef = useRef(token);
    tokenRef.current = token;
    const revokedRef = useRef(revoked);
    revokedRef.current = revoked;

    const check = async (trigger: string) => {
        const { body } = await call('/epoch/status');
        const live = (body as { epoch: number }).epoch;
        const held = tokenEpoch(tokenRef.current);

        log('status check', { trigger, live, held, drift: live !== held });
        if (live !== held) setRevoked(true);
    };
    const checkRef = useRef(check);
    checkRef.current = check;

    useEffect(() => {
        log('mounted', { epoch });

        // Claim 1: which router event a JSON 409 really raises. Both are recorded.
        const offHttpException = router.on('httpException', (event) => {
            const response = (event as CustomEvent<{ response: ExceptionResponse }>).detail.response;

            log('router httpException', { status: response.status, headers: response.headers, data: response.data });
            event.preventDefault();
            setRevoked(true);
        });
        const offError = router.on('error', (event) => log('router error', (event as CustomEvent).detail));

        // R11: the tab becoming visible is an event trigger.
        const onVisibility = () => {
            log('visibilitychange', document.visibilityState);
            if (document.visibilityState === 'visible') void checkRef.current('visible');
        };
        document.addEventListener('visibilitychange', onVisibility);

        // Claim 6: count the physical Esc presses next to the cancel events they do or do not raise.
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key === 'Escape') log('esc keydown', { repeat: event.repeat });
        };
        document.addEventListener('keydown', onKeyDown, true);

        // R11: the periodic poll stays as the floor, jittered so tabs do not poll together.
        let timer = 0;
        const schedule = () => {
            timer = window.setTimeout(() => {
                void checkRef.current('timer');
                schedule();
            }, POLL_MS + Math.random() * JITTER_MS);
        };
        schedule();

        // R11: reconnecting, and leaving the connected state, are event triggers.
        // The first connect is `connecting -> connected` too, so only a later one is a reconnect.
        let everConnected = false;
        const instance = echo<'reverb'>();
        const connection = instance.connector.pusher.connection;
        const offChange = instance.connector.onConnectionChange((status) => log('echo onConnectionChange', status));
        const offConnectingIn = connection.bind('connecting_in', (delay: number) => log('pusher connecting_in', delay));
        const offState = connection.bind('state_change', ({ previous, current }: { previous: string; current: string }) => {
            log('pusher state_change', `${previous} -> ${current}`);
            if (previous === 'connected') void checkRef.current('disconnect');
            if (current === 'connected' && everConnected) void checkRef.current('reconnect');
            everConnected ||= current === 'connected';
        });
        instance.private(CHANNEL).listen('EntitlementChanged', (event: unknown) => {
            log('push EntitlementChanged', event);
            void checkRef.current('push');
        });

        return () => {
            offHttpException();
            offError();
            offChange();
            offState.unbind();
            offConnectingIn.unbind();
            instance.leave(`private-${CHANNEL}`);
            document.removeEventListener('visibilitychange', onVisibility);
            document.removeEventListener('keydown', onKeyDown, true);
            clearTimeout(timer);
        };
    }, []);

    useEffect(() => {
        if (revoked) dialogRef.current?.showModal();
        else dialogRef.current?.close();
    }, [revoked]);

    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.post('/app/submit', { note }, {
            headers: { [TOKEN_HEADER]: tokenRef.current },
            onHttpException: (response) => log('visit onHttpException', response.status),
            onSuccess: (page) => log('visit success', (page.props as { saved?: string }).saved),
        });
    };

    // Claim 2: a fresh token from the reconnect endpoint, then the next request carries it.
    const reconnect = async () => {
        const { response, body } = await call('/epoch/reconnect', {
            method: 'POST',
            headers: { 'X-CSRF-TOKEN': csrf ?? '', [TOKEN_HEADER]: tokenRef.current },
        });
        const fresh = body as { epoch: number; token: string };

        log('reconnect', { status: response.status, live: fresh.epoch, held: tokenEpoch(fresh.token) });
        setToken(fresh.token);
        setRevoked(false);
    };

    // Free play: an Entitlement closes elsewhere while this tab stays open.
    const bump = async () => {
        const { body } = await call('/epoch/bump', { method: 'POST', headers: { 'X-CSRF-TOKEN': csrf ?? '' } });

        log('bump', body);
    };

    return (
        <main>
            <h1>S-340 tenant spike</h1>
            <p>
                Signed in as {email}. Page epoch {epoch}, token epoch {tokenEpoch(token)}.{' '}
                <strong data-testid="revoked">{revoked ? 'REVOKED' : 'ok'}</strong>
            </p>

            <form onSubmit={submit}>
                <label>
                    Note
                    <input data-testid="note" value={note} onChange={(event) => setNote(event.target.value)} />
                </label>
                <button type="submit">Save</button>
            </form>

            <p>
                <button type="button" onClick={() => void bump()}>Bump epoch (an Entitlement closes elsewhere)</button>{' '}
                <button type="button" onClick={() => setRevoked(true)}>Open the dialog</button>{' '}
                <button type="button" onClick={() => void check('button')}>Check the epoch now</button>{' '}
                <a href="/demo">Demo page from the crate</a>
            </p>

            <dialog
                ref={dialogRef}
                data-testid="revocation"
                onCancel={(event) => {
                    event.preventDefault();
                    log('dialog cancel prevented');
                }}
                onClose={() => {
                    // Chrome survives two prevented cancels and closes on the third. Reopen while revoked.
                    // Safari fired `close` twice for one close() after two prevented cancels, so check it is shut.
                    log('dialog close', { revoked: revokedRef.current });
                    const dialog = dialogRef.current;
                    if (revokedRef.current && dialog && !dialog.open) {
                        dialog.showModal();
                        log('dialog reopened while revoked');
                    }
                }}
            >
                <h2>This Application was disabled for your organisation</h2>
                <p>Your changes are kept in this tab until you leave.</p>
                <button type="button" onClick={() => void reconnect()}>Reconnect</button>{' '}
                <button type="button" onClick={() => router.visit('/login')}>Leave</button>
            </dialog>

            <h2>Events, newest first</h2>
            <ol id="log" data-testid="log">
                {events.toReversed().slice(0, 40).map((entry, index) => (
                    <li key={events.length - index}>
                        {new Date(entry.at).toISOString().slice(11, 23)} {entry.name}
                        {entry.detail === undefined ? '' : ` ${JSON.stringify(entry.detail)}`}
                    </li>
                ))}
            </ol>
        </main>
    );
}
