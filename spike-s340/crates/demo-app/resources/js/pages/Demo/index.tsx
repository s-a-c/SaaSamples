export default function Demo({ from }: { from: string }) {
    return (
        <main>
            <h1>Demo</h1>
            <p data-testid="from">This page component was resolved from {from}.</p>
            <a href="/app">Back to the editor</a>
        </main>
    );
}
